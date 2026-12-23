//! Meeting notes: on or off with its shortcut, and a recording kept on disk as a meeting: `mic.wav` (Me) and
//! `them.wav` (the apps using the mic). The audio reaches it only through `Mic` and `Them`, so tests drive it with fakes.

use crate::addon::{MuteState, Site};
use crate::runtime::{RATE, Segment};
use crate::{echo, speakers};
use crate::storage::{read_switch, read_text, write_switch, write_text};
use crate::stt::Transcriber;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use rusqlite::{Connection, OptionalExtension};
use std::ffi::{CStr, c_char, c_void};
use std::fs::File;
use std::io::BufWriter;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

/// The shortcut until one is chosen. "" is no shortcut.
pub const KEY: &str = "Ctrl+Alt+KeyM";

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq)]
pub struct Notes {
    pub on: bool,
    /// An accelerator, the form both the global shortcut and the menu read; "" for none.
    pub key: String,
    /// Keep what I say while muted in Teams, instead of leaving it out. Read when a meeting is shown, so it works on old meetings too.
    #[serde(default)]
    pub keep_teams: bool,
    /// The same for Google Meet.
    #[serde(default)]
    pub keep_meet: bool,
    /// Offer to record when a call app starts using the mic (#214).
    #[serde(default = "yes")]
    pub offer_calls: bool,
    /// Count down to a stop when the recorded call's app leaves (#214).
    #[serde(default = "yes")]
    pub stop_on_end: bool,
    /// Show the recording pill while a meeting records; off, only the menu bar says it's recording.
    #[serde(default = "yes")]
    pub show_pill: bool,
    /// After a stop, the pill waits for a pick with Skip on it, even with no Endpoint saved.
    #[serde(default)]
    pub ask_write_up: bool,
    /// Record the call's window too (`window_video.rs`).
    #[serde(default)]
    pub video: bool,
}

fn yes() -> bool {
    true
}

pub fn get(conn: &Connection) -> Result<Notes, String> {
    let err = |e: rusqlite::Error| format!("Couldn't read meeting notes' settings: {e}");
    Ok(Notes {
        on: read_switch(conn, "meeting_on", false).map_err(err)?,
        key: read_text(conn, "meeting_key").map_err(err)?.unwrap_or(KEY.into()),
        keep_teams: read_switch(conn, "meeting_keep_teams", false).map_err(err)?,
        keep_meet: read_switch(conn, "meeting_keep_meet", false).map_err(err)?,
        offer_calls: read_switch(conn, "meeting_offer_calls", true).map_err(err)?,
        stop_on_end: read_switch(conn, "meeting_stop_on_end", true).map_err(err)?,
        show_pill: read_switch(conn, "meeting_show_pill", true).map_err(err)?,
        ask_write_up: read_switch(conn, "meeting_ask_write_up", false).map_err(err)?,
        video: read_switch(conn, "meeting_video", false).map_err(err)?,
    })
}

pub fn set(conn: &Connection, n: &Notes) -> Result<(), String> {
    // A keyed shortcut with no fn only: an older build reads this key with no check and sends it back with every save (Q36).
    if !n.key.is_empty() && !crate::voice::plain(&n.key) {
        return Err(format!("{} can't be a shortcut.", n.key));
    }
    let err = |e: rusqlite::Error| format!("Couldn't save meeting notes' settings: {e}");
    write_switch(conn, "meeting_on", n.on).map_err(err)?;
    write_text(conn, "meeting_key", &n.key).map_err(err)?;
    write_switch(conn, "meeting_keep_teams", n.keep_teams).map_err(err)?;
    write_switch(conn, "meeting_keep_meet", n.keep_meet).map_err(err)?;
    write_switch(conn, "meeting_offer_calls", n.offer_calls).map_err(err)?;
    write_switch(conn, "meeting_stop_on_end", n.stop_on_end).map_err(err)?;
    write_switch(conn, "meeting_show_pill", n.show_pill).map_err(err)?;
    write_switch(conn, "meeting_ask_write_up", n.ask_write_up).map_err(err)?;
    write_switch(conn, "meeting_video", n.video).map_err(err)?;
    Ok(())
}

/// 16 kHz mono samples, and the same moment as the 48 kHz listening copy when there is one (three samples to each).
pub type Sink = Box<dyn FnMut(&[f32], Option<&[f32]>) + Send>;
pub type Stop = Box<dyn FnOnce() + Send>;

/// The mic. `open` starts it and hands `on` 16 kHz mono samples as they come; the returned function stops it,
/// and `on` has seen everything by the time it returns.
pub trait Mic: Send + Sync {
    fn open(&self, on: Sink) -> Result<Stop, String>;
}

/// Debug probe: with `MYNA_PROBE=<file>` set, appends a line to that file (the Swift tap writes there too). Never audio
/// or words said.
pub(crate) fn probe(line: impl FnOnce() -> String) {
    use std::io::Write;
    let Some(path) = probe_file() else { return };
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "         rust  {}", line());
    }
}

/// The probe's file: `MYNA_PROBE`, unless it's unset, empty or "0".
fn probe_file() -> Option<std::ffi::OsString> {
    std::env::var_os("MYNA_PROBE").filter(|p| !p.is_empty() && p != "0")
}

/// The default input device through cpal, on its own thread (a cpal stream can't move between threads).
pub struct Cpal;

impl Mic for Cpal {
    fn open(&self, mut on: Sink) -> Result<Stop, String> {
        let (stop, stop_rx) = channel::<()>();
        let (ready_tx, ready) = channel();
        let (done_tx, done) = channel::<()>();
        std::thread::spawn(move || {
            let run = || {
                let dev = cpal::default_host().default_input_device().ok_or("No microphone found.")?;
                let cfg = dev.default_input_config().map_err(|e| format!("Couldn't open the microphone: {e}"))?;
                // shortcut: f32 only, like dictation; convert other formats if a mic ever reports one.
                if cfg.sample_format() != cpal::SampleFormat::F32 {
                    return Err(format!("The microphone gives {} samples, which Myna can't read yet.", cfg.sample_format()));
                }
                probe(|| format!("mic open: {:?} rate={} channels={} format={}", dev.description().map(|d| d.name().to_string()).ok(), cfg.sample_rate(), cfg.channels(), cfg.sample_format()));
                let mut chunks = Chunks::new(cfg.sample_rate(), cfg.channels());
                let (n, rate) = (cfg.channels().max(1) as usize, cfg.sample_rate() as usize);
                let (mut peaks, mut frames) = (vec![0f32; n], 0usize);
                let (mut boost, mut raised) = (crate::boost::Boost::new(cfg.sample_rate(), cfg.channels(), &crate::boost::WEBKIT_ON_MIC), Vec::new());
                let probing = probe_file().is_some();
                let emit = move |data: &[f32], last: bool| {
                    if probing {
                        // Each channel's loudest sample, every 2 s: a quiet mic shows which channels carry the voice.
                        for f in data.chunks(n) {
                            for (p, v) in peaks.iter_mut().zip(f) {
                                *p = p.max(v.abs());
                            }
                        }
                        frames += data.len() / n;
                        if frames >= rate * 2 {
                            let db: Vec<String> = peaks.iter().map(|p| format!("{:.0}", crate::boost::db(*p))).collect();
                            probe(|| format!("mic channel peaks dBFS: [{}] raised {:.0} dB", db.join(", "), boost.gain_db()));
                            peaks.iter_mut().for_each(|p| *p = 0.0);
                            frames = 0;
                        }
                    }
                    // A mic handed over far too quietly (a WebKit browser holding it for a call) is raised first.
                    raised.clear();
                    raised.extend_from_slice(data);
                    boost.apply(&mut raised);
                    chunks.push(&raised, last, &mut |lo, hi| on(lo, hi))
                };
                let shared = Arc::new(Mutex::new(emit));
                let cb = shared.clone();
                let stream = dev
                    .build_input_stream(cfg.config(), move |data: &[f32], _: &_| (cb.lock().unwrap())(data, false), |e| eprintln!("meeting microphone: {e}"), None)
                    .map_err(|e| format!("Couldn't open the microphone: {e}"))?;
                stream.play().map_err(|e| format!("Couldn't start the microphone: {e}"))?;
                Ok((stream, shared))
            };
            match run() {
                Ok((stream, shared)) => {
                    let _ = ready_tx.send(Ok(()));
                    let _ = stop_rx.recv(); // a message, or the stop function dropped
                    drop(stream);
                    (shared.lock().unwrap())(&[], true);
                }
                Err(e) => drop(ready_tx.send(Err(e))),
            }
            let _ = done_tx.send(());
        });
        ready.recv().map_err(|_| "The microphone stopped unexpectedly.".to_string())??;
        Ok(Box::new(move || {
            let _ = stop.send(());
            let _ = done.recv();
        }))
    }
}

/// Interleaved samples gathered a tenth of a second at a time and handed on as 16 kHz mono, with the 48 kHz
/// listening copy of the same moment beside it: exactly three of its samples to each 16 kHz one, so both files keep one clock.
struct Chunks {
    rate: u32,
    channels: u16,
    pending: Vec<f32>,
    to16k: crate::dictation::To16k,
    to48k: crate::dictation::To16k,
    /// 48 kHz samples made but not handed on yet; starts with a few ms of silence, so a sample the resampler is
    /// late with mid-stream never leaves a gap.
    hi: std::collections::VecDeque<f32>,
}

/// The listening copy's rate: what call apps and Macs play at. Three samples to each 16 kHz one.
pub const HI: u32 = 48_000;
const UP: usize = (HI / RATE) as usize;

impl Chunks {
    fn new(rate: u32, channels: u16) -> Self {
        let (to16k, to48k) = (crate::dictation::To16k::new(rate, channels), crate::dictation::To16k::to(rate, channels, HI));
        Chunks { rate, channels, pending: vec![], to16k, to48k, hi: std::iter::repeat_n(0.0, 256).collect() }
    }

    /// `last` hands on the rest too, the resampler's tail included.
    fn push(&mut self, data: &[f32], last: bool, on: &mut impl FnMut(&[f32], Option<&[f32]>)) {
        let chunk = (self.rate as usize / 10) * self.channels as usize;
        self.pending.extend_from_slice(data);
        while self.pending.len() >= chunk || (last && !self.pending.is_empty()) {
            let n = self.pending.len().min(chunk);
            let out = self.to16k.push(&self.pending[..n]);
            self.hi.extend(self.to48k.push(&self.pending[..n]));
            self.hand_on(&out, on);
            self.pending.drain(..n);
        }
        if last {
            let tail = std::mem::replace(&mut self.to16k, crate::dictation::To16k::new(self.rate, self.channels)).finish();
            self.hi.extend(std::mem::replace(&mut self.to48k, crate::dictation::To16k::to(self.rate, self.channels, HI)).finish());
            self.hand_on(&tail, on);
            self.hi = std::iter::repeat_n(0.0, 256).collect();
        }
    }

    fn hand_on(&mut self, lo: &[f32], on: &mut impl FnMut(&[f32], Option<&[f32]>)) {
        if lo.is_empty() {
            return;
        }
        let n = UP * lo.len();
        // Short only at the start, while one resampler is slower to begin than the other: the shortfall goes in
        // front, as silence before the first sound, so the copy stays one unbroken stream.
        for _ in self.hi.len()..n {
            self.hi.push_front(0.0);
        }
        let hi: Vec<f32> = self.hi.drain(..n).collect();
        on(lo, Some(&hi));
    }
}

/// What the other side of the call sends.
pub enum Heard<'a> {
    /// 16 kHz mono samples, the last of them heard at the instant given, and their 48 kHz listening copy if any.
    Audio(Instant, &'a [f32], Option<&'a [f32]>),
    /// The apps being listened to, when an app starts using the mic.
    Apps(Vec<String>),
    /// Listening stopped working: why.
    Failed(String),
}
pub type Ear = Box<dyn FnMut(Heard) + Send>;

/// The other people on the call: the sound of the apps using the mic. `open` starts listening; the returned
/// function stops it, and `on` has heard everything by the time it returns.
pub trait Them: Send + Sync {
    fn open(&self, on: Ear) -> Result<Stop, String>;
}

unsafe extern "C" {
    fn myna_tap_start(ctx: *mut c_void, audio: extern "C" fn(*mut c_void, *const f32, isize, u32, f64), event: extern "C" fn(*mut c_void, *const c_char));
    fn myna_tap_stop();
}

/// Core Audio process taps through the Swift bridge (`swift/Sources/MynaSwift/Tap.swift`). One at a time.
pub struct Tap;

struct TapCtx {
    on: Ear,
    chunks: Chunks,
}

extern "C" fn tap_audio(ctx: *mut c_void, data: *const f32, count: isize, channels: u32, rate: f64) {
    let mut ctx = unsafe { &*ctx.cast::<Mutex<TapCtx>>() }.lock().unwrap();
    let TapCtx { on, chunks } = &mut *ctx;
    // A new tap after an app joined can come at another rate.
    if (chunks.rate, chunks.channels) != (rate as u32, channels as u16) {
        probe(|| format!("tap audio format change: {}Hz/{}ch -> {rate}Hz/{channels}ch (count {count})", chunks.rate, chunks.channels));
        chunks.push(&[], true, &mut |s, h| on(Heard::Audio(Instant::now(), s, h)));
        *chunks = Chunks::new(rate as u32, channels as u16);
    }
    let data = unsafe { std::slice::from_raw_parts(data, count.max(0) as usize) };
    chunks.push(data, false, &mut |s, h| on(Heard::Audio(Instant::now(), s, h)));
}

extern "C" fn tap_event(ctx: *mut c_void, json: *const c_char) {
    #[derive(serde::Deserialize)]
    struct Event {
        apps: Option<Vec<String>>,
        error: Option<String>,
    }
    let json = unsafe { CStr::from_ptr(json) }.to_string_lossy();
    let mut ctx = unsafe { &*ctx.cast::<Mutex<TapCtx>>() }.lock().unwrap();
    match serde_json::from_str::<Event>(&json) {
        Ok(Event { apps: Some(apps), .. }) => (ctx.on)(Heard::Apps(apps)),
        Ok(Event { error: Some(e), .. }) => (ctx.on)(Heard::Failed(e)),
        _ => (ctx.on)(Heard::Failed(format!("The call's audio answered oddly: {json}"))),
    }
}

impl Them for Tap {
    fn open(&self, on: Ear) -> Result<Stop, String> {
        let ctx = Box::into_raw(Box::new(Mutex::new(TapCtx { on, chunks: Chunks::new(48_000, 2) })));
        unsafe { myna_tap_start(ctx.cast(), tap_audio, tap_event) };
        let ctx = ctx as usize; // a raw pointer isn't Send
        Ok(Box::new(move || {
            unsafe { myna_tap_stop() }; // no callbacks after this, so the context can go
            let ctx = unsafe { Box::from_raw(ctx as *mut Mutex<TapCtx>) }.into_inner().unwrap();
            let TapCtx { mut on, mut chunks } = ctx;
            chunks.push(&[], true, &mut |s, h| on(Heard::Audio(Instant::now(), s, h)));
        }))
    }
}

type Wav = hound::WavWriter<BufWriter<File>>;

fn create(path: PathBuf) -> Result<Wav, String> {
    create_at(path, RATE)
}

fn create_at(path: PathBuf, rate: u32) -> Result<Wav, String> {
    let spec = hound::WavSpec { channels: 1, sample_rate: rate, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
    hound::WavWriter::create(path, spec).map_err(|e| format!("Couldn't create the recording: {e}"))
}

/// Writes `samples`, flushing about once a second (`per_sec`): a flush rewrites the header too, so a crash keeps
/// everything up to the last second.
fn write(wav: &mut Wav, since_flush: &mut usize, samples: &[f32], per_sec: u32) {
    let mut w = wav.get_i16_writer(samples.len() as u32); // batched: three times the samples since the listening copy
    for s in samples {
        w.write_sample((s.clamp(-1.0, 1.0) * i16::MAX as f32) as i16);
    }
    let _ = w.flush();
    *since_flush += samples.len();
    if *since_flush >= per_sec as usize {
        *since_flush = 0;
        let _ = wav.flush();
    }
}

/// One track's files: `<name>.wav` at 16 kHz, what speech-to-text reads (and all an older Myna knows), and
/// `<name>.hq.wav` at 48 kHz, the listening copy Play is made from. Both are written together, so they share a clock.
struct Rec {
    lo: Wav,
    hi: Option<Wav>,
    lo_flush: usize,
    hi_flush: usize,
}

impl Rec {
    fn lo(lo: Wav) -> Self {
        Rec { lo, hi: None, lo_flush: 0, hi_flush: 0 }
    }

    fn create(folder: &std::path::Path, name: &str) -> Result<Self, String> {
        Ok(Rec { hi: Some(create_at(folder.join(format!("{name}.hq.wav")), HI)?), ..Rec::lo(create(folder.join(format!("{name}.wav")))?) })
    }

    /// 16 kHz samples written so far.
    fn len(&self) -> u32 {
        self.lo.len()
    }

    /// `lo`, and `hi` its listening copy; without one (silence, the Teams tab's 16 kHz frames) `lo` stands in.
    fn put(&mut self, lo: &[f32], hi: Option<&[f32]>) {
        write(&mut self.lo, &mut self.lo_flush, lo, RATE);
        if let Some(w) = self.hi.as_mut() {
            let up;
            write(w, &mut self.hi_flush, match hi { Some(h) => h, None => { up = up3(lo); &up } }, HI);
        }
    }

    fn finalize(self) -> Result<(), String> {
        let err = |e: hound::Error| format!("Couldn't finish the recording: {e}");
        self.lo.finalize().map_err(err)?;
        self.hi.map_or(Ok(()), |w| w.finalize().map_err(err))
    }
}

/// 16 kHz up to the listening copy's rate, for audio that never had more.
// shortcut: straight lines between samples; fine for silence and 16 kHz speech, a real resampler if a source ever sends more.
fn up3(lo: &[f32]) -> Vec<f32> {
    let mut out = Vec::with_capacity(lo.len() * UP);
    for (i, &a) in lo.iter().enumerate() {
        let d = (lo.get(i + 1).copied().unwrap_or(a) - a) / UP as f32;
        out.extend([a, a + d, a + 2.0 * d]);
    }
    out
}

/// Gaps shorter than this are the jitter of audio arriving in buffers, not silence.
const SLACK: u64 = RATE as u64 / 4;
/// This long with an app on the call and only digital silence: Myna can't hear it (macOS hands a denied tap zeros).
const DEAF: u64 = RATE as u64 * 20;

/// This long without a tab frame and the process tap takes over again.
const TAB_QUIET: u64 = RATE as u64 * 2;
/// A tab frame this far (ms) past where the last one ended means the capture skipped: that much silence.
const TAB_GAP_MS: i64 = 250;

/// The Them track: its file, on the meeting clock (16 kHz samples since mic.wav's first), so sample N in
/// them.wav is sample N in mic.wav.
#[derive(Default)]
struct Track {
    wav: Option<Rec>,
    /// When an app first used the mic, on the meeting clock.
    app_at: Option<u64>,
    /// Where the latest audio ended.
    end: u64,
    /// Anything but digital silence since.
    heard: bool,
    failed: bool,
    /// While the Teams tab's sound flows: where its last frame ended, in capture ms and on the meeting clock.
    tab: Option<(i64, u64)>,
    /// What the process tap heard meanwhile (about the last 2 s) with its listening copy, for when the tab stream stops short.
    held: Vec<(u64, Vec<f32>, Option<Vec<f32>>)>,
}

impl Track {
    fn written(&self) -> u64 {
        self.wav.as_ref().map_or(0, |w| w.len() as u64)
    }

    /// Silence up to `to`, for the time before the first app or a gap.
    fn pad(&mut self, to: u64) {
        let gap = to.saturating_sub(self.written()) as usize;
        if let Some(wav) = self.wav.as_mut() {
            wav.put(&vec![0.0; gap], None);
        }
    }

    /// `samples` whose last was heard at `end`, and their listening copy if any.
    fn put(&mut self, end: u64, samples: &[f32], hi: Option<&[f32]>) {
        let start = end.saturating_sub(samples.len() as u64);
        if start > self.written() + SLACK {
            self.pad(start);
        }
        self.heard |= samples.iter().any(|s| *s != 0.0);
        self.end = self.end.max(end);
        if let Some(wav) = self.wav.as_mut() {
            wav.put(samples, hi);
        }
    }

    /// A tab frame of `samples` captured at `ts` (unix ms), arrived at `now` on the meeting clock. Frames that follow
    /// each other are laid end to end, whatever the network did to their arrival; a capture time that jumps ahead
    /// is silence; the first frame, or the first after the stream went quiet, is placed by its arrival.
    fn put_tab(&mut self, now: u64, ts: i64, samples: &[f32]) {
        let n = samples.len() as u64;
        let end = match self.tab {
            Some((last, end)) if now < end + TAB_QUIET => {
                let gap = ts - last;
                if gap > TAB_GAP_MS { end + gap as u64 * RATE as u64 / 1000 + n } else { end + n }
            }
            _ => now.saturating_sub(n).max(self.written()) + n, // never over what the tap already wrote
        };
        self.tab = Some((ts + n as i64 * 1000 / RATE as i64, end));
        self.put(end, samples, None);
    }

    /// The process tap heard `samples` ending at `end`. It's kept, not written, while the tab stream is flowing.
    fn tap(&mut self, end: u64, samples: &[f32], hi: Option<&[f32]>) {
        match self.tab {
            Some((_, t)) if end < t + TAB_QUIET => {
                self.held.retain(|(e, ..)| e + TAB_QUIET + SLACK >= end);
                self.held.push((end, samples.to_vec(), hi.map(<[f32]>::to_vec)));
            }
            _ => {
                self.resume();
                self.put(end, samples, hi);
            }
        }
    }

    /// The tab stream is over (or is taken to be): what the tap heard after it is written.
    fn resume(&mut self) {
        self.tab = None;
        for (end, s, hi) in std::mem::take(&mut self.held) {
            let start = end.saturating_sub(s.len() as u64);
            let skip = (self.written().saturating_sub(start) as usize).min(s.len());
            if skip < s.len() {
                self.put(end, &s[skip..], hi.as_ref().and_then(|h| h.get(skip * UP..)));
            }
        }
    }

    /// Myna can't hear the other people: listening failed, or an app has been on the call a while in digital silence.
    fn deaf(&self) -> bool {
        self.failed || self.app_at.is_some_and(|a| !self.heard && self.end >= a + DEAF)
    }
}

struct Active {
    id: i64,
    started: i64,
    /// When `start` ran, so `stop` knows how long the meeting really lasted.
    begun: Instant,
    stop: Stop,
    wav: Arc<Mutex<Option<Rec>>>,
    stop_them: Option<Stop>,
    them: Arc<Mutex<Track>>,
    /// The meeting clock's start, once the mic has its first sample.
    origin: Arc<OnceLock<Instant>>,
}

/// Speech-to-text for a stretch of 16 kHz mono audio, times in seconds from its start. The app's is the
/// dictation model (`Session`), so a meeting never loads a second copy.
pub trait Stt: Send + Sync {
    /// `model`: a downloaded local model's id; none is meeting notes' own.
    fn transcribe(&self, audio: &[f32], model: Option<&str>) -> Result<Vec<Segment>, String>;
    /// The stretches of `audio` (one window, 16 kHz mono) that hold speech, as sample ranges. Err says why it couldn't tell.
    fn speech(&self, audio: &[f32]) -> Result<Vec<(usize, usize)>, String>;
}

/// Tells the voices apart in the Them track, as turns in seconds from its start. The app's picks the active diarization
/// model (falling back to Sortformer); Err says why there are no turns, and the transcript stays without them.
pub trait Voices: Send + Sync {
    fn diarize(&self, audio: &[f32]) -> Result<Vec<crate::runtime::Turn>, String>;
}

/// The most audio in one call: Parakeet takes about 4 to 5 minutes (`runtime.rs`). Also the most new audio in one window of the speech check.
const CHUNK: usize = 4 * 60 * RATE as usize;
// OpenRouter refuses a multipart upload over 25 MB; a chunk goes up as one 16-bit WAV.
const _: () = assert!(44 + CHUNK * 2 <= 25_000_000);
/// Quieter than this (about -46 dB) all through a chunk is skipped: the fallback when the speech check can't run, and a
/// last guard after it.
const QUIET: i16 = 160;
/// Speech ranges closer than this (samples, 2 s) are one piece, the gap with them: a pause in a sentence stays in (Q7).
const JOIN: usize = 2 * RATE as usize;
/// Audio kept before and after each speech range (samples, 300 ms), so a word's first and last sounds stay (Q7).
const PAD: usize = RATE as usize * 3 / 10;
/// A piece shorter than this (samples, 0.9 s, with its padding) is not transcribed: a click or a cough, not words. A lone
/// "Thanks." at -20 dB makes a 0.98 s piece (Q16, Q25).
const MIN_PIECE: usize = RATE as usize * 9 / 10;
/// Each window of the speech check starts this much (samples, 1 s) before the last one ended, so a word on the border
/// is whole in one of them.
const OVERLAP: usize = RATE as usize;
/// A possibly-muted stretch is widened this much (ms) each way before the rest goes to an Endpoint: the add-on sees the
/// mute button a moment after it's pressed.
const MUTE_PAD: i64 = 1000;
/// Past this much (ms) between how long the meeting ran and how long mic.wav is, the mute timeline can't be trusted to
/// line up with the mic's samples, so none of the mic goes to an Endpoint.
const MAX_DRIFT: i64 = 500;
/// Chunks sent to an Endpoint at once.
const PARALLEL: usize = 3;
/// Tries after a chunk's first fails, with doubling waits.
const RETRIES: u32 = 3;
/// How a failed meeting's failure starts when an Endpoint left chunks undone; the meeting offers Transcribe locally.
pub const INCOMPLETE: &str = "Transcription incomplete";
/// The failure of a meeting skipped on the pill: its page offers Write up. Never reword it: rows already store it.
pub const SKIPPED: &str = "You skipped the write-up.";
/// How a failed meeting's failure starts when its pick beside the recording can't be read: Try again can't help, and
/// the meeting offers Transcribe again (Q26). Matched as a prefix in rows already stored, so never reword it (C58).
pub const UNREAD_PICK: &str = "Myna couldn't read your pick for this meeting";

/// Whether the file at `path` was last written before `started` (unix ms): left by an older meeting with the same id,
/// whose folder Delete couldn't empty (Q27). A file that can't be checked isn't.
fn older(path: &std::path::Path, started: i64) -> bool {
    let at = std::fs::metadata(path).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok());
    at.is_some_and(|t| (t.as_millis() as i64) < started)
}

/// A pick on the pill the database refused, as kept beside the meeting's recording (Q24), with the start of the
/// meeting it was written for (Q29). An older build doesn't read it.
#[derive(serde::Serialize, serde::Deserialize)]
struct PickFile {
    #[serde(flatten)]
    pick: crate::stt::Pick,
    /// None in a file from before Q29: no meeting's, so it isn't used.
    #[serde(default)]
    started: Option<i64>,
}

/// When meeting `id` started, unix ms.
pub(crate) fn started(db: &Connection, id: i64) -> Result<i64, String> {
    db.query_row("SELECT started FROM meeting WHERE id = ?1", [id], |r| r.get(0)).map_err(|e| format!("Couldn't read the meeting: {e}"))
}

/// What an Endpoint sent back for one chunk: its words and what it cost, or why it failed.
type Answer = Result<(Vec<Segment>, crate::ai::Cost), String>;

/// What an Endpoint sent back for a meeting's chunks, kept in its folder: Retry and Transcribe locally reuse a chunk
/// whose `(who, from, to)` is unchanged instead of sending it again.
#[derive(serde::Serialize, serde::Deserialize, Default)]
struct Kept {
    provider: String,
    model: String,
    off: bool,
    chunks: Vec<KeptChunk>,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct KeptChunk {
    who: String,
    from: usize,
    to: usize,
    said: Vec<(f32, f32, String)>,
    cost: crate::ai::Cost,
}

/// The mic's possibly-muted stretches as sample ranges: everything but unmuted once the add-on reported (before its first
/// report too), widened by `MUTE_PAD`. None without a timeline. They never go to an Endpoint.
fn private(events: &[(i64, MuteState)], len: usize) -> Vec<(usize, usize)> {
    if events.is_empty() {
        return vec![];
    }
    let at = |ms: i64| ((ms.max(0) * RATE as i64 / 1000) as usize).min(len);
    let starts = [(0, MuteState::Unknown)].into_iter().chain(events.iter().copied());
    let ends = events.iter().map(|e| e.0).chain([i64::MAX / 32_000]);
    let mut out: Vec<(usize, usize)> = vec![];
    for ((from, state), to) in starts.zip(ends) {
        if state == MuteState::Unmuted || to <= from {
            continue;
        }
        let (a, b) = (at(from - MUTE_PAD), at(to.saturating_add(MUTE_PAD)));
        match out.last_mut() {
            Some(l) if a <= l.1 => l.1 = l.1.max(b),
            _ => out.push((a, b)),
        }
    }
    out.retain(|(a, b)| a < b);
    out
}

/// `0..len` as runs, each marked private or not, from the private ranges.
fn runs(private: &[(usize, usize)], len: usize) -> Vec<(usize, usize, bool)> {
    let (mut out, mut at) = (vec![], 0);
    for &(a, b) in private {
        if a > at {
            out.push((at, a, false));
        }
        out.push((a, b, true));
        at = b;
    }
    if at < len || out.is_empty() {
        out.push((at, len, false));
    }
    out
}

/// Joins speech ranges `(from, to, failed)` closer than `JOIN`, in order; a joined range holds audio of a failed check
/// if any of its parts does.
fn join(mut ranges: Vec<(usize, usize, bool)>) -> Vec<(usize, usize, bool)> {
    ranges.sort_unstable();
    let mut out: Vec<(usize, usize, bool)> = vec![];
    for (a, b, failed) in ranges {
        match out.last_mut() {
            Some(l) if a < l.1 + JOIN => {
                l.1 = l.1.max(b);
                l.2 |= failed;
            }
            _ => out.push((a, b, failed)),
        }
    }
    out
}

/// A joined range as the piece that is transcribed: padded, cut at the ends of its stretch (`len` long), or none when
/// it is shorter than `MIN_PIECE` and holds no audio of a failed check (Q13, Q16, Q18).
fn piece((a, b, failed): (usize, usize, bool), len: usize) -> Option<(usize, usize)> {
    let (a, b) = (a.saturating_sub(PAD), (b + PAD).min(len));
    (failed || b - a >= MIN_PIECE).then_some((a, b))
}

/// Walks one stretch of a track through the speech check window by window, giving the parts of its pieces that no
/// later window can change. All the parts together cut into the same chunks as `join` and `piece` give for every window's
/// ranges at once.
struct Spoken {
    len: usize,
    /// The most new audio in one window: the chunk length.
    window: usize,
    /// Where the next window's new audio starts; `len` once every window is checked.
    at: usize,
    /// Joined ranges a later window may still change.
    held: Vec<(usize, usize, bool)>,
    /// Where the first held range's next chunk starts, once it gave up full chunks early.
    from: Option<usize>,
    /// Why the check couldn't run, the first time it couldn't.
    why: Option<String>,
}

impl Spoken {
    fn new(len: usize, window: usize) -> Self {
        Spoken { len, window: window.max(1), at: 0, held: vec![], from: None, why: None }
    }

    /// Checks the next window of `samples` (the whole stretch) with `stt` and returns the parts that became final, as
    /// positions in the stretch; None once every window is checked. Only the window is made `f32`. With no `stt`, all
    /// of the window counts, as before #463.
    fn next(&mut self, stt: Option<&dyn Stt>, samples: &[i16]) -> Option<Vec<(usize, usize)>> {
        if self.at >= self.len {
            return None;
        }
        let (start, end) = (self.at.saturating_sub(OVERLAP), (self.at + self.window).min(self.len));
        let check = |stt: &dyn Stt| stt.speech(&samples[start..end].iter().map(|s| *s as f32 / 32768.0).collect::<Vec<_>>());
        let found: Vec<_> = match stt.map(check) {
            Some(Ok(r)) => r.into_iter().map(|(a, b)| (start + a.min(end - start), start + b.min(end - start), false)).filter(|r| r.0 < r.1).collect(),
            None => vec![(start, end, true)],
            // A check that can't run never loses audio: all of the window is speech.
            Some(Err(e)) => {
                self.why.get_or_insert(e);
                vec![(start, end, true)]
            }
        };
        self.at = end;
        self.held.extend(found);
        self.held = join(std::mem::take(&mut self.held));
        // A range no later window can reach: the next window starts `OVERLAP` before `end`, and joins what is closer than `JOIN`.
        let n = if end == self.len { self.held.len() } else { self.held.iter().take_while(|r| r.1 + JOIN + OVERLAP <= end).count() };
        let mut out = vec![];
        for r in self.held.drain(..n) {
            match self.from.take() {
                Some(from) => out.push((from, (r.1 + PAD).min(self.len))),
                None => out.extend(piece(r, self.len)),
            }
        }
        // Speech that runs on gives up its full chunks now: `cuts` reads only up to each cut, so they are the same later.
        if let Some(&(a, b, _)) = self.held.first() {
            let from = self.from.unwrap_or(a.saturating_sub(PAD));
            let parts = cuts(&samples[from..b], self.window);
            if let Some((&(last, _), full)) = parts.split_last().filter(|(_, full)| !full.is_empty()) {
                out.extend(full.iter().map(|&(x, y)| (from + x, from + y)));
                self.from = Some(from + last);
            }
        }
        Some(out)
    }
}

/// Runs `work` on this thread while `PARALLEL` workers `send` each chunk it hands them, `(index, number, samples)`. The
/// answers come back `(index, answer)` as each ends. With no `send` there are no workers.
fn uploading<'a, T>(send: Option<impl Fn(usize, &[i16]) -> Answer + Sync>, work: impl FnOnce(&Sender<(usize, usize, &'a [i16])>, &Receiver<(usize, Answer)>) -> T) -> T {
    let (jobs, queue) = channel::<(usize, usize, &'a [i16])>();
    let queue = Mutex::new(queue);
    let (tx, back) = channel();
    let about = crate::ai_log::current();
    std::thread::scope(|s| {
        for _ in 0..PARALLEL {
            let Some(send) = &send else { break };
            let (tx, queue, about) = (tx.clone(), &queue, about.clone());
            s.spawn(move || crate::ai_log::about(about, || loop {
                // The lock is held only to take the next chunk, never while sending it.
                let Ok((i, n, chunk)) = queue.lock().unwrap().recv() else { break };
                // Dev and test builds: a panic answers its chunk too, as the write-up waits for every answer (trial-1 C1). A release build aborts (`panic = "abort"`): the meeting stays "transcribing" and the next launch writes it up again, sending this run's chunks again.
                let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| send(n, chunk))).unwrap_or_else(|_| Err(format!("Myna crashed sending chunk {n}")));
                let _ = tx.send((i, r));
            }));
        }
        drop(tx);
        let out = work(&jobs, &back);
        drop(jobs); // the workers stop
        out
    })
}

/// 16 kHz mono 16-bit WAV bytes, as an Endpoint takes them.
fn wav_bytes(samples: &[i16]) -> Vec<u8> {
    let spec = hound::WavSpec { channels: 1, sample_rate: RATE, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
    let mut out = std::io::Cursor::new(Vec::with_capacity(44 + samples.len() * 2));
    let mut w = hound::WavWriter::new(&mut out, spec).expect("a WAV in memory");
    samples.iter().for_each(|s| w.write_sample(*s).expect("a WAV in memory"));
    w.finalize().expect("a WAV in memory");
    out.into_inner()
}

/// The chunks' costs together: unknown if any is, else USD if any is, else free.
fn total(costs: &[&crate::ai::Cost]) -> crate::ai::Cost {
    use crate::ai::Cost;
    if costs.iter().any(|c| **c == Cost::Unknown) {
        return Cost::Unknown;
    }
    let usd: Vec<f64> = costs.iter().filter_map(|c| if let Cost::Usd { usd } = c { Some(*usd) } else { None }).collect();
    if usd.is_empty() { Cost::Free } else { Cost::Usd { usd: usd.iter().sum() } }
}

/// Where to cut `samples` into pieces of at most `max`: at the quietest tenth of a second in the last quarter
/// before the limit, so a word isn't split.
fn cuts(samples: &[i16], max: usize) -> Vec<(usize, usize)> {
    let (mut out, mut from) = (vec![], 0);
    while samples.len() - from > max {
        let (win, end) = (RATE as usize / 10, from + max);
        let energy = |a: usize| samples[a..a + win].iter().map(|s| (*s as i64).pow(2)).sum::<i64>();
        let at = (end.saturating_sub(max / 4).max(from)..=end - win).step_by(win).min_by_key(|a| energy(*a)).unwrap_or(end - win);
        let cut = at + win / 2;
        out.push((from, cut));
        from = cut;
    }
    out.push((from, samples.len()));
    out
}

/// Sixteen kHz mono samples of a track. An unfinished file reads up to the last flush, which is what a crash keeps.
fn wav_samples(path: &std::path::Path) -> Result<Vec<i16>, String> {
    // A crash before the first flush leaves no header at all: nothing was kept.
    if std::fs::metadata(path).map_or(0, |m| m.len()) < 44 {
        return Ok(vec![]);
    }
    let r = hound::WavReader::open(path).map_err(|e| format!("Couldn't read {}: {e}", path.display()))?;
    r.into_samples::<i16>().collect::<Result<_, _>>().map_err(|e| format!("Couldn't read {}: {e}", path.display()))
}

/// Two tracks on the same clock played as one: summed sample by sample and clipped, the shorter one silent at its end.
fn mix(mut a: impl Iterator<Item = i16>, mut b: impl Iterator<Item = i16>) -> impl Iterator<Item = i16> {
    std::iter::from_fn(move || match (a.next(), b.next()) {
        (None, None) => None,
        (x, y) => Some((x.unwrap_or(0) as i32 + y.unwrap_or(0) as i32).clamp(i16::MIN as i32, i16::MAX as i32) as i16),
    })
}

/// macOS's own audio converter: `AAC` keeps a listening copy small, `PCM` opens one again as a WAV.
fn afconvert(from: &std::path::Path, to: &std::path::Path, how: &[&str]) -> Result<(), String> {
    let out = std::process::Command::new("/usr/bin/afconvert").args(how).arg(from).arg(to).output().map_err(|e| format!("Couldn't convert the meeting's audio: {e}"))?;
    if out.status.success() { Ok(()) } else { Err(format!("Couldn't convert the meeting's audio: {}", String::from_utf8_lossy(&out.stderr).trim())) }
}
const AAC: &[&str] = &["-f", "m4af", "-d", "aac", "-b", "128000"];
const PCM: &[&str] = &["-f", "WAVE", "-d", "LEI16"];

/// The mic's gain at sample `i` (of `rate` a second): 0 inside the echo lines (`(start_ms, end_ms)`, sorted), widened by a margin as
/// their times are rough, and a fade back up so the cut doesn't click.
fn muted(echo: &[(i64, i64)], rate: u32) -> impl Fn(usize) -> f32 {
    const MARGIN_MS: i64 = 150;
    let fade = rate as f32 / 50.0; // 20 ms
    let at = move |ms: i64| (ms.max(0) * rate as i64 / 1000) as usize;
    let spans: Vec<(usize, usize)> = echo.iter().map(|&(a, b)| (at(a - MARGIN_MS), at(b + MARGIN_MS))).collect();
    move |i| {
        let k = spans.partition_point(|&(_, b)| b < i); // the first span not wholly before i
        let next = spans.get(k).map_or(usize::MAX, |&(a, _)| a.saturating_sub(i)); // 0 when inside it
        let prev = k.checked_sub(1).map_or(usize::MAX, |p| i - spans[p].1);
        (next.min(prev) as f32 / fade).min(1.0)
    }
}

/// Meetings that still need writing up: cut off while recording (a crash or quit), or while transcribing.
const MAX_CAPTIONS: i64 = 20_000;
const UNFINISHED: &str = "('recording', 'recorded', 'transcribing')";

pub struct Meetings {
    db: Arc<Mutex<Connection>>,
    /// The data folder: each meeting gets `meetings/<id>/` in it.
    dir: PathBuf,
    mic: Box<dyn Mic>,
    them: Box<dyn Them>,
    active: Mutex<Option<Active>>,
    /// One meeting is transcribed at a time.
    job: Mutex<()>,
    chunk: usize,
    /// The first wait before an Endpoint chunk is tried again.
    backoff: Duration,
    /// The mirrored mute state last heard and whose page said it, recording or not, so a meeting starts knowing it. `Unknown` once the add-on drops.
    mirrored: Mutex<Option<(MuteState, Site)>>,
    /// The mic's loudness right now, 0 to 1, as `f32` bits; 0 when not recording.
    level: Arc<std::sync::atomic::AtomicU32>,
    /// Paused from the pill: the mic writes silence, so the meeting clock keeps its time, and the call's audio and
    /// captions are left out until it resumes.
    paused: Arc<std::sync::atomic::AtomicBool>,
    /// Muted in the call app, read from its mic button: the mic writes silence, so the meeting clock keeps its time,
    /// and the call's audio goes on.
    call_muted: Arc<std::sync::atomic::AtomicBool>,
    /// The call ended and the pill asks whether to keep recording: like a pause, until the answer or the call's return.
    held: Arc<std::sync::atomic::AtomicBool>,
    /// The user kept recording after the call: only the mic, so no other call gets into this meeting.
    alone: Arc<std::sync::atomic::AtomicBool>,
}

/// `at` on the meeting clock that starts at `origin`.
fn on_clock(origin: Instant, at: Instant) -> u64 {
    (at.saturating_duration_since(origin).as_secs_f64() * RATE as f64) as u64
}

impl Meetings {
    pub fn new(db: Arc<Mutex<Connection>>, dir: PathBuf, mic: Box<dyn Mic>, them: Box<dyn Them>) -> Self {
        Meetings { db, dir, mic, them, active: Default::default(), job: Default::default(), chunk: CHUNK, backoff: Duration::from_secs(2), mirrored: Default::default(), level: Default::default(), paused: Default::default(), call_muted: Default::default(), held: Default::default(), alone: Default::default() }
    }

    /// For another module's tests: a failing Endpoint chunk is tried again at once.
    #[cfg(test)]
    pub(crate) fn without_backoff(mut self) -> Self {
        self.backoff = Duration::ZERO;
        self
    }

    /// Whether Myna can't hear the other people on the call (the mic records regardless).
    pub fn deaf(&self) -> bool {
        self.active.lock().unwrap().as_ref().is_some_and(|a| a.them.lock().unwrap().deaf())
    }

    /// The mic as the add-on mirrors it: `Some(true)` muted, `Some(false)` live, None when Myna isn't seeing it.
    pub fn muted(&self) -> Option<bool> {
        match self.mirrored.lock().unwrap().as_ref()?.0 {
            MuteState::Muted => Some(true),
            MuteState::Unmuted => Some(false),
            MuteState::Unknown => None,
        }
    }

    /// Whose call page the mute state was last mirrored from; Teams before any.
    pub fn site(&self) -> Site {
        self.mirrored.lock().unwrap().map(|m| m.1).unwrap_or_default()
    }

    /// The add-on saw `site`'s mute button in `state` at `at` (unix ms); `now` is the clock now. Kept on the timeline only while recording.
    pub fn mute(&self, state: MuteState, site: Site, at: i64, now: i64) {
        *self.mirrored.lock().unwrap() = Some((state, site));
        if let Some((id, started)) = self.running() {
            // The add-on's clock is only trusted to within the meeting: never before it began or after now.
            self.mark(id, (at.min(now) - started).max(0), state, site);
        }
    }

    fn mark(&self, id: i64, at_ms: i64, state: MuteState, site: Site) {
        let _ = self.db.lock().unwrap().execute("INSERT INTO mute_event(meeting, at_ms, state, source) VALUES (?1, ?2, ?3, ?4)", (id, at_ms, state.as_str(), site.as_str()));
    }

    /// The call's captions showed `name` speaking at `at` (unix ms); `now` is the clock now. Kept only while recording, trimmed and capped.
    pub fn caption(&self, name: &str, at: i64, text: Option<&str>, now: i64) {
        let Some((id, started)) = self.running().filter(|_| !self.call_off()) else { return };
        let cap = |s: &str, n| s.trim().chars().take(n).collect::<String>();
        let (name, text) = (cap(name, 80), text.map(|t| cap(t, 300)).filter(|t| !t.is_empty()));
        if name.is_empty() {
            return;
        }
        // The add-on's clock is held to the meeting, like the mute timeline. A meeting keeps at most MAX_CAPTIONS: a long call is a few thousand.
        let _ = self.db.lock().unwrap().execute(
            "INSERT INTO caption_event(meeting, at_ms, name, text) SELECT ?1, ?2, ?3, ?4 WHERE (SELECT COUNT(*) FROM caption_event WHERE meeting = ?1) < ?5",
            (id, (at.min(now) - started).max(0), name, text, MAX_CAPTIONS),
        );
    }

    /// The add-on can't find the call's captions: the page says so instead of guessing at names.
    pub fn captions_unavailable(&self) {
        if let Some((id, _)) = self.running() {
            let _ = self.db.lock().unwrap().execute("UPDATE meeting SET captions = 'unavailable' WHERE id = ?1", [id]);
        }
    }

    /// The recording in progress: its id and when it started (unix ms).
    pub fn running(&self) -> Option<(i64, i64)> {
        self.active.lock().unwrap().as_ref().map(|a| (a.id, a.started))
    }

    /// Starts a meeting at `now` (unix ms). Returns its id; one already recording is left alone.
    /// How loud the mic is right now, 0 to 1; 0 when not recording.
    pub fn level(&self) -> f32 {
        f32::from_bits(self.level.load(std::sync::atomic::Ordering::Relaxed))
    }

    /// Whether the recording is paused.
    pub fn paused(&self) -> bool {
        self.paused.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// Pauses or resumes the recording; false when nothing is recording.
    pub fn pause(&self, on: bool) -> bool {
        let recording = self.active.lock().unwrap().is_some();
        if recording {
            self.paused.store(on, std::sync::atomic::Ordering::Relaxed);
        }
        recording
    }

    /// Whether the recording waits on the call-ended question.
    pub fn held(&self) -> bool {
        self.held.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// From here to the stop, only the mic is recorded: the call is over and another one isn't part of this meeting.
    pub fn alone(&self) {
        if self.active.lock().unwrap().is_some() {
            self.alone.store(true, std::sync::atomic::Ordering::Relaxed);
        }
    }

    /// Whether the call's side is left out now.
    fn call_off(&self) -> bool {
        self.paused() || self.held() || self.alone.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// The meeting recording now, as its window video needs it; none until the mic's first sample starts the clock.
    pub fn filmed(&self) -> Option<crate::window_video::Meeting> {
        let active = self.active.lock().unwrap();
        let a = active.as_ref()?;
        Some(crate::window_video::Meeting {
            id: a.id,
            file: self.dir.join("meetings").join(a.id.to_string()).join(crate::window_video::FILE),
            origin: *a.origin.get()?,
            held: self.paused() || self.held(),
            over: self.alone.load(std::sync::atomic::Ordering::Relaxed),
        })
    }

    /// Meeting `id`'s window video, if it has one. One older than the meeting is a deleted meeting's with the same id.
    pub fn video_file(&self, id: i64) -> Option<PathBuf> {
        let started = started(&self.db.lock().unwrap(), id).ok()?;
        Some(self.dir.join("meetings").join(id.to_string()).join(crate::window_video::FILE)).filter(|f| f.exists() && !older(f, started))
    }

    /// Holds both tracks while the pill asks, or lets them go on; false when nothing is recording.
    pub fn hold(&self, on: bool) -> bool {
        let active = self.active.lock().unwrap();
        if active.is_some() {
            self.held.store(on, std::sync::atomic::Ordering::Relaxed);
        }
        active.is_some()
    }

    /// Whether the call app shows the user muted.
    pub fn call_muted(&self) -> bool {
        self.call_muted.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// The call app's mic button says muted or live during meeting `id`; false when that meeting isn't the one
    /// recording, so a reading taken before a stop never reaches the next meeting.
    pub fn call_mute(&self, id: i64, on: bool) -> bool {
        let active = self.active.lock().unwrap();
        let recording = active.as_ref().is_some_and(|a| a.id == id);
        if recording {
            self.call_muted.store(on, std::sync::atomic::Ordering::Relaxed);
        }
        recording
    }

    pub fn start(&self, now: i64) -> Result<i64, String> {
        let begun = Instant::now();
        let mut slot = self.active.lock().unwrap();
        if let Some(a) = slot.as_ref() {
            return Ok(a.id);
        }
        self.paused.store(false, std::sync::atomic::Ordering::Relaxed);
        self.call_muted.store(false, std::sync::atomic::Ordering::Relaxed);
        self.held.store(false, std::sync::atomic::Ordering::Relaxed);
        self.alone.store(false, std::sync::atomic::Ordering::Relaxed);
        let db = self.db.lock().unwrap();
        db.execute("INSERT INTO meeting(started, state) VALUES (?1, 'recording')", [now]).map_err(|e| format!("Couldn't save the meeting: {e}"))?;
        let id = db.last_insert_rowid();
        drop(db);
        let folder = self.dir.join("meetings").join(id.to_string());
        // A deleted meeting's id comes back, and its folder may still be there if Delete couldn't remove it: nothing in
        // it is the new meeting's (Q27). A pick, kept answers or play file that can't be removed stays, and isn't used
        // (Q29, Q31). A track that can't be removed would be recorded into or mixed in, so the start fails (Q31).
        let mut in_the_way = false;
        for e in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
            let gone = if e.file_type().is_ok_and(|t| t.is_dir()) { std::fs::remove_dir_all(e.path()) } else { std::fs::remove_file(e.path()) };
            if let Err(err) = gone {
                eprintln!("meeting {id}: couldn't clear {} from an older meeting: {err}", e.path().display());
                let name = e.file_name().to_string_lossy().into_owned();
                in_the_way |= name.starts_with("mic.") || name.starts_with("them.");
            }
        }
        let open = || -> Result<Active, String> {
            if in_the_way {
                return Err("Couldn't start the recording: an older meeting's file is in the way".into());
            }
            std::fs::create_dir_all(&folder).map_err(|e| format!("Couldn't create {}: {e}", folder.display()))?;
            let wav = Arc::new(Mutex::new(Some(Rec::create(&folder, "mic")?)));
            let them = Arc::new(Mutex::new(Track { wav: Some(Rec::create(&folder, "them")?), ..Default::default() }));
            // The meeting clock starts with the mic's first sample.
            let origin = Arc::new(OnceLock::<Instant>::new());
            let (w, o, level, quiet) = (wav.clone(), origin.clone(), self.level.clone(), [self.paused.clone(), self.call_muted.clone(), self.held.clone()]);
            let on = move |samples: &[f32], hi: Option<&[f32]>| {
                let silent = quiet.iter().any(|q| q.load(std::sync::atomic::Ordering::Relaxed));
                level.store(if silent { 0 } else { crate::dictation::loudness(samples).to_bits() }, std::sync::atomic::Ordering::Relaxed);
                o.get_or_init(|| Instant::now().checked_sub(Duration::from_secs_f64(samples.len() as f64 / RATE as f64)).unwrap_or_else(Instant::now));
                if let Some(wav) = w.lock().unwrap().as_mut() {
                    // Paused, muted in the call, or the call ended and the pill asks: silence of the same length, so what's said after it keeps its place on the clock.
                    if silent { wav.put(&vec![0.0; samples.len()], None) } else { wav.put(samples, hi) }
                }
            };
            let stop = self.mic.open(Box::new(on))?;
            let (t, db, clock, off) = (them.clone(), self.db.clone(), origin.clone(), [self.paused.clone(), self.held.clone(), self.alone.clone()]);
            let ear = move |h: Heard| {
                let mut t = t.lock().unwrap();
                match h {
                    // Before the mic's first sample there's no meeting clock yet; that's a moment at most. Paused: left
                    // out, and the gap is silence once it resumes.
                    Heard::Audio(at, samples, hi) => {
                        if let Some(o) = origin.get().filter(|_| !off.iter().any(|q| q.load(std::sync::atomic::Ordering::Relaxed))) {
                            t.tap(on_clock(*o, at), samples, hi)
                        }
                    }
                    Heard::Apps(apps) if t.app_at.is_none() && !apps.is_empty() => {
                        t.app_at = Some(origin.get().map_or(0, |o| on_clock(*o, Instant::now())));
                        let _ = db.lock().unwrap().execute("UPDATE meeting SET source_app = ?1 WHERE id = ?2 AND source_app IS NULL", (&apps[0], id)); // the Teams tab, if named, stays the source
                    }
                    Heard::Apps(_) => {}
                    Heard::Failed(e) => {
                        eprintln!("meeting: can't hear the call: {e}");
                        t.failed = true;
                    }
                }
            };
            // Never lose the user's audio: the mic records even when the call can't be heard.
            let stop_them = self.them.open(Box::new(ear)).inspect_err(|e| {
                eprintln!("meeting: can't hear the call: {e}");
                them.lock().unwrap().failed = true;
            });
            Ok(Active { id, started: now, begun, stop, wav, stop_them: stop_them.ok(), them, origin: clock })
        };
        match open() {
            Ok(a) => {
                *slot = Some(a);
                drop(slot);
                if let Some((s, site)) = *self.mirrored.lock().unwrap() {
                    self.mark(id, 0, s, site); // what the button said when the meeting began
                }
                Ok(id)
            }
            Err(e) => {
                let _ = self.db.lock().unwrap().execute("DELETE FROM meeting WHERE id = ?1", [id]);
                let _ = std::fs::remove_dir_all(&folder);
                Err(e)
            }
        }
    }

    /// The call tab's sound starts coming: it's the source from here on. False if nothing is recording.
    pub fn tab_start(&self, source: &str) -> bool {
        let Some((id, _)) = self.running() else { return false };
        let _ = self.db.lock().unwrap().execute("UPDATE meeting SET source_app = ?1 WHERE id = ?2", (source, id));
        true
    }

    /// A tab frame (see `Track::put_tab`); dropped when nothing is recording or the meeting clock hasn't started.
    pub fn tab_audio(&self, at: Instant, ts: i64, samples: &[f32]) {
        let slot = self.active.lock().unwrap();
        let Some(a) = slot.as_ref().filter(|_| !self.call_off()) else { return };
        if let Some(o) = a.origin.get() {
            a.them.lock().unwrap().put_tab(on_clock(*o, at), ts, samples);
        }
    }

    /// The tab stream ended: the process tap is the Them track again.
    pub fn tab_stop(&self) {
        if let Some(a) = self.active.lock().unwrap().as_ref() {
            a.them.lock().unwrap().resume();
        }
    }

    /// Where meeting `id`'s pick on the pill is kept while the database refuses it (#478): beside its recording, so Delete
    /// takes it too. An older build doesn't read it.
    pub fn pick_file(&self, id: i64) -> PathBuf {
        self.dir.join("meetings").join(id.to_string()).join("stt_pick.json")
    }

    /// Meeting `id`'s pick in the file beside its recording, which the database refused, with the start it names. A
    /// file written for another meeting with this id (Delete couldn't remove it) isn't this one's (Q29). A file that is
    /// there but can't be read is an error that starts with `UNREAD_PICK`, never no pick (P5); not being able to read
    /// the meeting is another. `db` is held by the caller, so nothing clears the pick between this read and its use.
    pub fn file_pick(&self, db: &Connection, id: i64) -> Result<Option<(crate::stt::Pick, i64)>, String> {
        let file = match std::fs::read(self.pick_file(id)) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => Err(format!("Couldn't open the file: {e}.")),
            Ok(b) => serde_json::from_slice::<PickFile>(&b).map_err(|e| {
                eprintln!("meeting {id}: the pick file: {e}");
                "The file is damaged.".to_string()
            }),
        };
        let file = file.map_err(|e| format!("{UNREAD_PICK}. Use Transcribe again to choose how to write it up. {e}"))?;
        let started = started(db, id)?;
        Ok((file.started == Some(started)).then_some((file.pick, started)))
    }

    /// Keeps `pick` in the file beside meeting `id`'s recording, naming the meeting's `started` as the caller holds
    /// it (Q34). Written aside, synced, then renamed over the old file, so a failure leaves the old file as it was and
    /// a power cut never leaves it empty (Q42).
    pub fn keep_pick_file(&self, id: i64, pick: &crate::stt::Pick, started: i64) -> Result<(), String> {
        use std::io::Write;
        let file = PickFile { pick: pick.clone(), started: Some(started) };
        let json = serde_json::to_vec(&file).map_err(|e| e.to_string())?;
        let to = self.pick_file(id);
        let aside = to.with_extension("json.tmp");
        let kept = std::fs::File::create(&aside).and_then(|mut f| f.write_all(&json).and_then(|_| f.sync_all())).and_then(|_| std::fs::rename(&aside, &to));
        kept.map_err(|e| {
            let _ = std::fs::remove_file(&aside); // never read as a pick, and the next call writes over it
            e.to_string()
        })
    }

    /// Meeting `id` failed, for `why`.
    pub fn fail(&self, id: i64, why: &str) -> Result<(), String> {
        self.db.lock().unwrap().execute("UPDATE meeting SET state = 'failed', failure = ?1 WHERE id = ?2", (why, id)).map(drop).map_err(|e| format!("Couldn't save the meeting: {e}"))
    }

    /// The meetings a launch must finish: the app died or quit before they were written up.
    pub fn unfinished(&self) -> Vec<i64> {
        let db = self.db.lock().unwrap();
        let Ok(mut q) = db.prepare(&format!("SELECT id FROM meeting WHERE state IN {UNFINISHED} ORDER BY id")) else { return vec![] };
        q.query_map([], |r| r.get(0)).map(|r| r.flatten().collect()).unwrap_or_default()
    }

    /// Refuses a meeting that's gone, or still recording or being written up: Transcribe again waits for it.
    pub fn settled(&self, id: i64) -> Result<(), String> {
        let state: Option<String> = self.db.lock().unwrap().query_row("SELECT state FROM meeting WHERE id = ?1", [id], |r| r.get(0)).optional().map_err(|e| format!("Couldn't read the meeting: {e}"))?;
        match state.as_deref() {
            None => Err("That meeting isn't there anymore.".into()),
            Some("done" | "failed") => Ok(()),
            Some(_) => Err("That meeting is still being written up.".into()),
        }
    }

    /// Whether a failed meeting can be tried again.
    pub fn failed(&self, id: i64) -> bool {
        let state: Option<String> = self.db.lock().unwrap().query_row("SELECT state FROM meeting WHERE id = ?1", [id], |r| r.get(0)).optional().unwrap_or(None);
        state.is_some_and(|s| s == "failed")
    }

    /// Meeting `id`'s audio to play on its page: Me and the other side mixed, made the first time and kept in its
    /// folder, so Delete takes it with the rest. From the 48 kHz listening copy into `play.m4a`; a meeting recorded
    /// before there was one, from its 16 kHz tracks into `play.wav`. Where `echo.rs` found the mic only carried the call
    /// back from the speakers, the mic is muted: summed in, every remote word played twice, ~100 ms apart.
    /// shortcut: made once; a line Included later as the user's own stays muted. Remake it on Include if that matters.
    pub fn audio(&self, id: i64) -> Result<PathBuf, String> {
        let row: Option<(String, i64)> = self.db.lock().unwrap().query_row("SELECT state, started FROM meeting WHERE id = ?1", [id], |r| Ok((r.get(0)?, r.get(1)?))).optional().map_err(|e| format!("Couldn't read the meeting: {e}"))?;
        let Some((state, started)) = row else { return Err("That meeting isn't there anymore.".into()) };
        match state.as_str() {
            "done" | "failed" => {}
            // Still recording or being written up: a mix now would be cut short and kept.
            _ => return Err("The audio plays once the notes are written up.".into()),
        }
        let folder = self.dir.join("meetings").join(id.to_string());
        // The listening copy as recorded, or as `compact` kept it.
        let hq = |name: &str| [folder.join(format!("{name}.hq.wav")), folder.join(format!("{name}.m4a"))].into_iter().find(|p| p.exists());
        let (mic_hq, them_hq) = (hq("mic"), hq("them"));
        let rich = mic_hq.is_some() || them_hq.is_some();
        let (out, rate) = if rich { (folder.join("play.m4a"), HI) } else { (folder.join("play.wav"), RATE) };
        // One older than the meeting is a deleted meeting's with the same id, never this one's (Q31).
        if out.exists() && !older(&out, started) {
            return Ok(out);
        }
        let _ = std::fs::remove_file(folder.join("mix.wav")); // an older build's mix, echo and all; that build makes it again if it needs it
        let echo: Vec<(i64, i64)> = {
            let db = self.db.lock().unwrap();
            let mut q = db.prepare("SELECT start_ms, end_ms FROM segment WHERE meeting = ?1 AND speaker = 'Me' AND echo = 1 ORDER BY start_ms").map_err(|e| format!("Couldn't read the meeting: {e}"))?;
            q.query_map([id], |r| Ok((r.get(0)?, r.get(1)?))).and_then(|r| r.collect()).map_err(|e| format!("Couldn't read the meeting: {e}"))?
        };
        let mut temps = vec![folder.join("play.part.wav"), folder.join("play.part.m4a")];
        let made = (|| {
            // A kept-small copy is opened again for the mix.
            let mut source = |name: &str, hq: Option<PathBuf>| -> Result<PathBuf, String> {
                match hq {
                    None => Ok(folder.join(format!("{name}.wav"))),
                    Some(p) if p.extension().is_some_and(|e| e == "m4a") => {
                        let wav = folder.join(format!("{name}.part.wav"));
                        temps.push(wav.clone());
                        afconvert(&p, &wav, PCM).map(|_| wav)
                    }
                    Some(p) => Ok(p),
                }
            };
            let (mic, them) = if rich { (source("mic", mic_hq)?, source("them", them_hq)?) } else { (source("mic", None)?, source("them", None)?) };
            let track = |path: &std::path::Path| {
                // A crash before the first flush leaves no header at all: nothing was kept.
                let reader = (std::fs::metadata(path).map_or(0, |m| m.len()) >= 44).then(|| hound::WavReader::open(path).ok()).flatten();
                reader.into_iter().flat_map(|r| r.into_samples::<i16>().map_while(Result::ok))
            };
            let (mut me, mut them) = (track(&mic).peekable(), track(&them).peekable());
            if me.peek().is_none() && them.peek().is_none() {
                return Err("This meeting's audio isn't on this Mac anymore.".to_string());
            }
            let err = |e: hound::Error| format!("Couldn't get the meeting's audio ready: {e}");
            let spec = hound::WavSpec { channels: 1, sample_rate: rate, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
            let mut w = hound::WavWriter::create(&temps[0], spec).map_err(err)?;
            let gain = muted(&echo, rate);
            for s in mix(me.enumerate().map(|(i, s)| (s as f32 * gain(i)) as i16), them) {
                w.write_sample(s).map_err(err)?;
            }
            w.finalize().map_err(err)?;
            // Written aside and moved in whole, so a crash never leaves a short mix to be kept.
            let done = if rich { afconvert(&temps[0], &temps[1], AAC).map(|_| &temps[1])? } else { &temps[0] };
            std::fs::rename(done, &out).map_err(|e| format!("Couldn't get the meeting's audio ready: {e}"))
        })();
        for t in &temps {
            let _ = std::fs::remove_file(t);
        }
        made.map(|_| out)
    }

    /// Once a meeting is written up, its 48 kHz listening copy is kept as AAC (`<name>.m4a`, about 58 MB an hour a
    /// track instead of 345): Play is made from it, and nothing else reads it.
    pub fn compact(&self, id: i64) -> Result<(), String> {
        let folder = self.dir.join("meetings").join(id.to_string());
        for name in ["mic", "them"] {
            let (wav, part) = (folder.join(format!("{name}.hq.wav")), folder.join(format!("{name}.part.m4a")));
            if !wav.exists() {
                continue;
            }
            let kept = afconvert(&wav, &part, AAC).and_then(|_| std::fs::rename(&part, folder.join(format!("{name}.m4a"))).map_err(|e| e.to_string()));
            if let Err(e) = kept {
                let _ = std::fs::remove_file(&part);
                return Err(format!("Couldn't keep the meeting's audio small: {e}"));
            }
            let _ = std::fs::remove_file(&wav);
        }
        Ok(())
    }

    /// Renames meeting `id`; a blank name is refused.
    pub fn rename(&self, id: i64, title: &str) -> Result<(), String> {
        let title = title.trim();
        if title.is_empty() {
            return Err("A meeting needs a name.".into());
        }
        let title: String = title.chars().take(200).collect();
        let n = self.db.lock().unwrap().execute("UPDATE meeting SET title = ?1 WHERE id = ?2", (&title, id)).map_err(|e| format!("Couldn't rename the meeting: {e}"))?;
        if n == 0 { Err("That meeting isn't there anymore.".into()) } else { Ok(()) }
    }

    /// Deletes meeting `id`, or every meeting when none, with its transcript, summaries and audio. One still recording
    /// or being written up is left alone. The ids it deleted come back: a new meeting may already have one of them.
    pub fn delete(&self, id: Option<i64>) -> Result<Vec<i64>, String> {
        let err = |e: rusqlite::Error| format!("Couldn't delete the meeting: {e}");
        let ids: Vec<i64> = {
            let db = self.db.lock().unwrap();
            let ids: Vec<i64> = db
                .prepare(&format!("SELECT id FROM meeting WHERE (?1 IS NULL OR id = ?1) AND state NOT IN {UNFINISHED}"))
                .and_then(|mut q| q.query_map([id], |r| r.get(0)).and_then(|r| r.collect()))
                .map_err(err)?;
            let tx = db.unchecked_transaction().map_err(err)?;
            for m in &ids {
                for table in ["segment", "mute_event", "caption_event", "chunk_note", "summary", "markdown", "chat"] {
                    tx.execute(&format!("DELETE FROM {table} WHERE meeting = ?1"), [m]).map_err(err)?;
                }
                tx.execute("DELETE FROM meeting WHERE id = ?1", [m]).map_err(err)?;
            }
            tx.commit().map_err(err)?;
            ids
        };
        if id.is_some() && ids.is_empty() {
            return Err("That meeting is still being recorded or written up.".into());
        }
        // The rows are gone, so a folder left behind is only wasted space, never a broken meeting.
        for m in &ids {
            let _ = std::fs::remove_dir_all(self.dir.join("meetings").join(m.to_string()));
        }
        Ok(ids)
    }

    /// Writes up meeting `id` from its two tracks: Me from the mic, Them from the call, merged by time, `with` the
    /// Local model or an Endpoint (#45). An Endpoint never gets possibly-muted mic stretches: they go to the Local model.
    /// An Unavailable one sends nothing and leaves its chunks undone. `keep_done`: chunks an Endpoint already did for
    /// this meeting are kept (Retry, Transcribe locally), not redone. `progress` gets 0 to 1 as chunks finish, the last
    /// step being telling the voices on Them apart. Fails, with the reason kept in the meeting, without touching the audio.
    pub fn transcribe(&self, id: i64, stt: &dyn Stt, who: &dyn Voices, with: &Transcriber, keep_done: bool, progress: &mut dyn FnMut(f32)) -> Result<(), String> {
        let _one = self.job.lock().unwrap();
        let set = |sql: &str, p: &[&dyn rusqlite::ToSql]| self.db.lock().unwrap().execute(sql, p).map(drop).map_err(|e| format!("Couldn't save the meeting: {e}"));
        set("UPDATE meeting SET state = 'transcribing', failure = NULL WHERE id = ?1", &[&id])?;
        let done = crate::ai_log::about(Some(format!("meeting:{id}")), || self.write_up(id, stt, who, with, keep_done, progress));
        if let Err(e) = &done {
            let _ = self.fail(id, e);
        }
        done
    }

    /// Finished meetings the echo check never saw, or saw with an older detector: newest first.
    pub fn unchecked(&self) -> Vec<i64> {
        let db = self.db.lock().unwrap();
        let rows = db.prepare("SELECT id, echo FROM meeting WHERE state = 'done' ORDER BY started DESC, id DESC").and_then(|mut q| {
            q.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, Option<String>>(1)?))).and_then(|r| r.collect::<Result<Vec<_>, _>>())
        });
        let old = |e: &Option<String>| e.as_deref().and_then(|e| serde_json::from_str::<echo::Summary>(e).ok()).is_none_or(|s| s.version < echo::VERSION);
        rows.unwrap_or_default().into_iter().filter(|r| old(&r.1)).map(|r| r.0).collect()
    }

    /// Checks finished meeting `id` for echo from its stored lines and audio, without transcribing again. Waits
    /// while a write-up runs. True when it changed which lines are left out.
    pub fn check_echo(&self, id: i64) -> Result<bool, String> {
        let _one = self.job.lock().unwrap();
        let err = |e: rusqlite::Error| format!("Couldn't check the meeting for echo: {e}");
        let state: Option<String> = self.db.lock().unwrap().query_row("SELECT state FROM meeting WHERE id = ?1", [id], |r| r.get(0)).optional().map_err(err)?;
        if state.as_deref() != Some("done") {
            return Ok(false);
        }
        let folder = self.dir.join("meetings").join(id.to_string());
        // A track that can't be read counts as gone: the meeting is marked and never tried again.
        let (mic, them) = (wav_samples(&folder.join("mic.wav")).unwrap_or_default(), wav_samples(&folder.join("them.wav")).unwrap_or_default());
        let rows: Vec<(i64, i64, i64, String, String, bool)> = self.db.lock().unwrap()
            .prepare("SELECT id, start_ms, end_ms, speaker, text, echo FROM segment WHERE meeting = ?1 ORDER BY start_ms, id")
            .and_then(|mut q| q.query_map([id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?))).and_then(|r| r.collect()))
            .map_err(err)?;
        let (echoed, checked) = if mic.is_empty() {
            (vec![false; rows.len()], echo::Summary { version: echo::VERSION, skipped: Some("no audio".into()), ..Default::default() })
        } else {
            let said: Vec<echo::Said> = rows.iter().map(|r| echo::Said { start_ms: r.1, end_ms: r.2, me: r.3 == "Me", text: &r.4 }).collect();
            echo::judge(&mic, &them, &said)
        };
        let changed = rows.iter().zip(&echoed).any(|(r, e)| r.5 != *e);
        let mut db = self.db.lock().unwrap();
        let tx = db.transaction().map_err(err)?;
        for (r, e) in rows.iter().zip(&echoed).filter(|(r, e)| r.5 != **e) {
            tx.execute("UPDATE segment SET echo = ?2 WHERE id = ?1", (r.0, e)).map_err(err)?;
        }
        let note: Option<String> = tx.query_row("SELECT note FROM meeting WHERE id = ?1", [id], |r| r.get(0)).map_err(err)?;
        tx.execute("UPDATE meeting SET echo = ?2, note = ?3 WHERE id = ?1", (id, serde_json::to_string(&checked).ok(), echo_note(note, &checked))).map_err(err)?;
        tx.commit().map_err(err)?;
        Ok(changed)
    }

    /// The meeting's mute changes, in time order, ms from its start.
    fn timeline(&self, id: i64) -> Result<Vec<(i64, MuteState)>, String> {
        let db = self.db.lock().unwrap();
        let rows = db.prepare("SELECT at_ms, state FROM mute_event WHERE meeting = ?1 ORDER BY at_ms, id").and_then(|mut q| {
            q.query_map([id], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))).and_then(|r| r.collect::<Result<Vec<_>, _>>())
        });
        let rows = rows.map_err(|e| format!("Couldn't read the mute timeline: {e}"))?;
        Ok(rows.into_iter().map(|(at, s)| (at, match s.as_str() { "muted" => MuteState::Muted, "unmuted" => MuteState::Unmuted, _ => MuteState::Unknown })).collect())
    }

    /// The meeting's captions: `(ms from its start, name)`, in time order.
    fn captions(&self, id: i64) -> Result<Vec<(i64, String)>, String> {
        let db = self.db.lock().unwrap();
        let rows = db.prepare("SELECT at_ms, name FROM caption_event WHERE meeting = ?1 ORDER BY at_ms, id").and_then(|mut q| {
            q.query_map([id], |r| Ok((r.get(0)?, r.get(1)?))).and_then(|r| r.collect())
        });
        rows.map_err(|e| format!("Couldn't read the captions: {e}"))
    }

    fn captions_said_unavailable(&self, id: i64) -> bool {
        let c: Option<String> = self.db.lock().unwrap().query_row("SELECT captions FROM meeting WHERE id = ?1", [id], |r| r.get(0)).unwrap_or(None);
        c.is_some()
    }

    fn write_up(&self, id: i64, stt: &dyn Stt, who: &dyn Voices, with: &Transcriber, keep_done: bool, progress: &mut dyn FnMut(f32)) -> Result<(), String> {
        let folder = self.dir.join("meetings").join(id.to_string());
        let mic = wav_samples(&folder.join("mic.wav"))?;
        // The call's track may never have been made (the meeting ended as it started).
        let them = if folder.join("them.wav").exists() { wav_samples(&folder.join("them.wav"))? } else { vec![] };
        let rate = RATE as f64;
        let events = self.timeline(id)?;
        // Everything on this Mac, with nothing an Endpoint did to line up with.
        let local = matches!(with, Transcriber::Local(_)) && !keep_done;
        // Transcribe again on the Local model skips the speech check, so speech it missed can be got back for free (Q24).
        let check = (!local).then_some(stt);
        let (model, endpoint) = match with {
            Transcriber::Local(m) => (m.as_deref(), None),
            Transcriber::Endpoint(e) => (None, Some(Ok(e))),
            Transcriber::Unavailable(e) => (None, Some(Err(e))),
        };
        // With an Endpoint in play the mic is cut at its possibly-muted stretches too, so they stay on this Mac. The
        // timeline counts wall-clock ms, the mic samples: if they drifted apart, or a build before `ended` recorded it, all of the mic stays here.
        let (started, ended): (i64, Option<i64>) = self.db.lock().unwrap().query_row("SELECT started, ended FROM meeting WHERE id = ?1", [id], |r| Ok((r.get(0)?, r.get(1)?))).map_err(|e| format!("Couldn't read the meeting: {e}"))?;
        // More than `MAX_DRIFT` between how long the meeting ran and how long mic.wav is, or that isn't known.
        let drifted = ended.is_none_or(|e| (e - started - mic.len() as i64 * 1000 / RATE as i64).abs() > MAX_DRIFT);
        let hidden = if local { vec![] } else if !events.is_empty() && drifted { vec![(0, mic.len())] } else { private(&events, mic.len()) };
        let kept_path = folder.join("endpoint.json");
        // An older meeting's answers, left in a reused folder, are never this one's (Q27, #494).
        let mut kept: Kept = if older(&kept_path, started) { Kept::default() } else { std::fs::read(&kept_path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default() };
        match endpoint {
            Some(Ok(e)) if !keep_done || (kept.provider.as_str(), kept.model.as_str()) != (e.provider.as_str(), e.model.as_str()) => kept = Kept { provider: e.provider.clone(), model: e.model.clone(), off: e.off, chunks: vec![] },
            _ if !keep_done => kept.chunks.clear(),
            _ => {}
        }
        // shortcut: both tracks sit in memory as 16-bit samples (115 MB an hour each); stream from disk past a few hours.
        // Progress is the audio dealt with: checked, less what still waits for the Endpoint. It never goes back.
        let (all, mut shown) = ((mic.len() + them.len()) as f32, 0.0);
        progress(0.0);
        let mut report = |dealt: usize| {
            let p = if all > 0.0 { 0.95 * dealt as f32 / all } else { 0.0 };
            if p > shown {
                shown = p;
                progress(p);
            }
        };
        // Each chunk's words by the order the chunks were made, so uploads that end out of order change nothing (AC47).
        let mut got = vec![]; // (who, from, to, words)
        let (mut answers, mut used, mut sent, mut waiting, mut checked, mut silence) = (vec![], vec![], 0, 0, 0, None);
        let words = |segs: Vec<Segment>| segs.into_iter().map(|s| (s.start, s.end, s.text)).collect::<Vec<_>>();
        let send = endpoint.map(|e| move |n: usize, chunk: &[i16]| match e {
            Ok(e) => self.send(e, n, chunk),
            Err(why) => Err(why.clone()),
        });
        let done = uploading(send, |jobs, back| {
            let done = (|| -> Result<(), String> {
                for (who, s) in [("Me", &mic), ("Them", &them)] {
                    for (a, b, private) in if who == "Me" { runs(&hidden, s.len()) } else { runs(&[], s.len()) } {
                        let mut spoken = Spoken::new(b - a, self.chunk);
                        loop {
                            let before = spoken.at;
                            let Some(parts) = spoken.next(check, &s[a..b]) else { break };
                            checked += spoken.at - before;
                            for (x, y) in parts {
                                for (p, q) in cuts(&s[a + x..a + y], self.chunk) {
                                    let (from, to) = (a + x + p, a + x + q);
                                    let audio = &s[from..to];
                                    if audio.iter().all(|v| v.abs() < QUIET) {
                                        continue;
                                    }
                                    if !local && !private {
                                        if let Some(k) = kept.chunks.iter().position(|c| (c.who.as_str(), c.from, c.to) == (who, from, to)) {
                                            used.push(k);
                                            got.push((who, from, to, kept.chunks[k].said.clone()));
                                            continue;
                                        }
                                        if endpoint.is_some() {
                                            (sent, waiting) = (sent + 1, waiting + to - from);
                                            let _ = jobs.send((got.len(), sent, audio));
                                            got.push((who, from, to, vec![]));
                                            continue;
                                        }
                                    }
                                    let audio: Vec<f32> = audio.iter().map(|s| *s as f32 / 32768.0).collect();
                                    got.push((who, from, to, words(stt.transcribe(&audio, model)?)));
                                }
                            }
                            for (i, r) in back.try_iter() {
                                waiting -= got[i].2 - got[i].1;
                                answers.push((i, r));
                            }
                            report(checked - waiting);
                        }
                        silence = silence.take().or(spoken.why);
                    }
                }
                Ok(())
            })();
            // After an error of the Local model too: what was uploaded is kept, so a Retry doesn't send it again (Q20).
            while answers.len() < sent && let Ok((i, r)) = back.recv() {
                waiting -= got[i].2 - got[i].1;
                answers.push((i, r));
                report(checked - waiting);
            }
            done
        });
        let (reused, mut why) = (used.len(), String::new());
        answers.sort_by_key(|a| a.0);
        for (i, r) in answers {
            match r {
                Ok((segs, cost)) => {
                    let (who, from, to, said) = &mut got[i];
                    *said = words(segs);
                    used.push(kept.chunks.len());
                    kept.chunks.push(KeptChunk { who: who.to_string(), from: *from, to: *to, said: said.clone(), cost });
                }
                Err(e) => why = e,
            }
        }
        if sent > 0 && !kept.chunks.is_empty() && let Ok(json) = serde_json::to_vec(&kept) {
            let _ = std::fs::write(&kept_path, json); // without it, Retry sends those chunks again
        }
        done?;
        if !why.is_empty() {
            return Err(format!("{INCOMPLETE} ({} of {}): {why}", used.len(), sent + reused));
        }
        let mut said: Vec<(f64, f64, &str, String)> = vec![];
        for (who, at, _, segs) in got {
            let off = at as f64 / rate;
            said.extend(segs.into_iter().filter(|s| !s.2.trim().is_empty()).map(|s| (off + s.0 as f64, off + s.1 as f64, who, s.2.trim().to_string())));
        }
        // Which provider and model transcribed it, and the cost; none when it all ran on this Mac.
        let stt_record = (!used.is_empty()).then(|| {
            let cost = total(&used.iter().map(|&i| &kept.chunks[i].cost).collect::<Vec<_>>());
            let sent_ms = used.iter().map(|&i| kept.chunks[i].to - kept.chunks[i].from).sum::<usize>() as u64 * 1000 / RATE as u64;
            serde_json::json!({ "provider": kept.provider, "model": kept.model, "off": kept.off, "cost": cost, "sent_ms": sent_ms }).to_string()
        });
        said.sort_by(|a, b| a.0.total_cmp(&b.0)); // stable: Me before Them when they start together
        let spans: Vec<(i64, i64)> = said.iter().map(|s| ((s.0 * 1000.0).round() as i64, (s.1 * 1000.0).round() as i64)).collect();
        let them_lines: Vec<usize> = (0..said.len()).filter(|&i| said[i].2 == "Them").collect();
        // The call coming back through the speakers into the mic: kept, left out like a muted line.
        let lines: Vec<echo::Said> = said.iter().zip(&spans).map(|(s, &(start_ms, end_ms))| echo::Said { start_ms, end_ms, me: s.2 == "Me", text: &s.3 }).collect();
        let (echoed, checked) = echo::judge(&mic, &them, &lines);
        let (mut labels, mut note) = (vec![None; said.len()], None);
        if !them_lines.is_empty() {
            progress(0.95);
            // shortcut: the whole track goes to the model in one call (Sortformer streams it, keeping its voices straight); a model that can't take a long track needs chunking here.
            let audio: Vec<f32> = them.iter().map(|s| *s as f32 / 32768.0).collect();
            match who.diarize(&audio) {
                Ok(turns) => {
                    let names = self.captions(id)?;
                    let me: Vec<_> = (0..said.len()).filter(|&i| said[i].2 == "Me" && !echoed[i]).map(|i| spans[i]).collect();
                    let got = speakers::label(&them_lines.iter().map(|&i| spans[i]).collect::<Vec<_>>(), &me, &turns, &names);
                    for (&i, l) in them_lines.iter().zip(got) {
                        labels[i] = l;
                    }
                    if names.is_empty() && self.captions_said_unavailable(id) {
                        note = Some(format!("{} captions weren't available, so voices are numbered.", mirrored_from(&self.db.lock().unwrap(), id).name()));
                    }
                }
                Err(e) => note = Some(format!("Couldn't tell voices apart: {e}")),
            }
        }
        if let Some(why) = silence {
            let skipped = format!("Silence wasn't skipped: {why}");
            note = Some(note.map_or(skipped.clone(), |v| format!("{v} · {skipped}")));
        }
        let note = echo_note(note, &checked);
        let checked = serde_json::to_string(&checked).ok();
        let mut db = self.db.lock().unwrap();
        let save = |db: &mut Connection| -> rusqlite::Result<()> {
            let tx = db.transaction()?;
            tx.execute("DELETE FROM segment WHERE meeting = ?1", [id])?; // a retry starts clean
            for ((((_, _, who, text), (start, end)), label), echo) in said.iter().zip(&spans).zip(&labels).zip(&echoed) {
                let mute = if *who == "Me" { mute_of(&events, *start, *end).map(MuteState::as_str) } else { None };
                tx.execute("INSERT INTO segment(meeting, start_ms, end_ms, speaker, text, mute, label, echo) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)", (id, start, end, who, text, mute, label, echo))?;
            }
            // A meeting cut off by a crash never got its length.
            tx.execute("UPDATE meeting SET state = 'done', failure = NULL, note = ?3, duration_ms = COALESCE(duration_ms, ?2), stt = ?4, echo = ?5 WHERE id = ?1", (id, mic.len() as i64 * 1000 / RATE as i64, &note, &stt_record, &checked))?;
            tx.commit()
        };
        save(&mut db).map_err(|e| format!("Couldn't save the notes: {e}"))?;
        for play in ["play.wav", "play.m4a"] {
            let _ = std::fs::remove_file(folder.join(play)); // made from the old lines' echo; the next Play makes it again
        }
        Ok(())
    }

    /// Sends chunk number `n` to the Endpoint, tried `RETRIES` more times with doubling waits.
    fn send(&self, e: &crate::ai::SttEndpoint, n: usize, chunk: &[i16]) -> Answer {
        let (wav, step) = (wav_bytes(chunk), format!("chunk {n}"));
        let mut r = e.send(&wav, Some(step.clone()));
        for k in 0..RETRIES {
            if r.is_ok() {
                break;
            }
            std::thread::sleep(self.backoff * 2u32.pow(k));
            r = e.send(&wav, Some(step.clone()));
        }
        r
    }

    /// Stops the recording and keeps it: the audio is finished and the meeting is marked recorded. Returns its id and
    /// start (unix ms).
    pub fn stop(&self) -> Result<Option<(i64, i64)>, String> {
        let Some(a) = self.active.lock().unwrap().take() else { return Ok(None) };
        (a.stop)();
        self.level.store(0, std::sync::atomic::Ordering::Relaxed);
        self.paused.store(false, std::sync::atomic::Ordering::Relaxed);
        self.call_muted.store(false, std::sync::atomic::Ordering::Relaxed);
        self.held.store(false, std::sync::atomic::Ordering::Relaxed);
        if let Some(stop) = a.stop_them {
            stop();
        }
        let wav = a.wav.lock().unwrap().take().ok_or("The recording was already closed.")?;
        let ms = wav.len() as i64 * 1000 / RATE as i64;
        // Both tracks last the whole meeting: Them is silence after the call's last sound, or all of it if no app joined.
        let mut them = a.them.lock().unwrap();
        them.resume();
        them.pad(wav.len() as u64);
        let them = them.wav.take().ok_or("The recording was already closed.")?;
        wav.finalize()?;
        them.finalize()?;
        self.db
            .lock()
            .unwrap()
            .execute("UPDATE meeting SET duration_ms = ?1, state = 'recorded', ended = ?3 WHERE id = ?2", (ms, a.id, a.started + a.begun.elapsed().as_millis() as i64))
            .map_err(|e| format!("Couldn't save the meeting: {e}"))?;
        Ok(Some((a.id, a.started)))
    }
}

/// A meeting as the Meetings list shows it.
#[derive(serde::Serialize, Debug, PartialEq)]
pub struct Row {
    pub id: i64,
    pub title: String,
    pub started: i64,
    pub duration_ms: Option<i64>,
    pub source_app: Option<String>,
    /// "recorded", "transcribing", "done" or "failed".
    pub state: String,
    pub failure: Option<String>,
    /// A one-line thing worth knowing about a finished meeting, like why voices weren't told apart.
    pub note: Option<String>,
    /// Failed with an Endpoint's chunks undone: it offers Transcribe locally beside Try again.
    pub incomplete: bool,
    /// Failed because its pick beside the recording can't be read: it offers Transcribe again instead of Try again (Q26).
    pub unread_pick: bool,
    /// Skipped on the pill (`SKIPPED`): it offers Write up instead of Try again.
    pub skipped: bool,
    /// The folder it's filed in (`folders.rs`); none is the Inbox.
    pub folder: Option<i64>,
    /// A suggested folder not yet taken or dismissed, `{folder}`, or why suggesting failed, `{error}`.
    pub hint: Option<serde_json::Value>,
}

/// The meeting's note with how many lines echo left out, after any note about voices. An earlier check's count goes.
fn echo_note(note: Option<String>, checked: &echo::Summary) -> Option<String> {
    const SAID: &str = "Your speakers played the call into the mic";
    let note = note.and_then(|v| v.split(" · ").filter(|p| !p.starts_with(SAID)).map(String::from).reduce(|a, b| format!("{a} · {b}")));
    if checked.lines == 0 {
        return note;
    }
    let n = checked.lines;
    let echo = format!("{SAID}: {n} line{} that repeated it {} left out.", if n == 1 { "" } else { "s" }, if n == 1 { "is" } else { "are" });
    Some(note.map_or(echo.clone(), |v| format!("{v} · {echo}")))
}

/// The state of the mute button over a stretch of speech, from the timeline: the state that covers more than half
/// of it, else `Unknown` (shown, never hidden). Before the first change it's `Unknown`. None when the add-on never
/// reported, so a meeting without it has no marks.
// shortcut: a line is judged whole; a long line that's half muted is shown, not split. Split at the change if that proves too coarse.
fn mute_of(events: &[(i64, MuteState)], start: i64, end: i64) -> Option<MuteState> {
    if events.is_empty() {
        return None;
    }
    let end = end.max(start + 1); // a zero-length line still falls somewhere
    let mut over = [0i64; 3];
    let slot = |s: MuteState| match s { MuteState::Unmuted => 0, MuteState::Muted => 1, MuteState::Unknown => 2 };
    let (mut from, mut state) = (i64::MIN / 2, MuteState::Unknown);
    for (t, s) in events.iter().copied().chain([(i64::MAX / 2, MuteState::Unknown)]) {
        over[slot(state)] += (end.min(t) - start.max(from)).max(0);
        (from, state) = (t, s);
    }
    Some(match over {
        [u, _, _] if u * 2 > end - start => MuteState::Unmuted,
        [_, m, _] if m * 2 > end - start => MuteState::Muted,
        _ => MuteState::Unknown,
    })
}

#[derive(serde::Serialize, Debug, PartialEq, Clone)]
pub struct Line {
    pub id: i64,
    /// "Me", or for the other side "Speaker 2", a name from the captions, or "Them" when voices weren't told apart.
    pub speaker: String,
    pub start_ms: i64,
    pub end_ms: i64,
    /// Empty when `hidden`: what's left out never leaves the backend.
    pub text: String,
    /// The line as transcript cleanup wrote it, when it did; none when `hidden`.
    pub clean: Option<String>,
    /// Said while the add-on showed the mic muted.
    pub muted: bool,
    pub included: bool,
    /// The call coming back through the speakers into the mic, not the user (`echo.rs`).
    pub echo: bool,
    /// Muted and not kept by the setting, or echo, and not included: collapsed on the page, out of Copy and anything sent to an AI.
    pub hidden: bool,
}

/// One meeting and what was said in it, for its page.
#[derive(serde::Serialize, Debug, PartialEq)]
pub struct Page {
    #[serde(flatten)]
    pub meeting: Row,
    pub segments: Vec<Line>,
    /// The last transcript cleanup run, `{provider, model, cost}`; none when it never ran.
    pub cleanup: Option<serde_json::Value>,
    /// The Endpoint that transcribed it, `{provider, model, off, cost}` (no cost while it runs); none when the Local model did.
    pub stt: Option<serde_json::Value>,
    /// It has a window video, at `meeting://localhost/video-<id>`.
    pub video: bool,
}

/// Every meeting, newest first. The one still recording isn't in it: the list shows it as its live card.
pub fn list(db: &Connection) -> Result<Vec<Row>, String> {
    let sql = "SELECT m.id, m.title, m.started, m.duration_ms, m.source_app, m.state, m.failure, m.note, f.id, m.folder_hint FROM meeting m LEFT JOIN folder f ON f.id = m.folder WHERE m.state <> 'recording' ORDER BY m.started DESC, m.id DESC";
    let rows = db.prepare(sql).and_then(|mut q| {
        q.query_map([], |r| Ok(Row { id: r.get(0)?, title: r.get(1)?, started: r.get(2)?, duration_ms: r.get(3)?, source_app: r.get(4)?, state: r.get(5)?, failure: r.get(6)?, note: r.get(7)?, incomplete: false, unread_pick: false, skipped: false, folder: r.get(8)?, hint: r.get::<_, Option<String>>(9)?.and_then(|h| serde_json::from_str(&h).ok()) })).and_then(|r| r.collect())
    });
    let mut rows: Vec<Row> = rows.map_err(|e| format!("Couldn't read your meetings: {e}"))?;
    rows.iter_mut().for_each(|r| {
        r.incomplete = r.state == "failed" && r.failure.as_deref().is_some_and(|f| f.starts_with(INCOMPLETE));
        r.unread_pick = r.state == "failed" && r.failure.as_deref().is_some_and(|f| f.starts_with(UNREAD_PICK));
        r.skipped = r.state == "failed" && r.failure.as_deref() == Some(SKIPPED);
    });
    Ok(rows)
}

/// The meetings whose title, app, transcript, speaker names or summaries hold `q`, for the Meetings list's search.
/// shortcut: LIKE folds case for ASCII only, so "émile" won't find "Émile"; move to FTS5 if that matters.
pub fn search(db: &Connection, q: &str) -> Result<Vec<i64>, String> {
    let like = format!("%{}%", q.trim().replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_"));
    db.prepare(
        "SELECT id FROM meeting WHERE state <> 'recording' AND (title LIKE ?1 ESCAPE '\\' OR source_app LIKE ?1 ESCAPE '\\'
           OR id IN (SELECT meeting FROM segment WHERE text LIKE ?1 ESCAPE '\\' OR clean LIKE ?1 ESCAPE '\\' OR label LIKE ?1 ESCAPE '\\')
           OR id IN (SELECT meeting FROM summary WHERE text LIKE ?1 ESCAPE '\\'))",
    )
    .and_then(|mut st| st.query_map([like], |r| r.get(0)).and_then(|r| r.collect()))
    .map_err(|e| format!("Couldn't search your meetings: {e}"))
}

pub fn page(db: &Connection, id: i64) -> Result<Page, String> {
    let meeting = list(db)?.into_iter().find(|m| m.id == id).ok_or("That meeting isn't there anymore.")?;
    let (cleanup, stt): (Option<String>, Option<String>) = db.query_row("SELECT cleanup, stt FROM meeting WHERE id = ?1", [id], |r| Ok((r.get(0)?, r.get(1)?))).map_err(|e| format!("Couldn't read the meeting: {e}"))?;
    let json = |c: Option<String>| c.and_then(|c| serde_json::from_str(&c).ok());
    Ok(Page { meeting, segments: lines(db, id)?, cleanup: json(cleanup), stt: json(stt), video: false })
}

/// Whose call page meeting `id`'s mute state was mirrored from: the last report's, Teams if none.
fn mirrored_from(db: &Connection, id: i64) -> Site {
    let source: Option<String> = db.query_row("SELECT source FROM mute_event WHERE meeting = ?1 ORDER BY id DESC LIMIT 1", [id], |r| r.get(0)).optional().unwrap_or(None);
    source.map_or(Site::Teams, |s| Site::parse(&s))
}

const LINE: &str = "SELECT id, COALESCE(label, speaker), start_ms, text, mute, included, clean, end_ms, echo, meeting FROM segment";

/// Whether meeting `id`'s muted lines are kept, by the setting for the call page it was mirrored from.
fn keeps_muted(notes: &Notes, db: &Connection, id: i64) -> bool {
    match mirrored_from(db, id) {
        Site::Teams => notes.keep_teams,
        Site::Meet => notes.keep_meet,
        Site::Other => false,
    }
}

/// A row of `LINE` as a line, left out or not.
fn line(r: &rusqlite::Row, keep: bool) -> rusqlite::Result<Line> {
    let (mute, included, echo): (Option<String>, bool, bool) = (r.get(4)?, r.get(5)?, r.get(8)?);
    let muted = mute.as_deref() == Some("muted");
    let hidden = (muted && !keep || echo) && !included;
    Ok(Line { id: r.get(0)?, speaker: r.get(1)?, start_ms: r.get(2)?, end_ms: r.get(7)?, text: if hidden { String::new() } else { r.get(3)? }, clean: if hidden { None } else { r.get(6)? }, muted, included, echo, hidden })
}

pub(crate) fn lines(db: &Connection, id: i64) -> Result<Vec<Line>, String> {
    let keep = keeps_muted(&get(db)?, db, id);
    db.prepare(&format!("{LINE} WHERE meeting = ?1 ORDER BY start_ms, id"))
        .and_then(|mut q| q.query_map([id], |r| line(r, keep)).and_then(|r| r.collect()))
        .map_err(|e| format!("Couldn't read the meeting: {e}"))
}

/// Every meeting's lines, as `lines` gives them, in one read: `segment` has no index on `meeting`, so a read per
/// meeting scans the table once per meeting (1.5 s for 400 meetings of 300 lines, release build).
pub(crate) fn lines_by_meeting(db: &Connection) -> Result<std::collections::HashMap<i64, Vec<Line>>, String> {
    let notes = get(db)?;
    let mut keep = std::collections::HashMap::new();
    let mut all: std::collections::HashMap<i64, Vec<Line>> = std::collections::HashMap::new();
    let err = |e: rusqlite::Error| format!("Couldn't read the meeting: {e}");
    let mut q = db.prepare(&format!("{LINE} ORDER BY meeting, start_ms, id")).map_err(err)?;
    let mut rows = q.query([]).map_err(err)?;
    while let Some(r) = rows.next().map_err(err)? {
        let id: i64 = r.get(9).map_err(err)?;
        let k = *keep.entry(id).or_insert_with(|| keeps_muted(&notes, db, id));
        all.entry(id).or_default().push(line(r, k).map_err(err)?);
    }
    Ok(all)
}

/// The one way a meeting's words leave it, for Copy and for anything sent to an AI provider: "Me 00:12\nwhat was said",
/// a blank line between. Lines said while muted are left out unless included or kept. A cleaned line goes as cleaned,
/// unless `original`.
pub fn outgoing(db: &Connection, id: i64, original: bool) -> Result<String, String> {
    let text = |l: &Line| if original { l.text.clone() } else { l.clean.clone().unwrap_or_else(|| l.text.clone()) };
    Ok(lines(db, id)?.iter().filter(|l| !l.hidden).map(|l| format!("{} {}\n{}", l.speaker, clock(l.start_ms), text(l))).collect::<Vec<_>>().join("\n\n"))
}

/// Keeps these lines in the notes, with their "said while muted" marker.
pub fn include(db: &Connection, ids: &[i64]) -> Result<(), String> {
    for id in ids {
        db.execute("UPDATE segment SET included = 1 WHERE id = ?1", [id]).map_err(|e| format!("Couldn't keep that line: {e}"))?;
    }
    Ok(())
}

/// Renames speaker `from` to `to` on every line of meeting `id`. A name another speaker has merges the two.
/// The Summary's chunk notes are keyed by their input, so the next run redoes the parts this speaker is in.
pub fn rename_speaker(db: &Connection, id: i64, from: &str, to: &str) -> Result<(), String> {
    let to = to.trim();
    if from == "Me" {
        return Err("Me is you. Only the other side's speakers can be renamed.".into());
    }
    if to.is_empty() {
        return Err("A speaker needs a name.".into());
    }
    if to.eq_ignore_ascii_case("me") {
        return Err("Me is you. Pick another name.".into());
    }
    let err = |e: rusqlite::Error| format!("Couldn't rename the speaker: {e}");
    db.execute("UPDATE segment SET label = ?3 WHERE meeting = ?1 AND speaker <> 'Me' AND COALESCE(label, speaker) = ?2", (id, from, to)).map_err(err)?;
    // "Them" is also an ordinary word, so a summary written about "Them" keeps it.
    if from != "Them" {
        let texts: Vec<(i64, String)> = db
            .prepare("SELECT id, text FROM summary WHERE meeting = ?1")
            .and_then(|mut q| q.query_map([id], |r| Ok((r.get(0)?, r.get(1)?)))?.collect())
            .map_err(err)?;
        for (sid, text) in texts {
            let renamed = replace_name(&text, from, to);
            if renamed != text {
                db.execute("UPDATE summary SET text = ?2 WHERE id = ?1", (sid, renamed)).map_err(err)?;
            }
        }
    }
    Ok(())
}

/// `from` replaced by `to` where it stands as a whole name: "Speaker 2" but not "Speaker 20" or "Speaker 2s".
fn replace_name(text: &str, from: &str, to: &str) -> String {
    let word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
    let (mut out, mut rest) = (String::with_capacity(text.len()), text);
    while let Some(i) = rest.find(from) {
        out.push_str(&rest[..i]);
        let whole = !word(out.chars().last()) && !word(rest[i + from.len()..].chars().next());
        out.push_str(if whole { to } else { from });
        rest = &rest[i + from.len()..];
    }
    out.push_str(rest);
    out
}

/// "Today 14:05", "Yesterday 09:00" or "3 Nov 14:05", on this Mac's clock: the menubar's Recent items.
pub fn when(ms: i64, now: i64) -> String {
    // The local day number and broken-down time of `ms`.
    let local = |ms: i64| {
        let t = (ms / 1000) as libc::time_t;
        let mut tm: libc::tm = unsafe { std::mem::zeroed() };
        unsafe { libc::localtime_r(&t, &mut tm) };
        ((t as i64 + tm.tm_gmtoff as i64).div_euclid(86_400), tm)
    };
    let ((day, tm), (today, _)) = (local(ms), local(now));
    const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let at = format!("{:02}:{:02}", tm.tm_hour, tm.tm_min);
    match today - day {
        0 => format!("Today {at}"),
        1 => format!("Yesterday {at}"),
        _ => format!("{} {} {at}", tm.tm_mday, MONTHS[tm.tm_mon as usize % 12]),
    }
}

/// "mm:ss", like the design's `fmtDur`.
pub fn clock(ms: i64) -> String {
    let s = ms.max(0) / 1000;
    format!("{:02}:{:02}", s / 60, s % 60)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    #[test]
    fn capture_hands_on_a_48k_listening_copy_three_samples_to_each_16k_one() {
        let mut c = Chunks::new(44_100, 2);
        let (mut lo, mut hi, mut all) = (0, 0, vec![]);
        let mut each = |l: &[f32], h: Option<&[f32]>| {
            let h = h.expect("capture always has the listening copy");
            assert_eq!(h.len(), 3 * l.len());
            (lo, hi) = (lo + l.len(), hi + h.len());
            all.extend_from_slice(h);
        };
        let second: Vec<f32> = (0..88_200).map(|i| ((i / 2) as f32 * 0.05).sin() * 0.2).collect();
        for piece in second.chunks(1_234) {
            c.push(piece, false, &mut each);
        }
        c.push(&[], true, &mut each);
        assert_eq!((lo, hi), (16_000, 48_000));
        let z: Vec<usize> = (1_000..47_000).filter(|&i| all[i] == 0.0).collect(); assert!(z.is_empty(), "no gap padded in mid-stream: {} at {:?}..{:?}", z.len(), z.first(), z.last());
    }

    /// Hands `on` that many 16 kHz samples of a tone at once, like a mic that already heard it, with its 48 kHz copy
    /// as a real mic's capture always has.
    pub(crate) struct Fake(pub usize);
    impl Mic for Fake {
        fn open(&self, mut on: Sink) -> Result<Stop, String> {
            let lo: Vec<f32> = (0..self.0).map(|i| (i as f32 / 50.0).sin() * 0.5).collect();
            let hi: Vec<f32> = (0..self.0 * UP).map(|i| (i as f32 / 150.0).sin() * 0.5).collect();
            on(&lo, Some(&hi));
            Ok(Box::new(|| {}))
        }
    }

    /// A call: hands `on` what's in it at once, heard `at` seconds from now (before, if negative).
    pub(crate) struct Call(pub Vec<(f64, Event)>);
    #[derive(Clone)]
    pub(crate) enum Event {
        Apps(&'static str),
        Audio(f32, usize),
        Failed,
    }
    impl Them for Call {
        fn open(&self, mut on: Ear) -> Result<Stop, String> {
            let now = Instant::now();
            for (at, e) in self.0.clone() {
                match e {
                    Event::Apps(a) => on(Heard::Apps(vec![a.into()])),
                    Event::Audio(v, n) => {
                        let d = Duration::from_secs_f64(at.abs());
                        on(Heard::Audio(if at < 0.0 { now - d } else { now + d }, &vec![v; n], None))
                    }
                    Event::Failed => on(Heard::Failed("denied".into())),
                }
            }
            Ok(Box::new(|| {}))
        }
    }

    /// A call that keeps the ear it's given, so a test can hand it sound at a moment on the meeting's own clock.
    #[derive(Clone, Default)]
    struct Kept(Arc<Mutex<Option<Ear>>>);
    impl Them for Kept {
        fn open(&self, on: Ear) -> Result<Stop, String> {
            *self.0.lock().unwrap() = Some(on);
            Ok(Box::new(|| {}))
        }
    }

    fn meetings(dir: &std::path::Path, mic: impl Mic + 'static) -> Meetings {
        meetings_with(dir, mic, Call(vec![]))
    }

    fn meetings_with(dir: &std::path::Path, mic: impl Mic + 'static, them: impl Them + 'static) -> Meetings {
        Meetings::new(Arc::new(Mutex::new(crate::storage::open(dir).unwrap())), dir.into(), Box::new(mic), Box::new(them))
    }

    /// The running meeting's clock start: when the mic's first sample was heard.
    fn origin(m: &Meetings) -> Instant {
        *m.active.lock().unwrap().as_ref().unwrap().origin.get().expect("the mic's first sample starts the clock")
    }

    fn samples(path: std::path::PathBuf) -> Vec<i16> {
        hound::WavReader::open(path).unwrap().into_samples::<i16>().map(Result::unwrap).collect()
    }

    fn track() -> (tempfile::TempDir, Track) {
        let tmp = tempfile::tempdir().unwrap();
        let wav = create(tmp.path().join("them.wav")).unwrap();
        (tmp, Track { wav: Some(Rec::lo(wav)), ..Default::default() })
    }

    #[test]
    fn them_is_silence_before_the_first_sound_and_in_gaps_but_not_for_jitter() {
        let (_tmp, mut t) = track();
        let r = RATE as u64;
        t.put(2 * r, &[0.5; RATE as usize], None); // the first second of sound ends at 2 s
        assert_eq!(t.written(), 2 * r, "a second of silence first");
        t.put(3 * r + 100, &[0.5; RATE as usize], None); // 100 samples late: jitter
        assert_eq!(t.written(), 3 * r);
        t.put(6 * r, &[0.5; RATE as usize], None); // nothing from 3 s to 5 s
        assert_eq!(t.written(), 6 * r);
        let wav = t.wav.take().unwrap();
        wav.finalize().unwrap();
        let s = samples(_tmp.path().join("them.wav"));
        let loud = |a: u64, b: u64| s[a as usize..b as usize].iter().all(|v| *v != 0);
        let quiet = |a: u64, b: u64| s[a as usize..b as usize].iter().all(|v| *v == 0);
        assert!(quiet(0, r) && loud(r, 3 * r) && quiet(3 * r, 5 * r) && loud(5 * r, 6 * r));
    }

    fn finish(t: &mut Track, dir: &std::path::Path) -> Vec<i16> {
        t.wav.take().unwrap().finalize().unwrap();
        samples(dir.join("them.wav"))
    }

    #[test]
    fn tab_frames_follow_each_other_whatever_their_arrival_and_a_gap_in_capture_time_is_silence() {
        let (tmp, mut t) = track();
        let (r, f) = (RATE as u64, 1600);
        t.put_tab(2 * r, 1000, &[0.5; 1600]); // the first one is placed by arrival: a second and a half of silence before it
        t.put_tab(2 * r + 3000, 1100, &[0.5; 1600]); // late, then...
        t.put_tab(2 * r + 3100, 1200, &[0.5; 1600]); // ...bunched up: still end to end
        assert_eq!(t.written(), 2 * r + 2 * f);
        t.put_tab(2 * r + 4000, 2100, &[0.5; 1600]); // 800 ms of the capture never arrived
        assert_eq!(t.written(), 2 * r + 3 * f + 800 * 16);
        let s = finish(&mut t, tmp.path());
        let loud = |a: u64, b: u64| s[a as usize..b as usize].iter().all(|v| *v != 0);
        let quiet = |a: u64, b: u64| s[a as usize..b as usize].iter().all(|v| *v == 0);
        assert!(quiet(0, 2 * r - f) && loud(2 * r - f, 2 * r + 2 * f) && quiet(2 * r + 2 * f, 2 * r + 2 * f + 800 * 16) && loud(2 * r + 2 * f + 800 * 16, 2 * r + 3 * f + 800 * 16));
    }

    #[test]
    fn the_tap_is_held_while_the_tab_flows_and_takes_over_without_a_hole_when_it_stops_short() {
        let (tmp, mut t) = track();
        let (r, f) = (RATE as u64, 1600);
        t.tap(r, &[0.25; 16000], None); // before the tab: the tap writes
        for i in 0..10 {
            t.put_tab(r + f * (i + 1), i as i64 * 100, &[0.5; 1600]); // a second of tab, from 1 s to 2 s
        }
        assert_eq!(t.written(), 2 * r);
        // The tap keeps hearing everything, tab's sound included; none of it is written while the tab is live.
        for i in 1..30 {
            t.tap(r + f * i, &[0.25; 1600], None);
        }
        // Frames stopped at 2 s; the first tap chunk 2 s later (4 s) finds the stream gone, and the tap's sound since comes out.
        assert_eq!(t.written(), 2 * r, "held until the tab was declared gone");
        t.tap(r + f * 30, &[0.25; 1600], None);
        assert_eq!(t.written(), 4 * r, "no hole from the tab's last frame to the tap's next sound");
        let s = finish(&mut t, tmp.path());
        assert!(s[..r as usize].iter().all(|v| *v == 8191));
        assert!(s[r as usize..2 * r as usize].iter().all(|v| *v == 16383), "the tab's second is the tab's, not the tap's");
        assert!(s[2 * r as usize..].iter().all(|v| *v == 8191));
    }

    #[test]
    fn a_meeting_takes_the_tab_as_its_source_and_them_lasts_the_whole_meeting() {
        let tmp = tempfile::tempdir().unwrap();
        let m = meetings_with(tmp.path(), Fake(RATE as usize * 4), Call(vec![(0.0, Event::Apps("Google Chrome"))]));
        assert!(!m.tab_start("Teams (Chrome tab)"), "nothing recording");
        let id = m.start(1_000).unwrap();
        assert!(m.tab_start("Teams (Chrome tab)"));
        let now = Instant::now();
        for i in 0..5u32 {
            m.tab_audio(now - Duration::from_millis(100 * (5 - i as u64)), 5000 + 100 * i as i64, &[0.5; 1600]);
        }
        m.tab_stop();
        m.stop().unwrap();
        let (mic, them) = (samples(tmp.path().join(format!("meetings/{id}/mic.wav"))), samples(tmp.path().join(format!("meetings/{id}/them.wav"))));
        assert_eq!(them.len(), mic.len());
        assert_eq!(them.iter().filter(|v| **v != 0).count(), 5 * 1600);
        let src: Option<String> = m.db.lock().unwrap().query_row("SELECT source_app FROM meeting WHERE id = ?1", [id], |r| r.get(0)).unwrap();
        assert_eq!(src.as_deref(), Some("Teams (Chrome tab)"), "Chrome on the mic doesn't take it back");
    }

    #[test]
    fn a_tap_that_only_gives_silence_with_an_app_on_the_call_is_deaf() {
        let (_tmp, mut t) = track();
        let r = RATE as u64;
        t.put(30 * r, &[0.0; 160], None);
        assert!(!t.deaf(), "no app on the mic yet: silence is right");
        t.app_at = Some(30 * r);
        t.put(30 * r + DEAF - 160, &[0.0; 160], None);
        assert!(!t.deaf(), "not long enough yet");
        t.put(30 * r + DEAF, &[0.0; 160], None);
        assert!(t.deaf());
        t.put(30 * r + DEAF + 160, &[0.1; 160], None);
        assert!(!t.deaf(), "someone spoke");
        let (_tmp, mut t) = track();
        t.failed = true;
        assert!(t.deaf());
    }

    #[test]
    fn them_wav_lines_up_with_mic_wav_and_the_first_app_is_the_source() {
        let tmp = tempfile::tempdir().unwrap();
        let kept = Kept::default();
        let m = meetings_with(tmp.path(), Fake(RATE as usize * 4), kept.clone());
        let id = m.start(1_000).unwrap();
        // Zoom's half second of sound ends 3 s into the meeting clock, so it starts at 2.5 s.
        let o = origin(&m);
        let mut g = kept.0.lock().unwrap();
        let ear = g.as_mut().unwrap();
        ear(Heard::Apps(vec!["Zoom".into()]));
        ear(Heard::Audio(o + Duration::from_secs(3), &vec![0.5; RATE as usize / 2], None));
        ear(Heard::Apps(vec!["Google Chrome".into()]));
        drop(g);
        assert!(!m.deaf());
        m.stop().unwrap();
        let (mic, them) = (samples(tmp.path().join(format!("meetings/{id}/mic.wav"))), samples(tmp.path().join(format!("meetings/{id}/them.wav"))));
        assert_eq!(them.len(), mic.len(), "Them lasts the whole meeting");
        let first = them.iter().position(|v| *v != 0).unwrap() as i64;
        assert!((first - RATE as i64 * 5 / 2).abs() < RATE as i64 / 20, "starts at 2.5 s on the mic's clock, not {first}");
        let src: Option<String> = m.db.lock().unwrap().query_row("SELECT source_app FROM meeting WHERE id = ?1", [id], |r| r.get(0)).unwrap();
        assert_eq!(src.as_deref(), Some("Zoom"));
    }

    /// The mic's first write takes 200 ms, as on a loaded machine, and the call's sound still lands at 2.5 s.
    #[test]
    fn them_wav_lines_up_with_mic_wav_when_the_mic_is_slow_to_write() {
        struct Slow(Fake);
        impl Mic for Slow {
            fn open(&self, on: Sink) -> Result<Stop, String> {
                let stop = self.0.open(on)?;
                std::thread::sleep(Duration::from_millis(200));
                Ok(stop)
            }
        }
        let tmp = tempfile::tempdir().unwrap();
        let kept = Kept::default();
        let m = meetings_with(tmp.path(), Slow(Fake(RATE as usize * 4)), kept.clone());
        let id = m.start(1_000).unwrap();
        let o = origin(&m);
        let mut g = kept.0.lock().unwrap();
        let ear = g.as_mut().unwrap();
        ear(Heard::Apps(vec!["Zoom".into()]));
        ear(Heard::Audio(o + Duration::from_secs(3), &vec![0.5; RATE as usize / 2], None));
        drop(g);
        m.stop().unwrap();
        let them = samples(tmp.path().join(format!("meetings/{id}/them.wav")));
        let first = them.iter().position(|v| *v != 0).unwrap() as i64;
        assert!((first - RATE as i64 * 5 / 2).abs() < RATE as i64 / 20, "starts at 2.5 s on the mic's clock, not {first}");
    }

    #[test]
    fn a_call_myna_cant_hear_still_records_the_mic() {
        let tmp = tempfile::tempdir().unwrap();
        let m = meetings_with(tmp.path(), Fake(RATE as usize), Call(vec![(0.0, Event::Apps("Zoom")), (25.0, Event::Audio(0.0, RATE as usize))]));
        m.start(1).unwrap();
        assert!(m.deaf(), "25 s of digital silence with Zoom on the mic");
        m.stop().unwrap();
        let m = meetings_with(tmp.path(), Fake(RATE as usize), Call(vec![(0.0, Event::Failed)]));
        let id = m.start(1).unwrap();
        assert!(m.deaf());
        m.stop().unwrap();
        assert_eq!(samples(tmp.path().join(format!("meetings/{id}/mic.wav"))).len(), RATE as usize);
        struct Refuses;
        impl Them for Refuses {
            fn open(&self, _: Ear) -> Result<Stop, String> {
                Err("no".into())
            }
        }
        let m = meetings_with(tmp.path(), Fake(RATE as usize), Refuses);
        assert!(m.start(1).is_ok() && m.deaf());
    }

    #[test]
    fn a_new_meeting_empties_the_folder_a_deleted_meeting_with_its_id_left() {
        // AC72 (#494): Delete couldn't remove meeting 1's folder, and the id comes back.
        let tmp = tempfile::tempdir().unwrap();
        let m = meetings(tmp.path(), Fake(RATE as usize));
        let folder = tmp.path().join("meetings/1");
        std::fs::create_dir_all(folder.join("old")).unwrap();
        for f in ["stt_pick.json", "endpoint.json", "mic.m4a", "old/x"] {
            std::fs::write(folder.join(f), "old").unwrap();
        }
        assert_eq!(m.start(1_000), Ok(1));
        m.stop().unwrap();
        for f in ["stt_pick.json", "endpoint.json", "mic.m4a", "old"] {
            assert!(!folder.join(f).exists(), "{f}");
        }
        assert!(folder.join("mic.wav").exists());
    }

    #[test]
    fn start_and_stop_write_a_16k_wav_and_one_meeting_row() {
        let tmp = tempfile::tempdir().unwrap();
        let m = meetings(tmp.path(), Fake(RATE as usize * 2 + 5));
        let id = m.start(1_000).unwrap();
        assert_eq!(m.start(2_000), Ok(id), "a second start leaves the recording alone");
        assert_eq!(m.running(), Some((id, 1_000)));
        assert!(m.level() > 0.5, "the fake mic is loud: {}", m.level());
        assert_eq!(m.stop().unwrap(), Some((id, 1_000)));
        assert_eq!(m.level(), 0.0, "the menu bar wave goes flat once it stops");
        assert_eq!((m.running(), m.stop()), (None, Ok(None)));
        let r = hound::WavReader::open(tmp.path().join(format!("meetings/{id}/mic.wav"))).unwrap();
        assert_eq!((r.spec().sample_rate, r.spec().channels, r.spec().bits_per_sample), (16_000, 1, 16));
        assert_eq!(r.len(), RATE * 2 + 5);
        assert_eq!(samples(tmp.path().join(format!("meetings/{id}/them.wav"))), vec![0; RATE as usize * 2 + 5], "no app on the call: silence");
        let db = m.db.lock().unwrap();
        let row: (i64, i64, i64, Option<String>, String, String) = db
            .query_row("SELECT id, started, duration_ms, source_app, title, state FROM meeting", [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?)))
            .unwrap();
        assert_eq!(row, (id, 1_000, 2_000, None, "Untitled meeting".into(), "recorded".into()));
        assert_eq!(db.query_row("SELECT count(*) FROM meeting", [], |r| r.get::<_, i64>(0)).unwrap(), 1);
        let ended: i64 = db.query_row("SELECT ended FROM meeting", [], |r| r.get(0)).unwrap();
        assert!((1_000..1_000 + 5_000).contains(&ended), "when it really stopped, on the clock it started on: {ended}");
    }

    #[test]
    fn a_mic_that_wont_open_leaves_no_meeting_behind() {
        struct Broken;
        impl Mic for Broken {
            fn open(&self, _: Sink) -> Result<Stop, String> {
                Err("No microphone found.".into())
            }
        }
        let tmp = tempfile::tempdir().unwrap();
        let m = meetings(tmp.path(), Broken);
        assert_eq!(m.start(1), Err("No microphone found.".into()));
        assert_eq!(m.db.lock().unwrap().query_row("SELECT count(*) FROM meeting", [], |r| r.get::<_, i64>(0)).unwrap(), 0);
        assert!(!tmp.path().join("meetings/1").exists());
    }

    #[test]
    fn an_unfinished_wav_still_reads_up_to_the_last_flush() {
        let tmp = tempfile::tempdir().unwrap();
        let m = meetings(tmp.path(), Fake(RATE as usize * 3));
        let id = m.start(1).unwrap();
        // The app dies here: no stop, no finalize.
        let r = hound::WavReader::open(tmp.path().join(format!("meetings/{id}/mic.wav"))).unwrap();
        assert!(r.len() >= RATE, "flushed once a second: {}", r.len());
    }

    /// A ±0.5 square wave for `secs` seconds, or silence: every tenth of a second of it carries the same energy.
    fn wave(loud: bool, secs: f64) -> Vec<i16> {
        (0..(secs * RATE as f64) as usize).map(|i| if !loud { 0 } else if (i / 50) % 2 == 0 { 16_000 } else { -16_000 }).collect()
    }

    fn write_track(dir: &std::path::Path, id: i64, name: &str, pieces: &[(bool, f64)]) {
        let folder = dir.join(format!("meetings/{id}"));
        std::fs::create_dir_all(&folder).unwrap();
        let mut w = create(folder.join(name)).unwrap();
        for (loud, secs) in pieces {
            wave(*loud, *secs).into_iter().for_each(|s| w.write_sample(s).unwrap());
        }
        w.finalize().unwrap();
    }

    /// Says "1", "2", ... for each stretch of audio it's given, 0.1 s in, and counts what it was fed.
    #[derive(Default)]
    struct Count(Mutex<Vec<usize>>, Option<usize>);
    impl Stt for Count {
        fn transcribe(&self, audio: &[f32], _: Option<&str>) -> Result<Vec<Segment>, String> {
            let mut calls = self.0.lock().unwrap();
            calls.push(audio.len());
            if self.1 == Some(calls.len()) {
                return Err("The model fell over.".into());
            }
            Ok(vec![Segment { start: 0.1, end: 0.2, text: format!(" {} ", calls.len()) }])
        }
        fn speech(&self, audio: &[f32]) -> Result<Vec<(usize, usize)>, String> {
            Ok(vec![(0, audio.len())])
        }
    }

    /// Tells voices apart by script.
    struct Voiced(Result<Vec<crate::runtime::Turn>, String>);
    impl Voices for Voiced {
        fn diarize(&self, _: &[f32]) -> Result<Vec<crate::runtime::Turn>, String> {
            self.0.clone()
        }
    }

    /// Hands out one script of segments per call: Me's chunk first, then Them's.
    struct Script(Mutex<Vec<Vec<Segment>>>);
    impl Stt for Script {
        fn transcribe(&self, _: &[f32], _: Option<&str>) -> Result<Vec<Segment>, String> {
            Ok(self.0.lock().unwrap().remove(0))
        }
        fn speech(&self, audio: &[f32]) -> Result<Vec<(usize, usize)>, String> {
            Ok(vec![(0, audio.len())])
        }
    }

    fn seg(start: f32, end: f32, text: &str) -> Segment {
        Segment { start, end, text: text.into() }
    }

    fn turn(start: f32, end: f32, speaker: usize) -> crate::runtime::Turn {
        crate::runtime::Turn { start, end, speaker }
    }

    fn lines_of(m: &Meetings, id: i64) -> Vec<String> {
        m.db.lock().unwrap().prepare("SELECT COALESCE(label, speaker) FROM segment WHERE meeting = ?1 ORDER BY start_ms, id").unwrap().query_map([id], |r| r.get(0)).unwrap().map(Result::unwrap).collect()
    }

    fn note(m: &Meetings, id: i64) -> Option<String> {
        m.db.lock().unwrap().query_row("SELECT note FROM meeting WHERE id = ?1", [id], |r| r.get(0)).unwrap()
    }

    /// Ten seconds of both tracks: Me says one thing, Them two; voice 2 talks 2.5 to 5.5 s and voice 9 after.
    fn call(tmp: &std::path::Path) -> (Meetings, i64, Script, Voiced) {
        let m = meetings(tmp, Fake(0));
        let id = m.db.lock().unwrap().query_row("INSERT INTO meeting(started, state) VALUES (1, 'recorded') RETURNING id", [], |r| r.get(0)).unwrap();
        write_track(tmp, id, "mic.wav", &[(true, 10.0)]);
        write_track(tmp, id, "them.wav", &[(true, 10.0)]);
        let said = Script(Mutex::new(vec![vec![seg(0.0, 2.0, "hi")], vec![seg(3.0, 5.0, "a"), seg(6.0, 8.0, "b")]]));
        (m, id, said, Voiced(Ok(vec![turn(2.5, 5.5, 2), turn(5.5, 10.0, 9)])))
    }

    fn caption_at(m: &Meetings, id: i64, name: &str, at: &[i64]) {
        for at in at {
            m.db.lock().unwrap().execute("INSERT INTO caption_event(meeting, at_ms, name) VALUES (?1, ?2, ?3)", (id, at, name)).unwrap();
        }
    }

    /// A minute on speakers: the mic hears every call line 120 ms later, and the user says one thing in a pause.
    fn on_speakers(tmp: &std::path::Path) -> (Meetings, i64, Script) {
        use crate::echo::tests::{bursts, mic, pcm, turns};
        let mut m = meetings(tmp, Fake(0));
        m.chunk = 60 * RATE as usize;
        let id = m.db.lock().unwrap().query_row("INSERT INTO meeting(started, state) VALUES (1, 'recorded') RETURNING id", [], |r| r.get(0)).unwrap();
        let at = turns(60);
        let mine = (at[4].0 + at[4].1 + 0.1, 0.8);
        let call = bursts(60, &at, 0.3, 1);
        let folder = tmp.join(format!("meetings/{id}"));
        std::fs::create_dir_all(&folder).unwrap();
        for (name, track) in [("mic.wav", mic(&call, |_| RATE as usize * 120 / 1000, 0.5, &bursts(60, &[mine], 0.4, 7))), ("them.wav", pcm(&call))] {
            let mut w = create(folder.join(name)).unwrap();
            track.into_iter().for_each(|s| w.write_sample(s).unwrap());
            w.finalize().unwrap();
        }
        let line = |a: (f32, f32), shift: f32, text: String| seg(a.0 + shift, a.0 + a.1 + shift, &text);
        let mut me: Vec<Segment> = at.iter().enumerate().map(|(i, &a)| line(a, 0.12, format!("point number {i} on the plan"))).collect();
        me.push(line(mine, 0.0, "hold on".into()));
        me.sort_by(|a, b| a.start.total_cmp(&b.start));
        let them = at.iter().enumerate().map(|(i, &a)| line(a, 0.0, format!("point number {i} on the plan"))).collect();
        (m, id, Script(Mutex::new(vec![me, them])))
    }

    #[test]
    fn a_meeting_on_speakers_leaves_the_echo_out_and_include_brings_it_back() {
        let tmp = tempfile::tempdir().unwrap();
        let (m, id, stt) = on_speakers(tmp.path());
        m.transcribe(id, &stt, &Voiced(Ok(vec![])), &Transcriber::Local(None), false, &mut |_| {}).unwrap();
        let db = m.db.lock().unwrap();
        let all = lines(&db, id).unwrap();
        let me: Vec<&Line> = all.iter().filter(|l| l.speaker == "Me").collect();
        let echoed = me.iter().filter(|l| l.echo).count();
        assert_eq!(echoed, me.len() - 1, "every Me line but the user's own is echo");
        assert!(me.iter().all(|l| l.hidden == l.echo && (l.text.is_empty() == l.echo)), "echo is left out, its words never leave the backend");
        assert!(all.iter().filter(|l| l.speaker != "Me").all(|l| !l.echo && !l.hidden));
        let copy = outgoing(&db, id, false).unwrap();
        assert_eq!(copy.matches("Me ").count(), 1, "Copy and the AI get the user's line only: {copy}");
        assert!(copy.contains("hold on"));
        let n = echoed;
        let note: String = db.query_row("SELECT note FROM meeting WHERE id = ?1", [id], |r| r.get(0)).unwrap();
        assert_eq!(note, format!("Your speakers played the call into the mic: {n} lines that repeated it are left out."));
        let checked: echo::Summary = serde_json::from_str(&db.query_row::<String, _, _>("SELECT echo FROM meeting WHERE id = ?1", [id], |r| r.get(0)).unwrap()).unwrap();
        assert_eq!((checked.version, checked.lines, checked.headphones), (echo::VERSION, n, false));
        include(&db, &[me[0].id]).unwrap();
        let back = lines(&db, id).unwrap().into_iter().find(|l| l.id == me[0].id).unwrap();
        assert!(back.echo && !back.hidden && back.text == "point number 0 on the plan");
    }

    #[test]
    fn a_meeting_written_up_before_echo_is_checked_once_from_its_stored_lines() {
        let tmp = tempfile::tempdir().unwrap();
        let (m, id, stt) = on_speakers(tmp.path());
        m.transcribe(id, &stt, &Voiced(Ok(vec![])), &Transcriber::Local(None), false, &mut |_| {}).unwrap();
        let count = |m: &Meetings| m.db.lock().unwrap().query_row("SELECT SUM(echo) FROM segment WHERE meeting = ?1", [id], |r| r.get::<_, i64>(0)).unwrap();
        let n = count(&m);
        // As an older build left it: no echo marks, never checked.
        m.db.lock().unwrap().execute_batch("UPDATE segment SET echo = 0; UPDATE meeting SET echo = NULL, note = NULL;").unwrap();
        let gone = m.db.lock().unwrap().query_row("INSERT INTO meeting(started, state) VALUES (0, 'done') RETURNING id", [], |r| r.get::<_, i64>(0)).unwrap();
        m.db.lock().unwrap().execute("INSERT INTO meeting(started, state) VALUES (2, 'transcribing')", []).unwrap();
        assert_eq!(m.unchecked(), [id, gone], "finished meetings only, newest first");
        assert_eq!(m.check_echo(id), Ok(true));
        assert_eq!(count(&m), n, "the same lines as a fresh write-up");
        assert!(note(&m, id).unwrap().ends_with(&format!("{n} lines that repeated it are left out.")));
        assert_eq!(m.check_echo(gone), Ok(false));
        let skipped: String = m.db.lock().unwrap().query_row("SELECT echo FROM meeting WHERE id = ?1", [gone], |r| r.get(0)).unwrap();
        assert_eq!(serde_json::from_str::<echo::Summary>(&skipped).unwrap().skipped.as_deref(), Some("no audio"));
        assert_eq!(m.unchecked(), Vec::<i64>::new(), "a checked meeting isn't checked again");
        assert_eq!(m.check_echo(id), Ok(false), "checking again changes nothing");
        assert_eq!(note(&m, id).unwrap().matches("Your speakers").count(), 1);
        m.db.lock().unwrap().execute("UPDATE meeting SET echo = '{\"version\": 0}' WHERE id = ?1", [id]).unwrap();
        assert_eq!(m.unchecked(), [id], "an older detector's verdict is checked again");
    }

    #[test]
    fn the_echo_note_follows_a_voices_note() {
        let s = |lines| echo::Summary { lines, ..Default::default() };
        assert_eq!(echo_note(None, &s(0)), None);
        assert_eq!(echo_note(Some("Teams captions weren't available, so voices are numbered.".into()), &s(1)).unwrap(),
            "Teams captions weren't available, so voices are numbered. · Your speakers played the call into the mic: 1 line that repeated it is left out.");
        let old = Some("Voices. · Your speakers played the call into the mic: 9 lines that repeated it are left out.".to_string());
        assert_eq!(echo_note(old.clone(), &s(0)).unwrap(), "Voices.", "a re-check replaces the old count");
        assert!(echo_note(old, &s(2)).unwrap().ends_with(": 2 lines that repeated it are left out."));
    }

    #[test]
    fn them_is_split_into_voices_and_named_from_the_captions() {
        let tmp = tempfile::tempdir().unwrap();
        let (m, id, stt, who) = call(tmp.path());
        caption_at(&m, id, "Ana", &[4000, 4300, 4600]);
        caption_at(&m, id, "Bo", &[8000, 8300, 8600]);
        m.transcribe(id, &stt, &who, &Transcriber::Local(None), false, &mut |_| {}).unwrap();
        assert_eq!(lines_of(&m, id), ["Me", "Ana", "Bo"]);
        assert_eq!(said(&m, id).iter().map(|s| s.1.as_str()).collect::<Vec<_>>(), ["Me", "Them", "Them"], "an older build still reads Me and Them");
        assert_eq!(note(&m, id), None);
    }

    #[test]
    fn without_captions_voices_are_numbered_and_unavailable_captions_say_so() {
        let tmp = tempfile::tempdir().unwrap();
        let (m, id, stt, who) = call(tmp.path());
        m.transcribe(id, &stt, &who, &Transcriber::Local(None), false, &mut |_| {}).unwrap();
        assert_eq!((lines_of(&m, id), note(&m, id)), (["Me", "Speaker 2", "Speaker 3"].map(String::from).to_vec(), None));
        let (m, id, stt, who) = call(tmp.path());
        m.db.lock().unwrap().execute("UPDATE meeting SET captions = 'unavailable'", []).unwrap();
        m.transcribe(id, &stt, &who, &Transcriber::Local(None), false, &mut |_| {}).unwrap();
        assert_eq!(note(&m, id).unwrap(), "Teams captions weren't available, so voices are numbered.");
    }

    #[test]
    fn a_diarizer_that_fails_keeps_the_me_them_transcript_and_says_why() {
        let tmp = tempfile::tempdir().unwrap();
        let (m, id, stt, _) = call(tmp.path());
        m.transcribe(id, &stt, &Voiced(Err("Download Sortformer in Settings › Meeting notes".into())), &Transcriber::Local(None), false, &mut |_| {}).unwrap();
        assert_eq!(lines_of(&m, id), ["Me", "Them", "Them"]);
        assert_eq!(state(&m, id), ("done".into(), None));
        assert_eq!(note(&m, id).unwrap(), "Couldn't tell voices apart: Download Sortformer in Settings › Meeting notes");
        let shown = page(&m.db.lock().unwrap(), id).unwrap().meeting.note;
        assert_eq!(shown, note(&m, id));
    }

    #[test]
    fn captions_are_kept_only_while_recording_trimmed_clamped_and_capped() {
        let tmp = tempfile::tempdir().unwrap();
        let m = meetings(tmp.path(), Fake(RATE as usize));
        m.caption("Early", 1500, None, 2000);
        let id = m.start(1000).unwrap();
        m.caption("  Ana  ", 1500, Some("  hello  "), 2000);
        m.caption("Bo", 9_000_000, Some("   "), 3000);
        m.caption("   ", 1500, None, 2000);
        m.caption(&"x".repeat(200), 1500, Some(&"y".repeat(500)), 2000);
        let rows: Vec<(i64, String, Option<String>)> = m.db.lock().unwrap().prepare("SELECT at_ms, name, text FROM caption_event ORDER BY id").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).unwrap().map(Result::unwrap).collect();
        assert_eq!(rows.len(), 3, "not before the meeting, not blank");
        assert_eq!(rows[0], (500, "Ana".into(), Some("hello".into())));
        assert_eq!(rows[1], (2000, "Bo".into(), None), "a clock from the future is held to now");
        assert_eq!((rows[2].1.len(), rows[2].2.as_ref().unwrap().len()), (80, 300));
        m.db.lock().unwrap().execute(&format!("INSERT INTO caption_event(meeting, at_ms, name) WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < {}) SELECT {id}, 0, 'x' FROM n", MAX_CAPTIONS - 3), []).unwrap();
        m.caption("Late", 1500, None, 2000);
        let n: i64 = m.db.lock().unwrap().query_row("SELECT COUNT(*) FROM caption_event", [], |r| r.get(0)).unwrap();
        assert_eq!(n, MAX_CAPTIONS);
    }

    #[test]
    fn a_labelled_line_shows_and_copies_by_its_name() {
        let tmp = tempfile::tempdir().unwrap();
        let m = meetings(tmp.path(), Fake(0));
        let db = m.db.lock().unwrap();
        db.execute("INSERT INTO meeting(started, state) VALUES (1, 'done')", []).unwrap();
        db.execute("INSERT INTO segment(meeting, start_ms, end_ms, speaker, text, label) VALUES (1, 3000, 0, 'Them', 'right', 'Ana'), (1, 4000, 0, 'Them', 'old row', NULL)", []).unwrap();
        assert_eq!(outgoing(&db, 1, false).unwrap(), "Ana 00:03\nright\n\nThem 00:04\nold row");
    }

    #[test]
    fn a_speaker_renamed_once_is_renamed_on_every_line_of_that_meeting_only() {
        let tmp = tempfile::tempdir().unwrap();
        let m = meetings(tmp.path(), Fake(0));
        let db = m.db.lock().unwrap();
        db.execute_batch("INSERT INTO meeting(started, state) VALUES (1, 'done'), (2, 'done');
            INSERT INTO segment(meeting, start_ms, end_ms, speaker, text, label) VALUES
              (1, 1000, 0, 'Them', 'a', 'Speaker 2'), (1, 2000, 0, 'Me', 'b', NULL), (1, 3000, 0, 'Them', 'c', 'Speaker 3'),
              (1, 4000, 0, 'Them', 'd', 'Speaker 2'), (2, 1000, 0, 'Them', 'e', 'Speaker 2'), (1, 5000, 0, 'Them', 'f', NULL);").unwrap();
        let who = |id| lines(&db, id).unwrap().into_iter().map(|l| l.speaker).collect::<Vec<_>>();
        rename_speaker(&db, 1, "Speaker 2", "  Ana ").unwrap();
        assert_eq!(who(1), ["Ana", "Me", "Speaker 3", "Ana", "Them"]);
        assert_eq!(who(2), ["Speaker 2"], "another meeting's Speaker 2 is someone else");
        assert!(outgoing(&db, 1, false).unwrap().starts_with("Ana 00:01\na"), "Copy and the AI read the new name");
        rename_speaker(&db, 1, "Them", "Bo").unwrap();
        assert_eq!(who(1)[4], "Bo", "a line no voice was told for can be named too");
        for (from, to) in [("Ana", " "), ("Ana", "me"), ("Me", "Dhruv")] {
            assert!(rename_speaker(&db, 1, from, to).is_err(), "{from} → {to:?} is refused");
        }
        assert_eq!(who(1), ["Ana", "Me", "Speaker 3", "Ana", "Bo"], "a refused rename writes nothing");
    }

    #[test]
    fn search_finds_meetings_by_title_app_what_was_said_speaker_and_summary() {
        let tmp = tempfile::tempdir().unwrap();
        let m = meetings(tmp.path(), Fake(0));
        let db = m.db.lock().unwrap();
        db.execute_batch("INSERT INTO meeting(started, state, title, source_app) VALUES (1, 'done', 'Launch sync', 'Zoom'), (2, 'done', 'Untitled meeting', NULL),
              (3, 'done', 'Untitled meeting', NULL), (4, 'recording', 'Untitled meeting', NULL), (5, 'done', 'Untitled meeting', NULL);
            INSERT INTO segment(meeting, start_ms, end_ms, speaker, text, label, clean) VALUES (2, 0, 0, 'Them', 'the budget is 50% over', 'Priya', NULL),
              (3, 0, 0, 'Me', 'um the roadmap', NULL, 'The roadmap.'), (4, 0, 0, 'Me', 'budget', NULL, NULL);
            INSERT INTO summary(meeting, template, prompt, provider, model, created, parts, cost, text) VALUES (5, 'Recap', 'p', 'x', 'm', 0, 1, '{}', 'Hiring plan');").unwrap();
        let find = |q| { let mut ids = search(&db, q).unwrap(); ids.sort(); ids };
        assert_eq!(find("launch"), [1], "title, any case");
        assert_eq!(find("zoom"), [1], "the app on the call");
        assert_eq!(find("BUDGET"), [2], "what was said; a meeting still recording isn't listed");
        assert_eq!(find("priya"), [2], "a speaker's name");
        assert_eq!(find("roadmap."), [3], "the cleaned-up line");
        assert_eq!(find("hiring"), [5], "a summary");
        assert_eq!(find("50%"), [2]);
        assert_eq!(find("5_%"), Vec::<i64>::new(), "% and _ are literal");
        assert_eq!(find("  launch "), [1], "spaces around it are ignored");
    }

    #[test]
    fn a_rename_reaches_the_summary_by_whole_name_only() {
        let tmp = tempfile::tempdir().unwrap();
        let m = meetings(tmp.path(), Fake(0));
        let db = m.db.lock().unwrap();
        db.execute_batch("INSERT INTO meeting(started, state) VALUES (1, 'done'), (2, 'done');
            INSERT INTO segment(meeting, start_ms, end_ms, speaker, text, label) VALUES (1, 0, 0, 'Them', 'a', 'Speaker 2'), (1, 0, 0, 'Them', 'b', NULL);
            INSERT INTO summary(meeting, template, prompt, provider, model, created, parts, cost, text) VALUES
              (1, 'Recap', 'p', 'x', 'm', 0, 1, '{}', '| Speaker 2 | Speaker 20 | (Speaker 2) | Speaker 2s | tell them |'),
              (2, 'Recap', 'p', 'x', 'm', 0, 1, '{}', 'Speaker 2');").unwrap();
        let text = |m: i64| db.query_row("SELECT text FROM summary WHERE meeting = ?1", [m], |r| r.get::<_, String>(0)).unwrap();
        rename_speaker(&db, 1, "Speaker 2", "Ana").unwrap();
        assert_eq!(text(1), "| Ana | Speaker 20 | (Ana) | Speaker 2s | tell them |");
        assert_eq!(text(2), "Speaker 2", "another meeting's summary is left alone");
        rename_speaker(&db, 1, "Them", "Bo").unwrap();
        assert!(text(1).ends_with("tell them |"), "Them is a word too, so summaries keep it");
    }

    #[test]
    fn renaming_onto_another_speakers_name_merges_them() {
        let tmp = tempfile::tempdir().unwrap();
        let m = meetings(tmp.path(), Fake(0));
        let db = m.db.lock().unwrap();
        db.execute_batch("INSERT INTO meeting(started, state) VALUES (1, 'done');
            INSERT INTO segment(meeting, start_ms, end_ms, speaker, text, label) VALUES (1, 1000, 0, 'Them', 'a', 'Ana'), (1, 2000, 0, 'Them', 'b', 'Speaker 3');").unwrap();
        rename_speaker(&db, 1, "Speaker 3", "Ana").unwrap();
        let n: i64 = db.query_row("SELECT COUNT(DISTINCT label) FROM segment WHERE meeting = 1", [], |r| r.get(0)).unwrap();
        assert_eq!(n, 1);
    }

    fn said(m: &Meetings, id: i64) -> Vec<(i64, String, String)> {
        let db = m.db.lock().unwrap();
        let mut q = db.prepare("SELECT start_ms, speaker, text FROM segment WHERE meeting = ?1 ORDER BY id").unwrap();
        q.query_map([id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).unwrap().map(Result::unwrap).collect()
    }

    fn state(m: &Meetings, id: i64) -> (String, Option<String>) {
        m.db.lock().unwrap().query_row("SELECT state, failure FROM meeting WHERE id = ?1", [id], |r| Ok((r.get(0)?, r.get(1)?))).unwrap()
    }

    /// Chunks of 2 s. The mic cuts in its quiet gap at 1.85 s, then where a window first ties (3.4 s, 4.95 s);
    /// the call is silent until 3 s, so its first chunk and its last are skipped.
    fn two_tracks(tmp: &std::path::Path) -> (Meetings, i64) {
        let mut m = meetings(tmp, Fake(0));
        m.chunk = 2 * RATE as usize;
        let id = m.db.lock().unwrap().query_row("INSERT INTO meeting(started, state) VALUES (1, 'recorded') RETURNING id", [], |r| r.get(0)).unwrap();
        write_track(tmp, id, "mic.wav", &[(true, 1.8), (false, 0.4), (true, 3.8)]);
        write_track(tmp, id, "them.wav", &[(false, 3.0), (true, 1.0), (false, 2.0)]);
        (m, id)
    }

    #[test]
    fn me_and_them_are_merged_by_time_across_chunks_and_silence_is_skipped() {
        let tmp = tempfile::tempdir().unwrap();
        let (m, id) = two_tracks(tmp.path());
        let stt = Count::default();
        let mut seen = vec![];
        m.transcribe(id, &stt, &Voiced(Err("x".into())), &Transcriber::Local(None), false, &mut |p| seen.push(p)).unwrap();
        assert_eq!(stt.0.lock().unwrap().len(), 6, "four chunks of Me and two of Them; two silent ones never reached the model");
        let line = |ms: i64, who: &str, n: &str| (ms, who.to_string(), n.to_string());
        assert_eq!(said(&m, id), [line(100, "Me", "1"), line(1650, "Them", "5"), line(1950, "Me", "2"), line(3200, "Them", "6"), line(3500, "Me", "3"), line(5050, "Me", "4")]);
        assert_eq!(state(&m, id), ("done".into(), None));
        assert!(seen.windows(2).all(|w| w[0] <= w[1]) && seen[0] == 0.0 && *seen.last().unwrap() < 1.0, "{seen:?}");
        let ms: i64 = m.db.lock().unwrap().query_row("SELECT duration_ms FROM meeting", [], |r| r.get(0)).unwrap();
        assert_eq!(ms, 6_000, "a meeting without a length gets the mic's");
    }

    #[test]
    fn me_lines_get_their_mute_state_from_the_timeline_and_them_never_do() {
        let tmp = tempfile::tempdir().unwrap();
        let (m, id) = two_tracks(tmp.path());
        let marks = |m: &Meetings| -> Vec<(String, Option<String>)> {
            let db = m.db.lock().unwrap();
            let mut q = db.prepare("SELECT speaker, mute FROM segment WHERE meeting = ?1 ORDER BY start_ms").unwrap();
            q.query_map([id], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect()
        };
        m.transcribe(id, &Count::default(), &Voiced(Err("x".into())), &Transcriber::Local(None), false, &mut |_| {}).unwrap();
        assert!(marks(&m).iter().all(|(_, s)| s.is_none()), "no add-on, no marks");
        for (at, s) in [(0, "unmuted"), (1900, "muted"), (3000, "unmuted"), (5000, "unknown")] {
            m.db.lock().unwrap().execute("INSERT INTO mute_event(meeting, at_ms, state, source) VALUES (?1, ?2, ?3, 'teams')", (id, at, s)).unwrap();
        }
        m.transcribe(id, &Count::default(), &Voiced(Err("x".into())), &Transcriber::Local(None), false, &mut |_| {}).unwrap(); // Me lines at 100, 1950, 3500 and 5050 ms
        let me: Vec<_> = marks(&m).into_iter().map(|(who, s)| (who, s.unwrap_or_default())).collect();
        let want = |who: &str, s: &str| (who.to_string(), s.to_string());
        assert_eq!(me, [want("Me", "unmuted"), want("Them", ""), want("Me", "muted"), want("Them", ""), want("Me", "unmuted"), want("Me", "unknown")]);
    }

    #[test]
    fn a_line_is_muted_when_more_than_half_of_it_is_and_the_edges_fall_as_documented() {
        use MuteState::*;
        let tl = [(0, Unmuted), (1000, Muted), (2000, Unmuted)];
        assert_eq!(mute_of(&[], 0, 100), None);
        assert_eq!(mute_of(&tl, 1100, 1900), Some(Muted));
        assert_eq!(mute_of(&tl, 900, 1100), Some(Unknown), "half and half is shown");
        assert_eq!(mute_of(&tl, 600, 1300), Some(Unmuted), "300 of 700 muted");
        assert_eq!(mute_of(&tl, 500, 1100), Some(Unmuted), "100 of 600 muted");
        assert_eq!(mute_of(&tl, 1000, 1999), Some(Muted), "starts on the change");
        assert_eq!(mute_of(&tl, 0, 1000), Some(Unmuted), "ends on the change");
        assert_eq!(mute_of(&tl, 1500, 1500), Some(Muted), "a zero-length line sits in the state it starts in");
        assert_eq!(mute_of(&tl, 1950, 2050), Some(Unknown), "50 muted, 50 unmuted");
        assert_eq!(mute_of(&[(500, Muted)], 0, 400), Some(Unknown), "before the first report nothing is known");
    }

    #[test]
    fn the_mirrored_state_is_timelined_only_while_recording_and_a_drop_is_unknown() {
        let tmp = tempfile::tempdir().unwrap();
        let m = meetings(tmp.path(), Fake(0));
        assert_eq!(m.site(), Site::Teams, "before any report");
        m.mute(MuteState::Muted, Site::Meet, 500, 500); // not recording: remembered, not kept
        assert_eq!(m.muted(), Some(true));
        let id = m.start(1000).unwrap(); // starts knowing what the button said
        m.mute(MuteState::Unmuted, Site::Meet, 3000, 3100);
        m.mute(MuteState::Muted, Site::Meet, 1_000_000, 4000); // a clock from the future is held to now
        m.mute(MuteState::Unknown, Site::Meet, 5000, 5000); // the add-on dropped
        assert_eq!((m.muted(), m.site()), (None, Site::Meet));
        let db = m.db.lock().unwrap();
        assert_eq!(mirrored_from(&db, id), Site::Meet, "each mark says whose page");
        drop(db);
        let rows: Vec<(i64, String)> = {
            let db = m.db.lock().unwrap();
            let mut q = db.prepare("SELECT at_ms, state FROM mute_event WHERE meeting = ?1 ORDER BY id").unwrap();
            q.query_map([id], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect()
        };
        assert_eq!(rows, [(0, "muted".into()), (2000, "unmuted".into()), (3000, "muted".into()), (4000, "unknown".into())]);
    }

    #[test]
    fn muted_lines_stay_out_of_what_leaves_the_meeting_until_included_or_kept() {
        let tmp = tempfile::tempdir().unwrap();
        let m = meetings(tmp.path(), Fake(0));
        let db = m.db.lock().unwrap();
        db.execute("INSERT INTO meeting(started, state) VALUES (1, 'done')", []).unwrap();
        for (start, who, text, mute) in [(1000, "Me", "hello", None), (2000, "Me", "secret", Some("muted")), (3000, "Them", "right", None), (4000, "Me", "maybe", Some("unknown"))] {
            db.execute("INSERT INTO segment(meeting, start_ms, end_ms, speaker, text, mute) VALUES (1, ?1, 0, ?2, ?3, ?4)", (start, who, text, mute)).unwrap();
        }
        let out = |db: &Connection| outgoing(db, 1, false).unwrap();
        assert_eq!(out(&db), "Me 00:01\nhello\n\nThem 00:03\nright\n\nMe 00:04\nmaybe");
        let p = page(&db, 1).unwrap();
        assert!(p.segments[1].hidden && p.segments[1].text.is_empty(), "the words don't even reach the page");
        include(&db, &[p.segments[1].id]).unwrap(); // survives a reopen: it's in the file
        assert!(out(&db).contains("secret") && page(&db, 1).unwrap().segments[1].included);
        db.execute("UPDATE segment SET included = 0", []).unwrap();
        assert!(!out(&db).contains("secret"));
        set(&db, &Notes { on: true, key: KEY.into(), keep_teams: true, keep_meet: false, offer_calls: true, stop_on_end: true, show_pill: true, ask_write_up: false, video: false }).unwrap();
        assert!(out(&db).contains("secret"), "the setting keeps muted lines, old meetings too");
        db.execute("INSERT INTO mute_event(meeting, at_ms, state, source) VALUES (1, 0, 'muted', 'meet')", []).unwrap();
        assert!(!out(&db).contains("secret"), "a Meet meeting goes by the Meet switch");
        set(&db, &Notes { on: true, key: KEY.into(), keep_teams: false, keep_meet: true, offer_calls: true, stop_on_end: true, show_pill: true, ask_write_up: false, video: false }).unwrap();
        assert!(out(&db).contains("secret"));
        set(&db, &Notes { on: true, key: KEY.into(), keep_teams: true, keep_meet: true, offer_calls: true, stop_on_end: true, show_pill: true, ask_write_up: false, video: false }).unwrap();
        db.execute("INSERT INTO mute_event(meeting, at_ms, state, source) VALUES (1, 1, 'muted', 'other')", []).unwrap();
        assert!(!out(&db).contains("secret"), "no switch keeps a page this build doesn't know");
    }

    #[test]
    fn a_failure_keeps_the_audio_and_the_reason_and_try_again_finishes() {
        let tmp = tempfile::tempdir().unwrap();
        let (m, id) = two_tracks(tmp.path());
        assert_eq!(m.transcribe(id, &Count(Default::default(), Some(2)), &Voiced(Err("x".into())), &Transcriber::Local(None), false, &mut |_| {}), Err("The model fell over.".into()));
        assert_eq!(state(&m, id), ("failed".into(), Some("The model fell over.".into())));
        assert!(said(&m, id).is_empty() && m.failed(id));
        assert!(tmp.path().join(format!("meetings/{id}/mic.wav")).exists() && tmp.path().join(format!("meetings/{id}/them.wav")).exists());
        assert!(m.unfinished().is_empty(), "a failed one waits for Try again, not for the next launch");
        m.transcribe(id, &Count::default(), &Voiced(Err("x".into())), &Transcriber::Local(None), false, &mut |_| {}).unwrap();
        assert_eq!((state(&m, id), said(&m, id).len(), m.failed(id)), (("done".into(), None), 6, false));
        m.transcribe(id, &Count::default(), &Voiced(Err("x".into())), &Transcriber::Local(None), false, &mut |_| {}).unwrap();
        assert_eq!(said(&m, id).len(), 6, "writing up again replaces the notes");
    }

    #[test]
    fn a_meeting_cut_off_mid_recording_is_found_and_written_up_on_the_next_launch() {
        let tmp = tempfile::tempdir().unwrap();
        let m = meetings(tmp.path(), Fake(RATE as usize * 3));
        let id = m.start(1).unwrap();
        // The app dies here: no stop, no finalize. The next launch opens the same folder.
        let next = meetings(tmp.path(), Fake(0));
        assert_eq!(next.unfinished(), [id]);
        let stt = Count::default();
        next.transcribe(id, &stt, &Voiced(Err("x".into())), &Transcriber::Local(None), false, &mut |_| {}).unwrap();
        assert_eq!(*stt.0.lock().unwrap(), [RATE as usize * 3], "the flushed mic audio; the call was silent");
        assert_eq!((said(&next, id).len(), state(&next, id)), (1, ("done".into(), None)));
        assert!(next.unfinished().is_empty());
    }

    #[test]
    fn cuts_land_in_the_quiet_and_never_exceed_the_limit() {
        let tone: Vec<i16> = [wave(true, 1.0), wave(false, 0.4), wave(true, 1.0)].concat();
        let max = 1.5 * RATE as f64;
        let c = cuts(&tone, max as usize);
        assert_eq!(c.len(), 2);
        assert!(c[0].1 > (1.0 * RATE as f64) as usize && c[0].1 < (1.4 * RATE as f64) as usize, "{c:?}");
        assert_eq!(cuts(&tone, 10 * RATE as usize), [(0, tone.len())]);
    }

    #[test]
    fn settings_default_off_and_save_only_real_shortcuts() {
        let tmp = tempfile::tempdir().unwrap();
        let conn = crate::storage::open(tmp.path()).unwrap();
        let n = |on, key: &str| Notes { on, key: key.into(), keep_teams: false, keep_meet: false, offer_calls: true, stop_on_end: true, show_pill: true, ask_write_up: false, video: false };
        assert_eq!(get(&conn), Ok(n(false, "Ctrl+Alt+KeyM")));
        set(&conn, &n(true, "")).unwrap();
        assert_eq!(get(&conn), Ok(n(true, "")));
        assert!(set(&conn, &n(true, "Fn")).is_err() && set(&conn, &n(true, "Nope")).is_err());
        assert_eq!(get(&conn), Ok(n(true, "")));
        set(&conn, &n(true, "Alt+Space")).unwrap();
        assert_eq!(get(&conn), Ok(n(true, "Alt+Space")));
        // AC49: modifiers alone and fn are voice typing's only, and every key taken is one an older build reads.
        for k in ["Ctrl+Alt", "Alt", "LAlt", "Fn", "Fn+KeyM", "Fn+Alt+KeyM"] {
            assert_eq!(set(&conn, &n(false, k)), Err(format!("{k} can't be a shortcut.")));
            assert_eq!(get(&conn), Ok(n(true, "Alt+Space")));
        }
        for k in ["Ctrl+Alt+KeyM", "Alt+Space", "F5", "Cmd+Shift+D"] {
            set(&conn, &n(true, k)).unwrap();
            assert!(k.parse::<tauri_plugin_global_shortcut::Shortcut>().is_ok(), "{k}");
        }
        set(&conn, &n(true, "Alt+Space")).unwrap();
        set(&conn, &Notes { keep_teams: true, ..n(true, "") }).unwrap();
        assert!(get(&conn).unwrap().keep_teams);
        set(&conn, &Notes { keep_meet: true, ..n(true, "") }).unwrap();
        assert!(get(&conn).is_ok_and(|n| n.keep_meet && !n.keep_teams));
        set(&conn, &Notes { offer_calls: false, stop_on_end: false, ..n(true, "") }).unwrap();
        assert!(get(&conn).is_ok_and(|n| !n.offer_calls && !n.stop_on_end));
        // Settings sent by a build from before the call switches: both on.
        let old: Notes = serde_json::from_str(r#"{"on":true,"key":"","keep_teams":false}"#).unwrap();
        assert!(old.offer_calls && old.stop_on_end);
    }

    #[test]
    fn saved_meeting_settings_read_as_saved_or_fall_back() {
        let tmp = tempfile::tempdir().unwrap();
        let conn = crate::storage::open(tmp.path()).unwrap();
        for (k, v) in [("meeting_on", "yes"), ("meeting_keep_teams", "true"), ("meeting_key", "")] {
            conn.execute("INSERT INTO setting(key, value) VALUES (?1, ?2)", [k, v]).unwrap();
        }
        assert_eq!(get(&conn), Ok(Notes { on: false, key: "".into(), keep_teams: false, keep_meet: false, offer_calls: true, stop_on_end: true, show_pill: true, ask_write_up: false, video: false }), "unknown switches are off; \"\" stays no shortcut");
        // Today a stored shortcut is returned as saved, even one this build can't parse.
        conn.execute("UPDATE setting SET value = 'Alt+Nope' WHERE key = 'meeting_key'", []).unwrap();
        assert_eq!(get(&conn).unwrap().key, "Alt+Nope");
    }

    #[test]
    fn the_clock_reads_like_the_design() {
        assert_eq!((clock(0), clock(61_999), clock(3_725_000)), ("00:00".into(), "01:01".into(), "62:05".into()));
    }

    #[test]
    fn list_is_newest_first_without_the_recording_and_page_has_the_lines_in_order() {
        let tmp = tempfile::tempdir().unwrap();
        let m = meetings(tmp.path(), Fake(0));
        let db = m.db.lock().unwrap();
        for (started, state) in [(10, "done"), (30, "recording"), (20, "failed")] {
            db.execute("INSERT INTO meeting(started, state, failure) VALUES (?1, ?2, ?3)", (started, state, (state == "failed").then_some("No model."))).unwrap();
        }
        for (start, who, text) in [(900, "Them", "b"), (100, "Me", "a")] {
            db.execute("INSERT INTO segment(meeting, start_ms, end_ms, speaker, text) VALUES (1, ?1, 0, ?2, ?3)", (start, who, text)).unwrap();
        }
        let rows = list(&db).unwrap();
        assert_eq!(rows.iter().map(|r| (r.id, r.state.as_str())).collect::<Vec<_>>(), [(3, "failed"), (1, "done")]);
        assert_eq!(rows[0].failure.as_deref(), Some("No model."));
        let p = page(&db, 1).unwrap();
        assert_eq!(p.segments.iter().map(|l| (l.speaker.as_str(), l.start_ms, l.text.as_str())).collect::<Vec<_>>(), [("Me", 100, "a"), ("Them", 900, "b")]);
        assert_eq!(p.meeting.title, "Untitled meeting");
        assert!(page(&db, 2).is_err(), "still recording: no page");
        assert!(page(&db, 99).is_err());
    }

    /// A mic the test speaks into after it opens.
    #[derive(Clone, Default)]
    struct Held(Arc<Mutex<Option<Sink>>>);
    impl Mic for Held {
        fn open(&self, on: Sink) -> Result<Stop, String> {
            *self.0.lock().unwrap() = Some(on);
            Ok(Box::new(|| {}))
        }
    }

    #[test]
    fn a_recording_keeps_a_48k_listening_copy_of_each_track_on_the_same_clock() {
        let tmp = tempfile::tempdir().unwrap();
        let mic = Held::default();
        let m = meetings(tmp.path(), mic.clone());
        let id = m.start(1_000).unwrap();
        let say = |lo: &[f32], hi: &[f32]| (mic.0.lock().unwrap().as_mut().unwrap())(lo, Some(hi));
        say(&[0.5; 4], &[0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 0.5, 0.5, 0.5]);
        m.pause(true);
        say(&[0.5; 4], &[0.5; 12]);
        m.pause(false);
        m.stop().unwrap();
        let folder = tmp.path().join(format!("meetings/{id}"));
        let rate = |f: &str| hound::WavReader::open(folder.join(f)).unwrap().spec().sample_rate;
        assert_eq!((rate("mic.wav"), rate("mic.hq.wav"), rate("them.hq.wav")), (16_000, 48_000, 48_000));
        let hq = samples(folder.join("mic.hq.wav"));
        assert_eq!(hq.len(), 3 * samples(folder.join("mic.wav")).len());
        assert_eq!(samples(folder.join("them.hq.wav")).len(), 3 * samples(folder.join("them.wav")).len(), "the call's copy is padded with it");
        let q = |v: f32| (v * i16::MAX as f32) as i16;
        assert_eq!((hq[0], hq[8], &hq[12..]), (q(0.1), q(0.9), &[0; 12][..]), "the mic's own 48 kHz samples, then the pause as silence");
    }

    #[test]
    fn paused_the_mic_keeps_its_time_as_silence_and_captions_are_left_out() {
        let tmp = tempfile::tempdir().unwrap();
        let mic = Held::default();
        let m = meetings(tmp.path(), mic.clone());
        assert!(!m.pause(true), "nothing is recording");
        let id = m.start(1_000).unwrap();
        let say = |v: f32| (mic.0.lock().unwrap().as_mut().unwrap())(&[v; 4], None);
        say(0.5);
        assert!(m.pause(true) && m.paused());
        say(0.5);
        assert_eq!(m.level(), 0.0);
        m.caption("Ana", 1_500, Some("secret"), 2_000);
        assert!(m.pause(false));
        say(0.5);
        m.caption("Bo", 1_500, Some("hello"), 2_000);
        m.pause(true);
        m.stop().unwrap();
        assert!(!m.paused(), "a stop ends the pause");
        let half = (0.5 * i16::MAX as f32) as i16;
        assert_eq!(samples(tmp.path().join(format!("meetings/{id}/mic.wav"))), [[half; 4], [0; 4], [half; 4]].concat());
        let names: Vec<String> = m.db.lock().unwrap().prepare("SELECT name FROM caption_event").unwrap().query_map([], |r| r.get(0)).unwrap().flatten().collect();
        assert_eq!(names, ["Bo"]);
    }

    #[test]
    fn muted_in_the_call_the_mic_keeps_its_time_as_silence_and_the_call_goes_on() {
        let tmp = tempfile::tempdir().unwrap();
        let (mic, kept) = (Held::default(), Kept::default());
        let m = meetings_with(tmp.path(), mic.clone(), kept.clone());
        assert!(!m.call_mute(1, true), "nothing is recording");
        assert!(!m.call_muted());
        let id = m.start(1_000).unwrap();
        assert!(!m.call_mute(id + 1, true), "a reading from another meeting changes nothing");
        assert!(!m.call_muted());
        let say = |v: f32| (mic.0.lock().unwrap().as_mut().unwrap())(&[v; 4], None);
        say(0.5);
        assert!(m.call_mute(id, true) && m.call_muted());
        say(0.5);
        assert_eq!(m.level(), 0.0, "a muted mic shows no level");
        let o = origin(&m);
        (kept.0.lock().unwrap().as_mut().unwrap())(Heard::Audio(o + Duration::from_secs_f64(12.0 / RATE as f64), &[0.25; 4], None));
        assert!(m.pause(true) && m.call_mute(id, false));
        assert!(m.paused(), "unmuting in the call doesn't resume a pause");
        say(0.5);
        assert!(m.pause(false));
        say(0.5);
        m.call_mute(id, true);
        m.stop().unwrap();
        assert!(!m.call_muted(), "a stop ends the mute");
        let half = (0.5 * i16::MAX as f32) as i16;
        assert_eq!(samples(tmp.path().join(format!("meetings/{id}/mic.wav"))), [[half; 4], [0; 4], [0; 4], [half; 4]].concat());
        let them = samples(tmp.path().join(format!("meetings/{id}/them.wav")));
        assert_eq!(them.iter().filter(|v| **v != 0).count(), 4, "the call is still recorded while the mic is muted: {them:?}");
    }

    #[test]
    fn while_the_pill_asks_after_a_call_neither_track_is_recorded_and_both_keep_their_time() {
        let tmp = tempfile::tempdir().unwrap();
        let (mic, kept) = (Held::default(), Kept::default());
        let m = meetings_with(tmp.path(), mic.clone(), kept.clone());
        assert!(!m.hold(true) && !m.held(), "nothing is recording");
        let id = m.start(1_000).unwrap();
        let say = |v: f32| (mic.0.lock().unwrap().as_mut().unwrap())(&[v; 4], None);
        say(0.5);
        let o = origin(&m);
        assert!(m.hold(true));
        say(0.5);
        (kept.0.lock().unwrap().as_mut().unwrap())(Heard::Audio(o + Duration::from_secs_f64(8.0 / RATE as f64), &[0.25; 4], None));
        assert_eq!(m.level(), 0.0);
        m.hold(false);
        say(0.5);
        m.alone();
        (kept.0.lock().unwrap().as_mut().unwrap())(Heard::Audio(o + Duration::from_secs_f64(12.0 / RATE as f64), &[0.25; 4], None));
        m.hold(true);
        m.stop().unwrap();
        assert!(!m.held(), "a stop ends it");
        let half = (0.5 * i16::MAX as f32) as i16;
        assert_eq!(samples(tmp.path().join(format!("meetings/{id}/mic.wav"))), [[half; 4], [0; 4], [half; 4]].concat());
        assert!(samples(tmp.path().join(format!("meetings/{id}/them.wav"))).iter().all(|v| *v == 0), "nor is the other side, then or once only the mic goes on");
    }

    #[test]
    fn mix_sums_both_tracks_clips_and_runs_to_the_longer() {
        let m: Vec<i16> = mix([1, 30_000, -30_000, 5].into_iter(), [2, 30_000, -30_000].into_iter()).collect();
        assert_eq!(m, [3, i16::MAX, i16::MIN, 5]);
    }

    #[test]
    fn audio_is_mixed_once_for_a_written_up_meeting_and_refused_otherwise() {
        let tmp = tempfile::tempdir().unwrap();
        let m = meetings(tmp.path(), Fake(0));
        {
            let db = m.db.lock().unwrap();
            for state in ["done", "transcribing", "done"] {
                db.execute("INSERT INTO meeting(started, state) VALUES (0, ?1)", [state]).unwrap();
            }
        }
        let folder = tmp.path().join("meetings/1");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("mic.wav"), wav_bytes(&[100, 200, 300])).unwrap();
        std::fs::write(folder.join("them.wav"), wav_bytes(&[10, 20])).unwrap();
        let path = m.audio(1).unwrap();
        assert_eq!(samples(path.clone()), [110, 220, 300]);
        std::fs::write(folder.join("mic.wav"), wav_bytes(&[0])).unwrap();
        assert_eq!(samples(m.audio(1).unwrap()), [110, 220, 300], "kept, not mixed again");
        assert!(m.audio(2).is_err(), "still being written up");
        assert!(m.audio(3).is_err(), "no audio on disk");
        assert!(m.audio(99).is_err());
    }

    #[test]
    fn playback_mutes_the_mic_where_it_only_carried_the_call_back_from_the_speakers() {
        let tmp = tempfile::tempdir().unwrap();
        let m = meetings(tmp.path(), Fake(0));
        {
            let db = m.db.lock().unwrap();
            db.execute("INSERT INTO meeting(started, state) VALUES (0, 'done')", []).unwrap();
            db.execute("INSERT INTO segment(meeting, start_ms, end_ms, speaker, text, echo) VALUES (1, 500, 1500, 'Me', 'their words again', 1)", []).unwrap();
            db.execute("INSERT INTO segment(meeting, start_ms, end_ms, speaker, text, echo) VALUES (1, 1800, 1900, 'Me', 'mine', 0)", []).unwrap();
        }
        let folder = tmp.path().join("meetings/1");
        std::fs::create_dir_all(&folder).unwrap();
        let n = 2 * RATE as usize;
        std::fs::write(folder.join("mic.wav"), wav_bytes(&vec![1000; n])).unwrap();
        std::fs::write(folder.join("them.wav"), wav_bytes(&vec![10; n])).unwrap();
        std::fs::write(folder.join("mix.wav"), wav_bytes(&[1, 2, 3])).unwrap(); // an older build's mix, echo and all
        let s = samples(m.audio(1).unwrap());
        let at = |ms: usize| s[ms * RATE as usize / 1000];
        assert_eq!(s.len(), n);
        assert_eq!((at(0), at(1000), at(1850)), (1010, 10, 1010), "the echo line is the call alone; the user's own line keeps the mic");
        assert_eq!((at(400), at(1600)), (10, 10), "with a margin, as the line's times are rough");
        assert!(s.windows(2).all(|w| (w[0] - w[1]).abs() <= 100), "faded, not clicked off");
    }

    /// A tone of `hz` at `amp`, `secs` long at `rate`, as 16-bit samples.
    fn tone(hz: f32, amp: f32, secs: f32, rate: u32) -> Vec<i16> {
        (0..(secs * rate as f32) as usize).map(|i| ((i as f32 * hz * std::f32::consts::TAU / rate as f32).sin() * amp * i16::MAX as f32) as i16).collect()
    }

    /// How much of `hz` is in `s` (48 kHz) over the 20 ms at `ms`, as an amplitude.
    fn level_of(s: &[f32], hz: f32, ms: usize) -> f32 {
        let at = ms * 48;
        let (mut c, mut q) = (0.0, 0.0);
        for (i, v) in s[at..at + 960].iter().enumerate() {
            let w = i as f32 * hz * std::f32::consts::TAU / 48_000.0;
            (c, q) = (c + v * w.cos(), q + v * w.sin());
        }
        2.0 * (c * c + q * q).sqrt() / 960.0
    }

    fn decode(path: &std::path::Path) -> Vec<f32> {
        let out = path.with_extension("decoded.wav");
        assert!(std::process::Command::new("/usr/bin/afconvert").args(["-f", "WAVE", "-d", "LEI16"]).arg(path).arg(&out).status().unwrap().success());
        let r = hound::WavReader::open(&out).unwrap();
        assert_eq!(r.spec().sample_rate, 48_000);
        r.into_samples::<i16>().map(|v| v.unwrap() as f32 / 32768.0).collect()
    }

    #[test]
    fn playback_is_made_from_the_48k_copy_keeping_the_highs_and_muting_the_echo_and_survives_compacting() {
        let tmp = tempfile::tempdir().unwrap();
        let m = meetings(tmp.path(), Fake(0));
        {
            let db = m.db.lock().unwrap();
            db.execute("INSERT INTO meeting(started, state) VALUES (0, 'done')", []).unwrap();
            db.execute("INSERT INTO segment(meeting, start_ms, end_ms, speaker, text, echo) VALUES (1, 500, 1500, 'Me', 'their words again', 1)", []).unwrap();
        }
        let folder = tmp.path().join("meetings/1");
        std::fs::create_dir_all(&folder).unwrap();
        let put = |name: &str, s: Vec<i16>, rate: u32| {
            let mut w = create_at(folder.join(name), rate).unwrap();
            s.into_iter().for_each(|v| w.write_sample(v).unwrap());
            w.finalize().unwrap();
        };
        put("mic.wav", tone(1_000.0, 0.3, 2.0, RATE), RATE);
        put("them.wav", vec![0; 2 * RATE as usize], RATE);
        put("mic.hq.wav", tone(1_000.0, 0.3, 2.0, HI), HI);
        put("them.hq.wav", tone(12_000.0, 0.2, 2.0, HI), HI); // past what 16 kHz can hold
        let check = |path: PathBuf| {
            assert_eq!(path.file_name().unwrap(), "play.m4a");
            let s = decode(&path);
            assert!((s.len() as i64 - 96_000).abs() < 100, "{}", s.len());
            assert!(level_of(&s, 12_000.0, 300) > 0.15, "the call's highs are kept");
            assert!(level_of(&s, 1_000.0, 200) > 0.25, "the mic plays outside the echo line");
            assert!(level_of(&s, 1_000.0, 1_000) < 0.01, "and is muted in it");
        };
        check(m.audio(1).unwrap());
        m.compact(1).unwrap();
        assert!(!folder.join("mic.hq.wav").exists() && folder.join("mic.m4a").exists() && folder.join("them.m4a").exists(), "the copies are kept small");
        std::fs::remove_file(folder.join("play.m4a")).unwrap(); // as Transcribe again does
        check(m.audio(1).unwrap());
        assert!(std::fs::read_dir(&folder).unwrap().flatten().all(|e| !e.file_name().to_string_lossy().contains("part")), "no working files left");
    }

    #[test]
    fn rename_and_delete_leave_a_meeting_being_written_up_alone() {
        let tmp = tempfile::tempdir().unwrap();
        let m = meetings(tmp.path(), Fake(0));
        {
            let db = m.db.lock().unwrap();
            for (started, state) in [(10, "done"), (20, "failed"), (30, "transcribing")] {
                db.execute("INSERT INTO meeting(started, state) VALUES (?1, ?2)", (started, state)).unwrap();
                db.execute("INSERT INTO segment(meeting, start_ms, end_ms, speaker, text) VALUES (last_insert_rowid(), 0, 0, 'Me', 'hi')", []).unwrap();
            }
        }
        for id in 1..=3 {
            std::fs::create_dir_all(tmp.path().join(format!("meetings/{id}"))).unwrap();
        }
        m.rename(1, "  Standup  ").unwrap();
        assert!(m.rename(1, "   ").is_err());
        assert!(m.rename(99, "x").is_err());
        assert_eq!(list(&m.db.lock().unwrap()).unwrap().iter().find(|r| r.id == 1).unwrap().title, "Standup");

        assert!(m.delete(Some(3)).is_err(), "being written up");
        m.delete(Some(1)).unwrap();
        assert!(!tmp.path().join("meetings/1").exists());
        m.delete(None).unwrap();
        let db = m.db.lock().unwrap();
        assert_eq!(list(&db).unwrap().iter().map(|r| r.id).collect::<Vec<_>>(), [3]);
        assert_eq!(db.query_row("SELECT COUNT(*) FROM segment", [], |r| r.get::<_, i64>(0)).unwrap(), 1);
        assert!(tmp.path().join("meetings/3").exists() && !tmp.path().join("meetings/2").exists());
    }

    #[test]
    fn when_says_today_and_yesterday() {
        let now = 1_700_000_000_000;
        assert!(when(now, now).starts_with("Today "));
        assert!(when(now - 86_400_000, now).starts_with("Yesterday "));
        assert!(!when(now - 5 * 86_400_000, now).contains("day"));
    }

    // ---- meeting speech-to-text on an Endpoint (#45) ----

    const MARK: i16 = 12_345; // a sample no square wave has: if it is in an upload, a muted stretch left the Mac

    fn write_samples(dir: &std::path::Path, id: i64, name: &str, samples: &[i16]) {
        let folder = dir.join(format!("meetings/{id}"));
        std::fs::create_dir_all(&folder).unwrap();
        let mut w = create(folder.join(name)).unwrap();
        samples.iter().for_each(|s| w.write_sample(*s).unwrap());
        w.finalize().unwrap();
    }

    /// The WAV in an upload: its 16 kHz mono samples.
    fn uploaded(body: &[u8]) -> Vec<i16> {
        let at = body.windows(4).position(|w| w == b"RIFF").expect("a WAV in the upload");
        let r = hound::WavReader::new(std::io::Cursor::new(&body[at..])).unwrap();
        assert_eq!((r.spec().sample_rate, r.spec().channels, r.spec().bits_per_sample), (16_000, 1, 16));
        r.into_samples::<i16>().map(Result::unwrap).collect()
    }

    fn has_mark(body: &[u8]) -> bool {
        body.windows(16).any(|w| w == MARK.to_le_bytes().repeat(8))
    }

    type Bodies = Arc<Mutex<Vec<Vec<u8>>>>;

    /// A recorded meeting with chunks of 2 s, an OpenRouter-style Endpoint on a local server picked for it, and the
    /// server's bodies. The server says, 0.1 s into each chunk, how many samples it got, for $0.001; while `broken`, an
    /// upload carrying `MARK` fails.
    fn endpoint_meeting(tmp: &std::path::Path, broken: Arc<std::sync::atomic::AtomicBool>) -> (Meetings, i64, Transcriber, Bodies) {
        let (base, bodies) = crate::ai::tests::server(move |path, _, body| {
            assert_eq!(path, "/audio/transcriptions");
            if broken.load(std::sync::atomic::Ordering::SeqCst) && has_mark(body) {
                return (500, "busy".into());
            }
            (200, answer(body))
        });
        let (m, id, e) = endpoint_at(tmp, &base);
        (m, id, e, bodies)
    }

    /// What the test Endpoint says for an upload: how many samples it got, 0.1 s into the chunk, for $0.001.
    fn answer(body: &[u8]) -> String {
        serde_json::json!({ "segments": [{ "start": 0.1, "end": 0.2, "text": uploaded(body).len().to_string() }], "usage": { "cost": 0.001 } }).to_string()
    }

    /// A recorded meeting with chunks of 2 s and the Endpoint at `base` picked for it.
    fn endpoint_at(tmp: &std::path::Path, base: &str) -> (Meetings, i64, Transcriber) {
        let mut m = meetings(tmp, Fake(0));
        (m.chunk, m.backoff) = (2 * RATE as usize, Duration::ZERO);
        let keys = crate::ai::tests::Memory::default();
        let db = m.db.lock().unwrap();
        let p = crate::ai::add(&db, &keys, "openai", "Cloud", base, "").unwrap();
        crate::ai::feature_set(&db, crate::ai::STT, &format!("{}|whisper", serde_json::to_value(&p).unwrap()["id"])).unwrap();
        let e = Transcriber::Endpoint(crate::ai::stt_endpoint(&db, &keys).unwrap().unwrap());
        let id = db.query_row("INSERT INTO meeting(started, state) VALUES (1, 'recorded') RETURNING id", [], |r| r.get(0)).unwrap();
        drop(db);
        (m, id, e)
    }

    fn stt_of(m: &Meetings, id: i64) -> serde_json::Value {
        page(&m.db.lock().unwrap(), id).unwrap().stt.unwrap_or_default()
    }

    #[test]
    fn an_endpoint_gets_each_track_in_chunks_and_its_times_are_shifted_by_each_chunks_offset() {
        let tmp = tempfile::tempdir().unwrap();
        let (m, id, e, bodies) = endpoint_meeting(tmp.path(), Default::default());
        write_track(tmp.path(), id, "mic.wav", &[(false, 5.0)]);
        write_track(tmp.path(), id, "them.wav", &[(true, 5.0)]);
        let local = Count::default();
        m.transcribe(id, &local, &Voiced(Err("x".into())), &e, true, &mut |_| {}).unwrap();
        // Loud all through, so each cut falls where a window first ties: 1.55 s, then 3.1 s.
        let line = |ms: i64, n: usize| (ms, "Them".to_string(), n.to_string());
        assert_eq!(said(&m, id), [line(100, 24_800), line(1650, 24_800), line(3200, 30_400)]);
        assert!(local.0.lock().unwrap().is_empty(), "nothing ran on the Local model");
        let bodies = bodies.lock().unwrap();
        assert_eq!(bodies.len(), 3, "the silent mic sent nothing");
        assert!(bodies.iter().all(|b| uploaded(b).len() <= 2 * RATE as usize));
        let stt = stt_of(&m, id);
        assert_eq!((&stt["provider"], &stt["model"], stt["off"].as_bool()), (&serde_json::json!("Cloud"), &serde_json::json!("whisper"), Some(false)));
        assert!((stt["cost"]["usd"].as_f64().unwrap() - 0.003).abs() < 1e-9, "{stt}");
    }

    #[test]
    fn possibly_muted_mic_stretches_never_reach_the_endpoint_and_are_transcribed_locally() {
        let tmp = tempfile::tempdir().unwrap();
        let (m, id, e, bodies) = endpoint_meeting(tmp.path(), Default::default());
        let r = RATE as usize;
        let mic: Vec<i16> = [wave(true, 3.0), vec![MARK; 4 * r], wave(true, 3.0)].concat();
        write_samples(tmp.path(), id, "mic.wav", &mic);
        write_track(tmp.path(), id, "them.wav", &[(false, 10.0)]);
        m.db.lock().unwrap().execute("UPDATE meeting SET ended = started + 10000 WHERE id = ?1", [id]).unwrap();
        for (at, s) in [(0, "unmuted"), (3000, "muted"), (7000, "unmuted")] {
            m.db.lock().unwrap().execute("INSERT INTO mute_event(meeting, at_ms, state, source) VALUES (?1, ?2, ?3, 'teams')", (id, at, s)).unwrap();
        }
        let local = Count::default();
        m.transcribe(id, &local, &Voiced(Err("x".into())), &e, true, &mut |_| {}).unwrap();
        assert_eq!(local.0.lock().unwrap().iter().sum::<usize>(), 6 * r, "3 to 7 s, a second wider each way, on this Mac");
        let sent = bodies.lock().unwrap().clone();
        assert_eq!(sent.len(), 2, "0 to 2 s and 8 to 10 s");
        assert!(sent.iter().all(|b| !has_mark(b)), "a muted sample was uploaded");
        let p = page(&m.db.lock().unwrap(), id).unwrap();
        let muted = p.segments.iter().find(|l| l.muted).expect("the muted line, from the Local model");
        include(&m.db.lock().unwrap(), &[muted.id]).unwrap();
        assert_eq!(bodies.lock().unwrap().len(), 2, "including it sends nothing");
        // Try again on the same meeting: the muted stretch stays local.
        m.transcribe(id, &local, &Voiced(Err("x".into())), &e, true, &mut |_| {}).unwrap();
        assert!(bodies.lock().unwrap().iter().all(|b| !has_mark(b)));
    }

    #[test]
    fn a_mic_track_that_drifted_from_the_mute_timeline_or_an_old_meeting_never_reaches_the_endpoint() {
        let tmp = tempfile::tempdir().unwrap();
        let (m, id, e, bodies) = endpoint_meeting(tmp.path(), Default::default());
        // The meeting ran 10 s but the mic track is 8 s: muted 3 to 5 s on the clock is later in the samples.
        let r = RATE as usize;
        write_samples(tmp.path(), id, "mic.wav", &vec![MARK; 8 * r]);
        write_samples(tmp.path(), id, "them.wav", &wave(true, 8.0));
        for (at, s) in [(0, "unmuted"), (3000, "muted"), (5000, "unmuted")] {
            m.db.lock().unwrap().execute("INSERT INTO mute_event(meeting, at_ms, state, source) VALUES (?1, ?2, ?3, 'teams')", (id, at, s)).unwrap();
        }
        let local = Count::default();
        let none = || bodies.lock().unwrap().iter().all(|b| !has_mark(b)) && !bodies.lock().unwrap().is_empty();
        // No `ended`: recorded by an older build.
        m.transcribe(id, &local, &Voiced(Err("x".into())), &e, true, &mut |_| {}).unwrap();
        assert!(none(), "the mic went to the Endpoint, or the call didn't");
        assert_eq!(local.0.lock().unwrap().iter().sum::<usize>(), 8 * r, "the whole mic, on this Mac");
        m.db.lock().unwrap().execute("UPDATE meeting SET ended = started + 10000 WHERE id = ?1", [id]).unwrap();
        m.transcribe(id, &local, &Voiced(Err("x".into())), &e, true, &mut |_| {}).unwrap();
        m.transcribe(id, &local, &Voiced(Err("x".into())), &Transcriber::Local(None), true, &mut |_| {}).unwrap();
        assert!(none(), "2 s of drift: the mic stays here on retry and Transcribe locally");
        // Within half a second, the timeline is trusted and the unmuted mic goes.
        m.db.lock().unwrap().execute("UPDATE meeting SET ended = started + 8400 WHERE id = ?1", [id]).unwrap();
        m.transcribe(id, &local, &Voiced(Err("x".into())), &e, true, &mut |_| {}).unwrap();
        assert!(bodies.lock().unwrap().iter().any(|b| has_mark(b)));
    }

    #[test]
    fn a_failing_chunk_is_retried_then_the_meeting_is_incomplete_and_retry_sends_only_what_failed() {
        let tmp = tempfile::tempdir().unwrap();
        let broken = Arc::new(std::sync::atomic::AtomicBool::new(true));
        let (m, id, e, bodies) = endpoint_meeting(tmp.path(), broken.clone());
        write_track(tmp.path(), id, "mic.wav", &[(true, 1.0)]);
        write_samples(tmp.path(), id, "them.wav", &[MARK; RATE as usize]);
        let err = m.transcribe(id, &Count::default(), &Voiced(Err("x".into())), &e, true, &mut |_| {}).unwrap_err();
        assert!(err.starts_with("Transcription incomplete (1 of 2): ") && err.ends_with("HTTP 500"), "{err}");
        assert_eq!(bodies.lock().unwrap().len(), 5, "the mic once, the call once and 3 retries");
        let row = list(&m.db.lock().unwrap()).unwrap().into_iter().find(|r| r.id == id).unwrap();
        assert!(row.state == "failed" && row.incomplete && row.failure.as_deref() == Some(err.as_str()));
        broken.store(false, std::sync::atomic::Ordering::SeqCst);
        m.transcribe(id, &Count::default(), &Voiced(Err("x".into())), &e, true, &mut |_| {}).unwrap();
        assert_eq!(bodies.lock().unwrap().len(), 6, "only the chunk that failed went again");
        assert_eq!((said(&m, id).len(), state(&m, id)), (2, ("done".into(), None)));
        assert!((stt_of(&m, id)["cost"]["usd"].as_f64().unwrap() - 0.002).abs() < 1e-9);
        m.transcribe(id, &Count::default(), &Voiced(Err("x".into())), &e, false, &mut |_| {}).unwrap();
        assert_eq!(bodies.lock().unwrap().len(), 8, "Transcribe again on the same model sends both chunks again");
    }

    #[test]
    fn transcribe_locally_keeps_what_the_endpoint_did_and_does_the_rest_on_this_mac() {
        let tmp = tempfile::tempdir().unwrap();
        let (m, id, e, bodies) = endpoint_meeting(tmp.path(), Arc::new(std::sync::atomic::AtomicBool::new(true)));
        write_track(tmp.path(), id, "mic.wav", &[(true, 1.0)]);
        write_samples(tmp.path(), id, "them.wav", &[MARK; RATE as usize]);
        assert!(m.transcribe(id, &Count::default(), &Voiced(Err("x".into())), &e, true, &mut |_| {}).is_err());
        let n = bodies.lock().unwrap().len();
        let local = Count::default();
        m.transcribe(id, &local, &Voiced(Err("x".into())), &Transcriber::Local(None), true, &mut |_| {}).unwrap();
        assert_eq!((bodies.lock().unwrap().len(), local.0.lock().unwrap().clone()), (n, vec![RATE as usize]), "the call's chunk only, locally");
        let line = |ms: i64, who: &str, t: &str| (ms, who.to_string(), t.to_string());
        assert_eq!(said(&m, id), [line(100, "Me", "16000"), line(100, "Them", "1")]);
        assert_eq!(state(&m, id), ("done".into(), None));
        assert_eq!(stt_of(&m, id)["model"], "whisper", "the Endpoint did part of it");
    }

    #[test]
    fn a_not_set_endpoint_sends_nothing_and_leaves_the_meeting_incomplete() {
        let tmp = tempfile::tempdir().unwrap();
        let (m, id, _, bodies) = endpoint_meeting(tmp.path(), Default::default());
        write_track(tmp.path(), id, "mic.wav", &[(true, 1.0)]);
        write_track(tmp.path(), id, "them.wav", &[(true, 1.0)]);
        let err = m.transcribe(id, &Count::default(), &Voiced(Err("x".into())), &Transcriber::Unavailable("Meeting speech-to-text: Not set".into()), true, &mut |_| {}).unwrap_err();
        assert_eq!(err, "Transcription incomplete (0 of 2): Meeting speech-to-text: Not set");
        assert!(bodies.lock().unwrap().is_empty());
    }

    // AC31
    #[test]
    fn the_local_model_never_touches_the_endpoint_or_records_one() {
        let tmp = tempfile::tempdir().unwrap();
        let (m, id, _, bodies) = endpoint_meeting(tmp.path(), Default::default());
        write_track(tmp.path(), id, "mic.wav", &[(true, 1.0)]);
        write_track(tmp.path(), id, "them.wav", &[(true, 1.0)]);
        m.transcribe(id, &Count::default(), &Voiced(Err("x".into())), &Transcriber::Local(None), false, &mut |_| {}).unwrap();
        assert!(bodies.lock().unwrap().is_empty() && page(&m.db.lock().unwrap(), id).unwrap().stt.is_none());
    }

    #[test]
    fn possibly_muted_is_anything_but_unmuted_once_the_add_on_reported_widened_a_second() {
        use MuteState::*;
        let s = |sec: f64| (sec * RATE as f64) as usize;
        let len = s(20.0);
        assert!(private(&[], len).is_empty(), "no add-on, nothing to keep back");
        assert_eq!(private(&[(0, Unmuted), (5000, Muted), (8000, Unmuted)], len), [(s(4.0), s(9.0))]);
        assert_eq!(private(&[(3000, Unmuted), (10_000, Unknown)], len), [(0, s(4.0)), (s(9.0), len)], "before the first report, and a drop");
        assert_eq!(private(&[(0, Muted), (1500, Unmuted), (2500, Muted)], len), [(0, len)], "a gap under the padding stays private");
        assert_eq!(runs(&[(s(4.0), s(9.0))], len), [(0, s(4.0), false), (s(4.0), s(9.0), true), (s(9.0), len, false)]);
    }

    // ---- only speech is transcribed (#463) ----

    /// The pieces of a stretch `len` long, from all its speech ranges at once.
    fn pieces(ranges: &[(usize, usize, bool)], len: usize) -> Vec<(usize, usize)> {
        join(ranges.to_vec()).into_iter().filter_map(|r| piece(r, len)).collect()
    }

    const S: usize = RATE as usize;
    /// Room noise and typing: louder than `QUIET`, and no speech to the fake check.
    fn hum(secs: f64) -> Vec<i16> {
        (0..(secs * RATE as f64) as usize).map(|i| if (i / 20) % 2 == 0 { 1000 } else { -1000 }).collect()
    }
    /// Speech to the fake check: `wave`.
    fn talk(secs: f64) -> Vec<i16> {
        wave(true, secs)
    }
    fn at(secs: f64) -> usize {
        (secs * RATE as f64).round() as usize
    }

    /// Where `audio` is speech to the fake check: louder than 0.3 (`wave`, `MARK` and `THEM`), joined across a sign change.
    fn loud(audio: &[f32]) -> Vec<(usize, usize)> {
        let mut out: Vec<(usize, usize)> = vec![];
        for (i, _) in audio.iter().enumerate().filter(|(_, x)| x.abs() >= 0.3) {
            match out.last_mut() {
                Some(l) if l.1 == i => l.1 = i + 1,
                _ => out.push((i, i + 1)),
            }
        }
        out
    }

    /// A fake speech check that hears `loud` audio, and fails with "no model" on the windows `fail` picks; `hook` runs
    /// first with the window's number. Transcribes like `Count`, and logs what it was asked, in order.
    #[derive(Default)]
    struct Ears {
        said: Count,
        log: Mutex<Vec<&'static str>>,
        fail: Option<fn(usize) -> bool>,
        hook: Option<Box<dyn Fn(usize) + Send + Sync>>,
        /// Misses all speech: every window it checks has none.
        deaf: bool,
    }
    impl Stt for Ears {
        fn transcribe(&self, audio: &[f32], model: Option<&str>) -> Result<Vec<Segment>, String> {
            self.log.lock().unwrap().push("transcribe");
            self.said.transcribe(audio, model)
        }
        fn speech(&self, audio: &[f32]) -> Result<Vec<(usize, usize)>, String> {
            let n = {
                let mut log = self.log.lock().unwrap();
                log.push("check");
                log.iter().filter(|e| **e == "check").count() - 1
            };
            if let Some(hook) = &self.hook {
                hook(n);
            }
            if self.fail.is_some_and(|f| f(n)) {
                return Err("no model".into());
            }
            Ok(if self.deaf { vec![] } else { loud(audio) })
        }
    }
    impl Ears {
        fn failing(fail: fn(usize) -> bool) -> Self {
            Ears { fail: Some(fail), ..Default::default() }
        }
        fn checks(&self) -> usize {
            self.log.lock().unwrap().iter().filter(|e| **e == "check").count()
        }
        fn heard(&self) -> usize {
            self.said.0.lock().unwrap().iter().sum()
        }
    }

    fn sent_len(bodies: &Bodies) -> usize {
        bodies.lock().unwrap().iter().map(|b| uploaded(b).len()).sum()
    }

    // AC6, AC7
    #[test]
    fn ranges_closer_than_two_seconds_join_and_each_piece_is_padded_within_its_stretch() {
        let len = at(60.0);
        assert_eq!(pieces(&[(at(10.0), at(11.0), false), (at(12.9), at(14.0), false)], len), [(at(9.7), at(14.3))], "a 1.9 s gap is kept");
        assert_eq!(pieces(&[(at(10.0), at(11.0), false), (at(13.0), at(14.0), false)], len), [(at(9.7), at(11.3)), (at(12.7), at(14.3))], "a 2 s gap is not");
        assert_eq!(pieces(&[(at(0.1), at(2.0), false), (at(58.0), at(59.9), false)], len), [(0, at(2.3)), (at(57.7), len)], "the padding stops at the ends");
    }

    // AC35, AC36, AC37
    #[test]
    fn a_piece_under_the_minimum_with_its_padding_is_dropped_unless_its_check_failed() {
        let len = at(60.0);
        assert_eq!(pieces(&[(at(10.0), at(10.2), false)], len), [], "0.8 s with its padding");
        assert_eq!(pieces(&[(at(10.0), at(10.3), false)], len), [(at(9.7), at(10.6))], "0.9 s with its padding (Q25)");
        assert_eq!(pieces(&[(at(10.0), at(10.4), false)], len), [(at(9.7), at(10.7))], "1.0 s with its padding");
        assert_eq!(pieces(&[(0, at(0.5), true)], at(0.5)), [(0, at(0.5))], "a failed check never drops audio");
        assert_eq!(pieces(&[(at(10.0), at(10.2), false), (at(11.0), at(11.1), true)], len).len(), 1, "joined with failed audio, kept");
    }

    /// The chunks of all of a walk's parts, and the windows it took.
    fn walk(stt: &dyn Stt, samples: &[i16], window: usize) -> (Vec<(usize, usize)>, usize, Option<String>) {
        let (mut spoken, mut chunks, mut windows) = (Spoken::new(samples.len(), window), vec![], 0);
        while let Some(parts) = spoken.next(Some(stt), samples) {
            windows += 1;
            chunks.extend(parts.into_iter().flat_map(|(x, y)| cuts(&samples[x..y], window).into_iter().map(move |(p, q)| (x + p, x + q))));
        }
        (chunks, windows, spoken.why)
    }

    /// The chunks of `pieces` of the whole stretch's speech at once.
    fn at_once(samples: &[i16], window: usize) -> Vec<(usize, usize)> {
        let f: Vec<f32> = samples.iter().map(|s| *s as f32 / 32768.0).collect();
        let ranges: Vec<_> = loud(&f).into_iter().map(|(a, b)| (a, b, false)).collect();
        pieces(&ranges, samples.len()).into_iter().flat_map(|(x, y)| cuts(&samples[x..y], window).into_iter().map(move |(p, q)| (x + p, x + q))).collect()
    }

    // AC14, and the rule that the order of work never moves a piece
    #[test]
    fn window_by_window_gives_the_same_chunks_as_the_whole_stretch_and_speech_on_a_border_is_one_piece() {
        let w = at(10.0);
        let tracks = [
            [hum(9.5), talk(1.0), hum(20.0)].concat(),                                             // across the border of the first two windows
            [hum(3.0), talk(1.0), hum(1.5), talk(1.0), hum(2.5), talk(0.5), hum(5.0), talk(25.0), hum(0.2), talk(3.0)].concat(),
            [talk(0.2), hum(7.8), talk(0.6), hum(1.0), talk(0.4), hum(30.0)].concat(),
            talk(35.0),
        ];
        for t in &tracks {
            let (chunks, windows, why) = walk(&Ears::default(), t, w);
            assert_eq!(chunks, at_once(t, w));
            assert_eq!((windows, why), (t.len().div_ceil(w), None));
        }
        let (chunks, _, _) = walk(&Ears::default(), &tracks[0], w);
        assert_eq!(chunks, [(at(9.2), at(10.8))], "one piece, transcribed once");
        assert_eq!(walk(&Ears::default(), &[], w).1, 0, "no samples, no check (Q14)");
    }

    // AC17, AC11 (one window at a time)
    #[test]
    fn a_window_whose_check_fails_is_all_kept_and_the_others_only_their_speech() {
        let w = at(10.0);
        let t = [hum(4.0), talk(1.0), hum(15.0), talk(1.0), hum(9.0)].concat();
        let (chunks, windows, why) = walk(&Ears::failing(|n| n == 1), &t, w);
        assert_eq!((windows, why.as_deref()), (3, Some("no model")));
        // Window 1 is 9 to 20 s: all of it, padded and joined with the speech right after it, cut as one piece.
        let tail = cuts(&t[at(8.7)..at(21.3)], w).into_iter().map(|(a, b)| (at(8.7) + a, at(8.7) + b));
        assert_eq!(chunks, [(at(3.7), at(5.3))].into_iter().chain(tail).collect::<Vec<_>>());
    }

    // AC1
    #[test]
    fn an_endpoint_gets_only_the_padded_speech_of_a_noisy_track() {
        let tmp = tempfile::tempdir().unwrap();
        let (mut m, id, e, bodies) = endpoint_meeting(tmp.path(), Default::default());
        m.chunk = 60 * S;
        let mic = [hum(10.0), talk(30.0), hum(560.0)].concat();
        write_samples(tmp.path(), id, "mic.wav", &mic);
        m.transcribe(id, &Ears::default(), &Voiced(Err("x".into())), &e, true, &mut |_| {}).unwrap();
        let sent: Vec<Vec<i16>> = bodies.lock().unwrap().iter().map(|b| uploaded(b)).collect();
        assert_eq!(sent, [mic[at(9.7)..at(40.3)].to_vec()]);
        assert_eq!(sent_len(&bodies), at(30.6));
    }

    const THEM: i16 = -15_000; // speech only the call's track has

    // AC2
    #[test]
    fn both_tracks_are_checked_and_each_sends_only_its_own_speech() {
        let tmp = tempfile::tempdir().unwrap();
        let (m, id, e, bodies) = endpoint_meeting(tmp.path(), Default::default());
        write_samples(tmp.path(), id, "mic.wav", &[hum(1.0), talk(1.0), hum(8.0)].concat());
        write_samples(tmp.path(), id, "them.wav", &[hum(6.0), vec![THEM; S], hum(3.0)].concat());
        let ears = Ears::default();
        m.transcribe(id, &ears, &Voiced(Err("x".into())), &e, true, &mut |_| {}).unwrap();
        assert!(ears.checks() >= 2, "both tracks checked");
        let sent: Vec<Vec<i16>> = bodies.lock().unwrap().iter().map(|b| uploaded(b)).collect();
        assert_eq!(sent.len(), 2);
        let me = sent.iter().find(|b| !b.contains(&THEM)).expect("Me's piece");
        let them = sent.iter().find(|b| b.contains(&THEM)).expect("Them's piece");
        assert_eq!((me.len(), them.len()), (at(1.6), at(1.6)));
        assert!(!them.contains(&16_000), "Me's speech in Them's upload");
    }

    // AC3
    #[test]
    fn the_local_model_gets_only_the_speech_too() {
        let tmp = tempfile::tempdir().unwrap();
        let (mut m, id, _, bodies) = endpoint_meeting(tmp.path(), Default::default());
        m.chunk = 60 * S;
        write_samples(tmp.path(), id, "mic.wav", &[hum(10.0), talk(30.0), hum(80.0)].concat());
        let ears = Ears::default();
        m.transcribe(id, &ears, &Voiced(Err("x".into())), &Transcriber::Local(None), true, &mut |_| {}).unwrap();
        assert_eq!(ears.heard(), at(30.6));
        assert!(bodies.lock().unwrap().is_empty());
    }

    // AC49: "Thanks." of the fixture (4.82 s to 5.40 s), turned down 20 dB, alone at 10 s in 30 s of zeros. At -26 dB
    // the check at threshold 0.4 misses it (-25 dB passes on transcribe.cpp, job 490 Q27): a known limit, Transcribe again
    // on the Local model gets it back (Q24-Q26).
    #[test]
    fn a_lone_quiet_word_is_found_by_the_real_check_and_its_piece_is_long_enough() {
        let r = hound::WavReader::open(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/two-speakers.wav")).unwrap();
        let fixture: Vec<i16> = r.into_samples::<i16>().map(Result::unwrap).collect();
        let word = &fixture[at(4.82)..at(5.40)];
        let (from, to) = (at(10.0), at(10.0) + word.len());
        let at_db = |db: f32| {
            let mut audio = vec![0.0; at(30.0)];
            for (i, s) in word.iter().enumerate() {
                audio[from + i] = *s as f32 / 32768.0 * 10f32.powf(db / 20.0);
            }
            let found = crate::vad::speech(&crate::vad::model_path(None).unwrap(), &audio).unwrap();
            (found.into_iter().find(|r| r.0 < to && r.1 > from), audio.len())
        };
        for db in [-20.0, -25.0] {
            let (hit, len) = at_db(db);
            let hit = hit.unwrap_or_else(|| panic!("the word was missed at {db} dB"));
            let (a, b) = piece((hit.0, hit.1, false), len).unwrap_or_else(|| panic!("{hit:?} makes a piece under MIN_PIECE"));
            assert!(a <= from && b >= to, "the piece {:?} doesn't cover the word {:?}", (a, b), (from, to));
            assert!(b - a >= MIN_PIECE);
        }
        // Q26: a check that finds it now gets the wiki's limit (05-meeting-capture.md) updated with this line.
        assert_eq!(at_db(-26.0).0, None, "the word at -26 dB is found");
    }

    // AC48
    #[test]
    fn transcribe_again_on_the_local_model_skips_the_speech_check_and_nothing_else_does() {
        let tmp = tempfile::tempdir().unwrap();
        let (mut m, id, e, bodies) = endpoint_meeting(tmp.path(), Default::default());
        m.chunk = 60 * S;
        write_samples(tmp.path(), id, "mic.wav", &[vec![0; at(5.0)], talk(10.0), vec![0; at(5.0)]].concat());
        let deaf = || Ears { deaf: true, ..Default::default() };
        let ears = deaf();
        m.transcribe(id, &ears, &Voiced(Err("x".into())), &Transcriber::Local(None), false, &mut |_| {}).unwrap();
        assert_eq!(ears.checks(), 0, "Transcribe again on the Local model");
        assert_eq!(ears.heard(), at(20.0), "all of a chunk with sound in it, as before #463");
        for (with, keep_done, why) in [(&e, false, "Transcribe again with an Endpoint"), (&e, true, "Retry"), (&Transcriber::Local(None), true, "Transcribe locally")] {
            let ears = deaf();
            m.transcribe(id, &ears, &Voiced(Err("x".into())), with, keep_done, &mut |_| {}).unwrap();
            assert!(ears.checks() > 0, "{why}");
            assert_eq!(ears.heard(), 0, "{why}");
        }
        assert!(bodies.lock().unwrap().is_empty());
    }

    // trial-1 C1: an upload that panics still answers its chunk, so the write-up waiting for every answer ends.
    #[test]
    fn an_upload_that_panics_answers_its_chunk_and_the_others_go_on() {
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            let audio = [1i16; 4];
            let send = |n: usize, _: &[i16]| -> Answer {
                assert_ne!(n, 1, "the upload fell over");
                Ok((vec![], crate::ai::Cost::Free))
            };
            let mut got = uploading(Some(send), |jobs, back| {
                (0..PARALLEL).for_each(|i| jobs.send((i, i + 1, &audio[..])).unwrap());
                (0..PARALLEL).map_while(|_| back.recv().ok()).map(|(i, r)| (i, r.is_ok())).collect::<Vec<_>>()
            });
            got.sort();
            let _ = tx.send(got);
        });
        assert_eq!(rx.recv_timeout(Duration::from_secs(10)), Ok(vec![(0, false), (1, true), (2, true)]));
    }

    /// Mute timeline: muted from `from` to `to` ms of a meeting `len` ms long.
    fn muted_between(m: &Meetings, id: i64, from: i64, to: i64, len: i64) {
        m.db.lock().unwrap().execute("UPDATE meeting SET ended = started + ?2 WHERE id = ?1", (id, len)).unwrap();
        for (at, s) in [(0, "unmuted"), (from, "muted"), (to, "unmuted")] {
            m.db.lock().unwrap().execute("INSERT INTO mute_event(meeting, at_ms, state, source) VALUES (?1, ?2, ?3, 'teams')", (id, at, s)).unwrap();
        }
    }

    // AC4, AC8
    #[test]
    fn speech_in_a_possibly_muted_stretch_stays_local_and_padding_never_reaches_into_it() {
        let tmp = tempfile::tempdir().unwrap();
        let (m, id, e, bodies) = endpoint_meeting(tmp.path(), Default::default());
        // Muted 4 to 8 s, so private 3 to 9 s; its speech is MARK. Speech after it starts 0.1 s after 9 s.
        let mic = [hum(1.0), talk(1.0), hum(2.0), vec![MARK; 2 * S], hum(3.1), talk(1.0), hum(4.9)].concat();
        write_samples(tmp.path(), id, "mic.wav", &mic);
        muted_between(&m, id, 4000, 8000, 15_000);
        let ears = Ears::default();
        m.transcribe(id, &ears, &Voiced(Err("x".into())), &e, true, &mut |_| {}).unwrap();
        let sent: Vec<Vec<i16>> = bodies.lock().unwrap().iter().map(|b| uploaded(b)).collect();
        assert!(bodies.lock().unwrap().iter().all(|b| !has_mark(b)), "a muted sample was uploaded");
        assert_eq!(ears.heard(), at(2.6), "the muted speech, padded, on this Mac");
        assert!(sent.contains(&mic[at(9.0)..at(10.4)].to_vec()), "starts where the stretch ends, not 300 ms into it");
        assert!(sent.contains(&mic[at(0.7)..at(2.3)].to_vec()));
    }

    // AC5
    #[test]
    fn a_line_keeps_its_time_in_the_recording_after_skipped_audio() {
        let tmp = tempfile::tempdir().unwrap();
        let (mut m, id, _, _) = endpoint_meeting(tmp.path(), Default::default());
        m.chunk = 60 * S;
        write_samples(tmp.path(), id, "mic.wav", &[hum(100.3), talk(1.0), hum(10.0)].concat());
        m.transcribe(id, &Ears::default(), &Voiced(Err("x".into())), &Transcriber::Local(None), true, &mut |_| {}).unwrap();
        let rows: Vec<(i64, i64)> = m.db.lock().unwrap().prepare("SELECT start_ms, end_ms FROM segment").unwrap().query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
        assert_eq!(rows, [(100_100, 100_200)]);
    }

    // AC9
    #[test]
    fn a_piece_longer_than_the_chunk_length_is_cut_as_before() {
        let tmp = tempfile::tempdir().unwrap();
        let (m, id, e, bodies) = endpoint_meeting(tmp.path(), Default::default());
        let mic = [hum(5.0), talk(5.0), hum(5.0)].concat();
        write_samples(tmp.path(), id, "mic.wav", &mic);
        m.transcribe(id, &Ears::default(), &Voiced(Err("x".into())), &e, true, &mut |_| {}).unwrap();
        let mut sent: Vec<usize> = bodies.lock().unwrap().iter().map(|b| uploaded(b).len()).collect();
        let mut want: Vec<usize> = cuts(&mic[at(4.7)..at(10.3)], 2 * S).iter().map(|(a, b)| b - a).collect();
        sent.sort();
        want.sort();
        assert_eq!(sent, want);
        assert!(sent.iter().all(|n| *n <= 2 * S) && sent.len() > 2);
    }

    // AC10
    #[test]
    fn a_meeting_with_no_speech_sends_nothing_and_is_done_without_lines() {
        let tmp = tempfile::tempdir().unwrap();
        let (m, id, e, bodies) = endpoint_meeting(tmp.path(), Default::default());
        write_samples(tmp.path(), id, "mic.wav", &hum(20.0));
        write_samples(tmp.path(), id, "them.wav", &hum(20.0));
        let ears = Ears::default();
        m.transcribe(id, &ears, &Voiced(Err("x".into())), &e, true, &mut |_| {}).unwrap();
        assert!(bodies.lock().unwrap().is_empty() && ears.heard() == 0);
        assert_eq!((state(&m, id), said(&m, id).len()), (("done".into(), None), 0));
    }

    // AC12, AC28
    #[test]
    fn a_retry_sends_only_the_failed_chunk_and_sent_ms_counts_kept_chunks_but_not_local_ones() {
        let tmp = tempfile::tempdir().unwrap();
        let broken = Arc::new(std::sync::atomic::AtomicBool::new(true));
        let (mut m, id, e, bodies) = endpoint_meeting(tmp.path(), broken.clone());
        m.chunk = 60 * S;
        // Me: 19.4 s of speech (20 s padded), and speech in a muted stretch (local). Them: 39.4 s of MARK (40 s), failing first.
        let mic = [hum(1.0), talk(19.4), hum(12.0), talk(2.0), hum(55.6)].concat();
        write_samples(tmp.path(), id, "mic.wav", &mic);
        write_samples(tmp.path(), id, "them.wav", &[hum(1.0), vec![MARK; at(39.4)], hum(49.6)].concat());
        muted_between(&m, id, 32_000, 35_000, 90_000);
        let ears = Ears::default();
        let err = m.transcribe(id, &ears, &Voiced(Err("x".into())), &e, true, &mut |_| {}).unwrap_err();
        assert!(err.starts_with("Transcription incomplete (1 of 2)"), "{err}");
        let n = bodies.lock().unwrap().len();
        broken.store(false, std::sync::atomic::Ordering::SeqCst);
        m.transcribe(id, &ears, &Voiced(Err("x".into())), &e, true, &mut |_| {}).unwrap();
        assert_eq!(bodies.lock().unwrap().len(), n + 1, "only the failed chunk went again");
        assert!(has_mark(bodies.lock().unwrap().last().unwrap()));
        assert_eq!(stt_of(&m, id)["sent_ms"], 60_000);
    }

    // AC13
    #[test]
    fn an_old_endpoint_json_at_other_positions_loads_and_the_new_pieces_are_sent() {
        let tmp = tempfile::tempdir().unwrap();
        let (m, id, e, bodies) = endpoint_meeting(tmp.path(), Default::default());
        write_samples(tmp.path(), id, "mic.wav", &[hum(3.0), talk(1.0), hum(3.0)].concat());
        let old = r#"{"provider":"Cloud","model":"whisper","off":false,"chunks":[{"who":"Me","from":0,"to":32000,"said":[[0.1,0.2,"old"]],"cost":{"kind":"usd","usd":0.001}}]}"#;
        std::fs::write(tmp.path().join(format!("meetings/{id}/endpoint.json")), old).unwrap();
        m.transcribe(id, &Ears::default(), &Voiced(Err("x".into())), &e, true, &mut |_| {}).unwrap();
        assert_eq!(sent_len(&bodies), at(1.6));
        assert_eq!(state(&m, id), ("done".into(), None));
        assert!(said(&m, id).iter().all(|l| l.2 != "old"));
    }

    #[test]
    fn kept_endpoint_answers_older_than_the_meeting_are_not_used() {
        // AC72 (#494): a deleted meeting's endpoint.json that couldn't be removed, in the folder of a new meeting with its id.
        let tmp = tempfile::tempdir().unwrap();
        let (m, id, e, bodies) = endpoint_meeting(tmp.path(), Default::default());
        write_samples(tmp.path(), id, "mic.wav", &[hum(3.0), talk(1.0), hum(3.0)].concat());
        m.transcribe(id, &Ears::default(), &Voiced(Err("x".into())), &e, true, &mut |_| {}).unwrap();
        let sent = bodies.lock().unwrap().len();
        m.transcribe(id, &Ears::default(), &Voiced(Err("x".into())), &e, true, &mut |_| {}).unwrap();
        assert_eq!(bodies.lock().unwrap().len(), sent, "the meeting's own answers are kept");
        let kept = tmp.path().join(format!("meetings/{id}/endpoint.json"));
        std::fs::File::options().write(true).open(&kept).unwrap().set_modified(std::time::SystemTime::now() - Duration::from_secs(3600)).unwrap();
        m.db.lock().unwrap().execute("UPDATE meeting SET started = ?1 WHERE id = ?2", (crate::now_ms(), id)).unwrap();
        m.transcribe(id, &Ears::default(), &Voiced(Err("x".into())), &e, true, &mut |_| {}).unwrap();
        assert_eq!(bodies.lock().unwrap().len(), 2 * sent, "an older meeting's answers are sent again");
    }

    #[test]
    fn playback_ignores_a_play_file_older_than_the_meeting() {
        // AC78 (C68, Q31): a deleted meeting's play.wav left in the folder of a new meeting with its id.
        let tmp = tempfile::tempdir().unwrap();
        let m = meetings(tmp.path(), Fake(0));
        m.db.lock().unwrap().execute("INSERT INTO meeting(started, state) VALUES (?1, 'done')", [crate::now_ms()]).unwrap();
        let folder = tmp.path().join("meetings/1");
        std::fs::create_dir_all(&folder).unwrap();
        let n = RATE as usize;
        std::fs::write(folder.join("mic.wav"), wav_bytes(&vec![1000; n])).unwrap();
        std::fs::write(folder.join("them.wav"), wav_bytes(&vec![10; n])).unwrap();
        let old = wav_bytes(&[7; 10]);
        std::fs::write(folder.join("play.wav"), &old).unwrap();
        std::fs::File::options().write(true).open(folder.join("play.wav")).unwrap().set_modified(std::time::SystemTime::now() - Duration::from_secs(3600)).unwrap();
        let play = m.audio(1).unwrap();
        assert_ne!(std::fs::read(&play).unwrap(), old, "the old meeting's audio isn't played");
        assert_eq!(samples(play).len(), n, "the new meeting's own");
    }

    #[test]
    fn a_leftover_track_that_cant_be_cleared_fails_the_start_and_says_why() {
        // AC72 (C68, Q31): a deleted meeting's mic.wav that can't be removed, in the folder of a new meeting with its id.
        let tmp = tempfile::tempdir().unwrap();
        let m = meetings(tmp.path(), Fake(RATE as usize));
        let folder = tmp.path().join("meetings/1");
        std::fs::create_dir_all(&folder).unwrap();
        let mic = folder.join("mic.wav");
        std::fs::write(&mic, "old").unwrap();
        let lock = |on: bool| assert!(std::process::Command::new("chflags").arg(if on { "uchg" } else { "nouchg" }).arg(&mic).status().unwrap().success());
        lock(true);
        let started = m.start(1_000);
        lock(false);
        assert_eq!(started, Err("Couldn't start the recording: an older meeting's file is in the way".into()));
        assert_eq!(m.running(), None);
        assert_eq!(m.db.lock().unwrap().query_row("SELECT count(*) FROM meeting", [], |r| r.get::<_, i64>(0)).unwrap(), 0, "no meeting is left half started");
    }

    #[test]
    fn a_failure_that_starts_with_the_unread_pick_marker_is_an_unread_pick_whatever_follows() {
        // C58, C59: rows already stored keep their state when the words after the marker change.
        let tmp = tempfile::tempdir().unwrap();
        let m = meetings(tmp.path(), Fake(0));
        let db = m.db.lock().unwrap();
        for failure in ["Myna couldn't read your pick for this meeting. Older words. (EOF)", "Couldn't read the meeting: disk I/O error"] {
            db.execute("INSERT INTO meeting(started, state, failure) VALUES (0, 'failed', ?1)", [failure]).unwrap();
        }
        let unread: Vec<i64> = list(&db).unwrap().iter().filter(|r| r.unread_pick).map(|r| r.id).collect();
        assert_eq!(unread, [1]);
    }

    /// The chunks the build before #463 made of a track: 2 s cuts, the all-quiet ones skipped.
    fn old_chunks(track: &[i16]) -> Vec<Vec<i16>> {
        cuts(track, 2 * S).into_iter().map(|(a, b)| track[a..b].to_vec()).filter(|c| !c.iter().all(|s| s.abs() < QUIET)).collect()
    }

    // AC15, AC18, AC19
    #[test]
    fn a_check_that_cant_run_sends_what_the_old_build_sent_and_says_so_until_it_runs() {
        let tmp = tempfile::tempdir().unwrap();
        let (m, id, e, bodies) = endpoint_meeting(tmp.path(), Default::default());
        let mic = [hum(3.0), talk(1.0), wave(false, 3.0), hum(2.0)].concat();
        write_samples(tmp.path(), id, "mic.wav", &mic);
        m.transcribe(id, &Ears::failing(|_| true), &Voiced(Err("x".into())), &e, false, &mut |_| {}).unwrap();
        let mut sent: Vec<Vec<i16>> = bodies.lock().unwrap().iter().map(|b| uploaded(b)).collect();
        let mut want = old_chunks(&mic);
        sent.sort();
        want.sort();
        assert_eq!(sent, want);
        assert_eq!(state(&m, id), ("done".into(), None));
        assert!(note(&m, id).unwrap_or_default().contains("Silence wasn't skipped: no model"), "{:?}", note(&m, id));
        m.transcribe(id, &Ears::default(), &Voiced(Err("x".into())), &e, false, &mut |_| {}).unwrap();
        assert!(!note(&m, id).unwrap_or_default().contains("Silence wasn't skipped"), "{:?}", note(&m, id));
    }

    // AC16
    #[test]
    fn a_check_that_cant_run_gives_the_local_model_what_it_got_before() {
        let tmp = tempfile::tempdir().unwrap();
        let (m, id, _, _) = endpoint_meeting(tmp.path(), Default::default());
        let mic = [hum(3.0), talk(1.0), wave(false, 3.0), hum(2.0)].concat();
        write_samples(tmp.path(), id, "mic.wav", &mic);
        let ears = Ears::failing(|_| true);
        m.transcribe(id, &ears, &Voiced(Err("x".into())), &Transcriber::Local(None), true, &mut |_| {}).unwrap();
        assert_eq!(*ears.said.0.lock().unwrap(), old_chunks(&mic).iter().map(Vec::len).collect::<Vec<_>>());
        assert!(note(&m, id).unwrap_or_default().contains("Silence wasn't skipped: no model"));
    }

    // AC17 (the note once), AC20
    #[test]
    fn the_silence_note_is_there_once_and_joins_a_voices_note() {
        let tmp = tempfile::tempdir().unwrap();
        let (m, id, e, _) = endpoint_meeting(tmp.path(), Default::default());
        write_samples(tmp.path(), id, "mic.wav", &[hum(3.0), talk(1.0), hum(6.0)].concat());
        write_samples(tmp.path(), id, "them.wav", &[hum(3.0), talk(1.0), hum(6.0)].concat());
        m.transcribe(id, &Ears::failing(|n| n == 1), &Voiced(Err("x".into())), &e, true, &mut |_| {}).unwrap();
        let note = note(&m, id).unwrap();
        assert_eq!(note.matches("Silence wasn't skipped:").count(), 1, "{note}");
        assert_eq!(note, "Couldn't tell voices apart: x · Silence wasn't skipped: no model");
    }

    // AC35
    #[test]
    fn a_lone_click_is_not_sent_and_a_short_word_is() {
        let tmp = tempfile::tempdir().unwrap();
        let (m, id, e, bodies) = endpoint_meeting(tmp.path(), Default::default());
        write_samples(tmp.path(), id, "mic.wav", &[hum(2.0), talk(0.2), hum(10.0), talk(0.4), hum(3.0)].concat());
        m.transcribe(id, &Ears::default(), &Voiced(Err("x".into())), &e, true, &mut |_| {}).unwrap();
        let n = bodies.lock().unwrap().len();
        assert_eq!((n, sent_len(&bodies)), (1, at(1.0)));
    }

    // AC36
    #[test]
    fn a_lone_click_is_not_transcribed_locally_either() {
        let tmp = tempfile::tempdir().unwrap();
        let (m, id, _, _) = endpoint_meeting(tmp.path(), Default::default());
        write_samples(tmp.path(), id, "mic.wav", &[hum(2.0), talk(0.2), hum(10.0), talk(0.4), hum(3.0)].concat());
        let ears = Ears::default();
        m.transcribe(id, &ears, &Voiced(Err("x".into())), &Transcriber::Local(None), true, &mut |_| {}).unwrap();
        assert_eq!(ears.heard(), at(1.0));
    }

    // AC37
    #[test]
    fn half_a_second_whose_check_failed_is_all_transcribed() {
        let tmp = tempfile::tempdir().unwrap();
        let (m, id, _, _) = endpoint_meeting(tmp.path(), Default::default());
        write_samples(tmp.path(), id, "mic.wav", &hum(0.5));
        let ears = Ears::failing(|_| true);
        m.transcribe(id, &ears, &Voiced(Err("x".into())), &Transcriber::Local(None), true, &mut |_| {}).unwrap();
        assert_eq!(ears.heard(), at(0.5));
    }

    /// Two windows of 10 s with speech in the middle of each.
    fn two_windows(m: &mut Meetings, tmp: &std::path::Path, id: i64) {
        m.chunk = 10 * S;
        write_samples(tmp, id, "mic.wav", &[hum(4.0), talk(2.0), hum(8.0), talk(2.0), hum(4.0)].concat());
    }

    // AC38, AC42
    #[test]
    fn the_local_model_gets_a_windows_speech_before_the_next_window_is_checked_and_progress_moves_on() {
        let tmp = tempfile::tempdir().unwrap();
        let (mut m, id, _, _) = endpoint_meeting(tmp.path(), Default::default());
        two_windows(&mut m, tmp.path(), id);
        let ears = Ears::default();
        let mut seen = vec![];
        m.transcribe(id, &ears, &Voiced(Err("x".into())), &Transcriber::Local(None), true, &mut |p| {
            seen.push(p);
            if p > 0.0 {
                ears.log.lock().unwrap().push("progress");
            }
        }).unwrap();
        let log = ears.log.lock().unwrap().clone();
        assert_eq!(log.iter().filter(|e| **e != "progress").copied().collect::<Vec<_>>(), ["check", "transcribe", "check", "transcribe"]);
        let first_progress = log.iter().position(|e| *e == "progress").expect("progress above 0");
        assert!(first_progress < log.iter().rposition(|e| *e == "check").expect("a check"), "{log:?}");
        assert!(seen.windows(2).all(|w| w[0] <= w[1]) && seen.iter().all(|p| (0.0..1.0).contains(p)), "{seen:?}");
    }

    /// A hook for `Ears` that, on window `n`, waits (5 s at most) for the Endpoint to get a chunk, and says whether it did.
    fn wait_for_upload(n: usize, bodies: &Bodies, arrived: &Arc<std::sync::atomic::AtomicBool>) -> Box<dyn Fn(usize) + Send + Sync> {
        let (bodies, arrived) = (bodies.clone(), arrived.clone());
        Box::new(move |k| {
            if k != n {
                return;
            }
            let t = Instant::now();
            while t.elapsed() < Duration::from_secs(5) {
                if !bodies.lock().unwrap().is_empty() {
                    arrived.store(true, std::sync::atomic::Ordering::SeqCst);
                    return;
                }
                std::thread::sleep(Duration::from_millis(10));
            }
        })
    }

    // AC39
    #[test]
    fn a_windows_chunk_is_uploaded_while_the_next_window_is_checked() {
        let tmp = tempfile::tempdir().unwrap();
        let (mut m, id, e, bodies) = endpoint_meeting(tmp.path(), Default::default());
        two_windows(&mut m, tmp.path(), id);
        let arrived = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let ears = Ears { hook: Some(wait_for_upload(1, &bodies, &arrived)), ..Default::default() };
        m.transcribe(id, &ears, &Voiced(Err("x".into())), &e, true, &mut |_| {}).unwrap();
        assert!(arrived.load(std::sync::atomic::Ordering::SeqCst), "the first window's chunk waited for the second window");
        assert_eq!(state(&m, id), ("done".into(), None));
    }

    // AC40
    #[test]
    fn one_long_piece_gives_up_its_full_chunks_before_it_ends() {
        let tmp = tempfile::tempdir().unwrap();
        let (m, id, e, bodies) = endpoint_meeting(tmp.path(), Default::default());
        let mic = talk(6.0);
        write_samples(tmp.path(), id, "mic.wav", &mic);
        let arrived = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let ears = Ears { hook: Some(wait_for_upload(2, &bodies, &arrived)), ..Default::default() };
        m.transcribe(id, &ears, &Voiced(Err("x".into())), &e, true, &mut |_| {}).unwrap();
        assert!(arrived.load(std::sync::atomic::Ordering::SeqCst));
        let mut sent: Vec<Vec<i16>> = bodies.lock().unwrap().iter().map(|b| uploaded(b)).collect();
        let mut want: Vec<Vec<i16>> = cuts(&mic, 2 * S).into_iter().map(|(a, b)| mic[a..b].to_vec()).collect();
        sent.sort();
        want.sort();
        assert_eq!(sent, want);
    }

    // AC41
    #[test]
    fn an_error_of_the_local_model_keeps_what_was_uploaded_for_the_retry() {
        let tmp = tempfile::tempdir().unwrap();
        let (mut m, id, e, bodies) = endpoint_meeting(tmp.path(), Default::default());
        m.chunk = 10 * S;
        // Speech at 2 to 4 s goes up; MARK speech at 14 to 16 s is in the stretch muted 13 to 17 s (12 to 18 s private).
        write_samples(tmp.path(), id, "mic.wav", &[hum(2.0), talk(2.0), hum(10.0), vec![MARK; 2 * S], hum(4.0)].concat());
        muted_between(&m, id, 13_000, 17_000, 20_000);
        let ears = Ears { said: Count(Default::default(), Some(1)), ..Default::default() };
        let err = m.transcribe(id, &ears, &Voiced(Err("x".into())), &e, true, &mut |_| {}).unwrap_err();
        assert_eq!((err.as_str(), state(&m, id).0.as_str()), ("The model fell over.", "failed"));
        let kept: serde_json::Value = serde_json::from_slice(&std::fs::read(tmp.path().join(format!("meetings/{id}/endpoint.json"))).unwrap()).unwrap();
        assert_eq!(kept["chunks"].as_array().map(Vec::len), Some(1));
        assert_eq!(bodies.lock().unwrap().len(), 1);
        m.transcribe(id, &Ears::default(), &Voiced(Err("x".into())), &e, true, &mut |_| {}).unwrap();
        assert_eq!(bodies.lock().unwrap().len(), 1, "the uploaded chunk was not sent again");
        assert_eq!(state(&m, id), ("done".into(), None));
    }

    /// An Endpoint that takes up to 3 uploads in flight at once and answers them last first.
    fn reversed_endpoint() -> String {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", l.local_addr().unwrap());
        let (tx, rx) = channel::<(std::net::TcpStream, Vec<u8>)>();
        std::thread::spawn(move || {
            for mut s in l.incoming().flatten() {
                let (_, body) = crate::ai::tests::request(&mut s);
                let _ = tx.send((s, body));
            }
        });
        std::thread::spawn(move || {
            use std::io::Write;
            while let Ok(first) = rx.recv() {
                let mut batch = vec![first];
                while batch.len() < PARALLEL && let Ok(next) = rx.recv_timeout(Duration::from_millis(300)) {
                    batch.push(next);
                }
                for (mut s, body) in batch.into_iter().rev() {
                    let out = answer(&body);
                    let _ = write!(s, "HTTP/1.1 200 X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{out}", out.len());
                    drop(s);
                    std::thread::sleep(Duration::from_millis(50));
                }
            }
        });
        base
    }

    // AC47
    #[test]
    fn uploads_that_end_out_of_order_give_the_same_transcript() {
        let write = |tmp: &std::path::Path, id: i64| {
            write_samples(tmp, id, "mic.wav", &[hum(0.5), talk(1.0), hum(5.0), talk(1.2), hum(4.3)].concat());
            write_samples(tmp, id, "them.wav", &[hum(0.5), vec![THEM; at(1.4)], hum(5.0), vec![THEM; at(1.3)], hum(3.8)].concat());
        };
        let (a, b) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let (m1, id1, e1, _) = endpoint_meeting(a.path(), Default::default());
        write(a.path(), id1);
        m1.transcribe(id1, &Ears::default(), &Voiced(Err("x".into())), &e1, true, &mut |_| {}).unwrap();
        let (m2, id2, e2) = endpoint_at(b.path(), &reversed_endpoint());
        write(b.path(), id2);
        m2.transcribe(id2, &Ears::default(), &Voiced(Err("x".into())), &e2, true, &mut |_| {}).unwrap();
        let lines = |m: &Meetings, id| -> Vec<(i64, i64, String, String)> {
            let db = m.db.lock().unwrap();
            let mut q = db.prepare("SELECT start_ms, end_ms, speaker, text FROM segment WHERE meeting = ?1 ORDER BY id").unwrap();
            q.query_map([id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))).unwrap().map(Result::unwrap).collect()
        };
        assert_eq!(lines(&m1, id1).len(), 4);
        assert_eq!(lines(&m2, id2), lines(&m1, id1));
        assert_eq!(lines(&m1, id1)[0].2, "Me", "Me and Them start together; Me's chunk was made first");
    }

    // trial-1 C3, trial-2 C8/C11: the one read gives each meeting its own lines, in start order, left out by its own
    // call page's switch. Ids run against start order, and the two meetings' switches differ.
    #[test]
    fn every_meetings_lines_in_one_read_are_each_meetings_lines() {
        let tmp = tempfile::tempdir().unwrap();
        let db = crate::storage::open(tmp.path()).unwrap();
        db.execute_batch(
            "INSERT INTO meeting(id, started, state) VALUES (1, 1, 'done'), (2, 2, 'done');
             INSERT INTO mute_event(meeting, at_ms, state, source) VALUES (1, 0, 'muted', 'teams'), (2, 0, 'muted', 'meet');
             INSERT INTO segment(id, meeting, start_ms, end_ms, speaker, text, mute) VALUES
               (10, 1, 3000, 0, 'Me', 'teams secret', 'muted'), (11, 1, 1000, 0, 'Them', 'hello', NULL),
               (12, 2, 2000, 0, 'Me', 'meet secret', 'muted'), (13, 2, 500, 0, 'Them', 'hi', NULL);",
        )
        .unwrap();
        set(&db, &Notes { keep_teams: true, keep_meet: false, ..get(&db).unwrap() }).unwrap();
        let all = lines_by_meeting(&db).unwrap();
        for id in [1, 2] {
            assert_eq!(all[&id], lines(&db, id).unwrap(), "#{id}");
        }
        assert_eq!(all[&1].iter().map(|l| (l.id, l.hidden)).collect::<Vec<_>>(), [(11, false), (10, false)], "Teams keeps muted lines");
        assert_eq!(all[&2].iter().map(|l| (l.id, l.hidden)).collect::<Vec<_>>(), [(13, false), (12, true)], "Meet leaves them out");
    }
}
