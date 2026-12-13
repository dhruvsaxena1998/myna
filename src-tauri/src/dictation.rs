//! Dictation: record the mic while the hotkey is held, turn it into text, paste it into the focused app.

use crate::runtime::{Transcriber, RATE};
use rubato::audioadapter_buffers::direct::InterleavedSlice;
use rubato::{Fft, FixedSync, Indexing, Resampler, WindowFunction};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};

/// A mic recording in progress, on its own thread (a cpal stream can't move between threads).
pub struct Recording {
    stop: Sender<()>,
    done: Receiver<Result<(), String>>,
    /// Loudness of the latest mic buffer, 0 to 1, as f32 bits.
    level: Arc<AtomicU32>,
    /// What the mic delivered, up to the tail cut (#483).
    samples: Arc<Samples>,
    /// The mic thread's message, when `new_audio` took it before `finish` (#518).
    mic: Mutex<Option<Result<(), String>>>,
}

pub fn record() -> Recording {
    let (stop, stop_rx) = channel();
    let (done_tx, done) = channel();
    let level = Arc::new(AtomicU32::new(0));
    let lv = level.clone();
    let samples = Arc::new(Samples::new());
    let store = samples.clone();
    std::thread::spawn(move || {
        let run = || {
            let dev = cpal::default_host().default_input_device().ok_or("No microphone found.")?;
            let cfg = dev.default_input_config().map_err(|e| format!("Couldn't open the microphone: {e}"))?;
            // shortcut: f32 only, which is what Core Audio gives; convert other formats if a mic ever reports one.
            if cfg.sample_format() != cpal::SampleFormat::F32 {
                return Err(format!("The microphone gives {} samples, which Myna can't read yet.", cfg.sample_format()));
            }
            store.set_format(cfg.sample_rate(), cfg.channels());
            let b = store.clone();
            let stream = dev
                .build_input_stream(
                    cfg.config(),
                    move |data: &[f32], _: &_| {
                        lv.store(loudness(data).to_bits(), Ordering::Relaxed);
                        b.keep(data);
                    },
                    |e| eprintln!("microphone: {e}"),
                    None,
                )
                .map_err(|e| format!("Couldn't open the microphone: {e}"))?;
            stream.play().map_err(|e| format!("Couldn't start the microphone: {e}"))?;
            let _ = stop_rx.recv(); // a message, or the Recording dropped
            drop(stream);
            Ok(())
        };
        let _ = done_tx.send(run());
    });
    Recording { stop, done, level, samples, mic: Mutex::new(None) }
}

/// The mic's raw samples, shared by the cpal callback and the recording, and the tail cut that ends them (#483).
pub(crate) struct Samples {
    /// Interleaved samples as the mic delivered them.
    buf: Mutex<Vec<f32>>,
    /// The stream's rate and channels; 0 until it opens.
    rate: AtomicU32,
    channels: AtomicU32,
    /// The frames the clip keeps: all until the cut sets it.
    limit: AtomicUsize,
    /// What `new_audio` gave so far (#518).
    stream: Mutex<Stream>,
}

/// The audio `new_audio` gave: the raw frames it took, its resampler and its 16 kHz output (#518).
#[derive(Default)]
struct Stream {
    taken: usize,
    resampler: Option<To16k>,
    given: Vec<f32>,
}

impl Samples {
    pub(crate) fn new() -> Self {
        Samples { buf: Mutex::new(Vec::new()), rate: AtomicU32::new(0), channels: AtomicU32::new(0), limit: AtomicUsize::new(usize::MAX), stream: Mutex::new(Stream::default()) }
    }

    /// The stream's format, known only once it opens on the cpal thread.
    pub(crate) fn set_format(&self, rate: u32, channels: u16) {
        self.channels.store(u32::from(channels.max(1)), Ordering::SeqCst);
        self.rate.store(rate, Ordering::SeqCst);
    }

    fn format(&self) -> (u32, usize) {
        (self.rate.load(Ordering::SeqCst), self.channels.load(Ordering::SeqCst).max(1) as usize)
    }

    /// The callback's append: keeps `data` (interleaved) unless it comes after the cut.
    pub(crate) fn keep(&self, data: &[f32]) {
        let ch = self.format().1;
        let mut buf = self.buf.lock().unwrap();
        let room = self.limit.load(Ordering::SeqCst).saturating_sub(buf.len() / ch).saturating_mul(ch);
        buf.extend_from_slice(&data[..data.len().min(room)]);
    }

    /// Ends the clip here: no sample delivered after this is kept. Calling it again changes nothing.
    pub(crate) fn cut(&self) {
        let ch = self.format().1;
        let buf = self.buf.lock().unwrap(); // the callback can't append between the count and the limit
        self.limit.fetch_min(buf.len() / ch, Ordering::SeqCst);
    }

    /// The 16 kHz samples delivered so far.
    pub(crate) fn heard(&self) -> usize {
        let (rate, ch) = self.format();
        let frames = self.buf.lock().unwrap().len() / ch;
        if rate == 0 { 0 } else { frames * RATE as usize / rate as usize }
    }

    /// The last `samples` of the audio so far as 16 kHz mono, and the 16 kHz position where it ends. Only that
    /// slice is resampled, and the position is read with the copy, so a later buffer can't move it (Q28).
    pub(crate) fn latest(&self, samples: usize) -> (Vec<f32>, usize) {
        let (rate, ch) = self.format();
        if rate == 0 {
            return (vec![], 0);
        }
        let buf = self.buf.lock().unwrap();
        let frames = buf.len() / ch;
        let want = (samples * rate as usize).div_ceil(RATE as usize).min(frames);
        let copy = buf[(frames - want) * ch..frames * ch].to_vec();
        drop(buf);
        (to_16k_mono(&copy, rate, ch as u16), frames * RATE as usize / rate as usize)
    }

    /// The new 16 kHz mono audio since the last call, resampled on the caller's thread (#518).
    pub(crate) fn new_audio(&self) -> Vec<f32> {
        let (rate, ch) = self.format();
        if rate == 0 {
            return vec![];
        }
        let mut stream = self.stream.lock().unwrap();
        let buf = self.buf.lock().unwrap();
        let end = (buf.len() / ch).min(self.limit.load(Ordering::SeqCst)).max(stream.taken);
        let copy = buf.get(stream.taken * ch..end * ch).map(<[f32]>::to_vec).unwrap_or_default();
        drop(buf);
        stream.taken = end;
        let out = stream.resampler.get_or_insert_with(|| To16k::new(rate, ch as u16)).push(&copy);
        stream.given.extend_from_slice(&out);
        out
    }

    /// The clip up to the cut, as 16 kHz mono: what `finish` returns. It empties the store.
    pub(crate) fn clip(&self) -> Vec<f32> {
        let (rate, ch) = self.format();
        let mut raw = std::mem::take(&mut *self.buf.lock().unwrap());
        // The cut is the one point where the clip ends (Q31).
        let limit = self.limit.load(Ordering::SeqCst);
        raw.truncate(limit.saturating_mul(ch).min(raw.len()));
        if rate == 0 {
            return vec![];
        }
        let mut stream = self.stream.lock().unwrap();
        let Some(mut resampler) = stream.resampler.take() else { return to_16k_mono(&raw, rate, ch as u16) };
        // What `new_audio` gave, then the rest through the same resampler (#518).
        let mut out = std::mem::take(&mut stream.given);
        if limit < stream.taken {
            out.truncate(limit * RATE as usize / rate as usize);
            return out;
        }
        out.extend(resampler.push(raw.get(stream.taken * ch..).unwrap_or_default()));
        out.extend(resampler.finish());
        out
    }
}

/// How loud `samples` are, 0 (quieter than -55 dBFS) to 1 (-10 dBFS and up), for the pill's level bars.
pub fn loudness(samples: &[f32]) -> f32 {
    let rms = (samples.iter().map(|s| s * s).sum::<f32>() / samples.len().max(1) as f32).sqrt();
    ((20.0 * rms.max(1e-9).log10() + 55.0) / 45.0).clamp(0.0, 1.0)
}

impl Recording {
    /// A recording over a mic thread that stops on `stop` and says how it ended on `done` (#518).
    #[cfg(test)]
    pub(crate) fn from_parts(stop: Sender<()>, done: Receiver<Result<(), String>>, samples: Arc<Samples>) -> Self {
        Recording { stop, done, level: Arc::new(AtomicU32::new(0)), samples, mic: Mutex::new(None) }
    }

    /// The new 16 kHz mono audio since the last call, resampled on the caller's thread. Err once the mic's thread has
    /// ended with an error (#518).
    pub fn new_audio(&self) -> Result<Vec<f32>, String> {
        // Before `finish`, a message from the mic's thread is always its error: it sends only after `stop` or a
        // failed start (A16). Kept, so `finish` reads it too.
        let mut mic = self.mic.lock().unwrap();
        if mic.is_none() {
            *mic = self.done.try_recv().ok();
        }
        if let Some(Err(e)) = &*mic {
            return Err(e.clone());
        }
        drop(mic);
        Ok(self.samples.new_audio())
    }

    /// The mic's current loudness, 0 to 1.
    pub fn level(&self) -> f32 {
        f32::from_bits(self.level.load(Ordering::Relaxed))
    }

    /// Stops the mic and returns what it heard as 16 kHz mono, up to the tail cut.
    pub fn finish(self) -> Result<Vec<f32>, String> {
        let _ = self.stop.send(());
        let kept = self.mic.lock().unwrap().take();
        kept.map_or_else(|| self.done.recv(), Ok).map_err(|_| "The microphone stopped unexpectedly.")??;
        Ok(self.samples.clip())
    }

    /// The 16 kHz samples the mic has delivered so far (#483).
    pub fn heard(&self) -> usize {
        self.samples.heard()
    }

    /// The last `samples` of the audio so far as 16 kHz mono, and the 16 kHz position where it ends (#483).
    pub fn latest(&self, samples: usize) -> (Vec<f32>, usize) {
        self.samples.latest(samples)
    }

    /// A handle that ends the clip where the mic is when it's called: the tail cut (#483).
    pub fn cut(&self) -> impl Fn() + Send + Sync + 'static {
        let samples = self.samples.clone();
        move || samples.cut()
    }
}

/// Downmixes interleaved audio and resamples it to the 16 kHz the models take, all at once.
pub fn to_16k_mono(input: &[f32], rate: u32, channels: u16) -> Vec<f32> {
    let mut r = To16k::new(rate, channels);
    let mut out = r.push(input);
    out.extend(r.finish());
    out
}

/// A stream downmixed and resampled to 16 kHz mono through a proper low-pass (rubato's FFT resampler, as Hex does).
/// Averaging every 3 samples, as Myna did, let 9–12 kHz fold back as hiss and dulled "s" and "f".
/// One per stream: it carries state from chunk to chunk, and its delay is trimmed so the output lines up with the input.
pub struct To16k {
    rate: u32,
    /// The rate out: 16 kHz for speech-to-text, or 48 kHz for a meeting's listening copy.
    to: u32,
    channels: usize,
    fft: Option<Fft<f32>>,
    input: Vec<f32>,
    delay: usize,
    seen: usize,
    made: usize,
}

const CHUNK: usize = 1024;

impl To16k {
    pub fn new(rate: u32, channels: u16) -> Self {
        Self::to(rate, channels, RATE)
    }

    /// The same, out at `to` Hz.
    pub fn to(rate: u32, channels: u16, to: u32) -> Self {
        let fft = (rate != to)
            .then(|| Fft::new_custom(rate as usize, to as usize, CHUNK, 1, 1, WindowFunction::BlackmanHarris2, FixedSync::Input).ok())
            .flatten();
        let delay = fft.as_ref().map_or(0, |f| f.output_delay());
        To16k { rate, to, channels: channels.max(1) as usize, fft, input: Vec::with_capacity(CHUNK), delay, seen: 0, made: 0 }
    }

    /// More interleaved samples in; what's ready comes out (a little lags until `finish`).
    pub fn push(&mut self, interleaved: &[f32]) -> Vec<f32> {
        let ch = self.channels;
        let mono = interleaved.chunks_exact(ch).map(|f| f.iter().sum::<f32>() / ch as f32);
        let Some(fft) = &mut self.fft else {
            if self.rate == self.to {
                let out: Vec<f32> = mono.collect();
                self.made += out.len();
                return out;
            }
            // shortcut: a rate rubato refused (none seen) falls back to averaging; it's never been hit.
            let m: Vec<f32> = mono.collect();
            let step = self.rate as f64 / self.to as f64;
            return (0..(m.len() as f64 / step) as usize)
                .map(|i| {
                    let a = (i as f64 * step) as usize;
                    let b = (((i + 1) as f64 * step) as usize).clamp(a + 1, m.len());
                    m[a..b].iter().sum::<f32>() / (b - a) as f32
                })
                .collect();
        };
        let mut out = vec![];
        for s in mono {
            self.seen += 1;
            self.input.push(s);
            if self.input.len() == CHUNK {
                out.extend(chunk(fft, &self.input, false));
                self.input.clear();
            }
        }
        self.trim(out)
    }

    /// The rest, flushed, so the whole output is `seen × to / rate` samples long.
    pub fn finish(mut self) -> Vec<f32> {
        let Some(mut fft) = self.fft.take() else { return vec![] };
        let want = self.seen * self.to as usize / self.rate as usize;
        let mut out = vec![];
        if !self.input.is_empty() {
            let rest = chunk(&mut fft, &self.input, true);
            out.extend(self.trim(rest));
        }
        for _ in 0..8 {
            if self.made >= want {
                break;
            }
            let tail = chunk(&mut fft, &[], true);
            out.extend(self.trim(tail));
        }
        out.truncate(out.len().saturating_sub(self.made.saturating_sub(want)));
        out
    }

    fn trim(&mut self, mut out: Vec<f32>) -> Vec<f32> {
        let n = self.delay.min(out.len());
        out.drain(..n);
        self.delay -= n;
        self.made += out.len();
        out
    }
}

fn chunk(fft: &mut Fft<f32>, samples: &[f32], partial: bool) -> Vec<f32> {
    let Ok(input) = InterleavedSlice::new(samples, 1, samples.len()) else { return vec![] };
    let indexing = partial.then(|| Indexing { partial_len: Some(samples.len()), ..Indexing::default() });
    fft.process(&input, indexing.as_ref()).map(|o| o.take_data()).unwrap_or_default()
}

/// The speech-to-text step's text for this 16 kHz mono audio: the model's segments joined into one line.
/// Rules cleanup runs on it next; an empty result after that means nothing was heard.
pub fn text(t: &mut dyn Transcriber, audio: &[f32]) -> Result<String, String> {
    let segs = t.transcribe(audio)?;
    let words: Vec<_> = segs.iter().map(|s| s.text.trim()).filter(|s| !s.is_empty()).collect();
    Ok(words.join(" "))
}

/// What `paste` fails with when Accessibility is off.
pub const NO_AX: &str = "Myna needs Accessibility to add your words.";

/// Adds `text` to the focused app: typed out key by key if `typed`, else pasted through the clipboard.
pub fn paste(text: &str, typed: bool) -> Result<(), String> {
    // Check first: without Accessibility the keystrokes go nowhere, and the user's clipboard must stay as it was.
    if !crate::permissions::ax() {
        return Err(NO_AX.into());
    }
    if typed { type_out(text) } else { via_clipboard(text) }
}

/// Copy again, from Voice typing history: `text` on the clipboard, in place of what was there.
pub fn copy(text: &str) {
    use objc2_app_kit::{NSPasteboard, NSPasteboardTypeString};
    let pb = NSPasteboard::generalPasteboard();
    pb.clearContents();
    pb.setString_forType(&objc2_foundation::NSString::from_str(text), unsafe { NSPasteboardTypeString });
}

/// Puts `text` on the clipboard, sends Cmd-V, then puts back whatever was on it.
fn via_clipboard(text: &str) -> Result<(), String> {
    use objc2::rc::Retained;
    use objc2::runtime::ProtocolObject;
    use objc2_app_kit::{NSPasteboard, NSPasteboardItem, NSPasteboardTypeString, NSPasteboardWriting};
    use objc2_foundation::{NSArray, NSString};

    let pb = NSPasteboard::generalPasteboard();
    // Copy every item in every type (text, images, files), not just text.
    let saved: Vec<Retained<ProtocolObject<dyn NSPasteboardWriting>>> = pb
        .pasteboardItems()
        .map(|items| {
            items
                .iter()
                .map(|item| {
                    let copy = NSPasteboardItem::new();
                    for t in item.types().iter() {
                        if let Some(d) = item.dataForType(&t) {
                            copy.setData_forType(&d, &t);
                        }
                    }
                    ProtocolObject::from_retained(copy)
                })
                .collect()
        })
        .unwrap_or_default();

    pb.clearContents();
    pb.setString_forType(&NSString::from_str(text), unsafe { NSPasteboardTypeString });
    let ours = pb.changeCount();
    cmd_v()?;
    // shortcut: a fixed wait for the app to read the clipboard; add a setting only if an app needs longer.
    std::thread::sleep(std::time::Duration::from_millis(300));
    if pb.changeCount() == ours {
        // Unless the user copied something meanwhile.
        pb.clearContents();
        if !saved.is_empty() {
            pb.writeObjects(&NSArray::from_retained_slice(&saved));
        }
    }
    Ok(())
}

fn cmd_v() -> Result<(), String> {
    use core_graphics::event::{CGEvent, CGEventFlags, CGEventTapLocation};
    use core_graphics::event_source::{CGEventSource, CGEventSourceStateID};
    // A private source, so modifiers still held from the hotkey (Option) don't join the Cmd-V.
    let src = CGEventSource::new(CGEventSourceStateID::Private).map_err(|_| "Couldn't send the paste keystroke.")?;
    // shortcut: key code 9 is V on QWERTY-shaped layouts; Dvorak users without "QWERTY ⌘" need the Type method.
    for down in [true, false] {
        let e = CGEvent::new_keyboard_event(src.clone(), 9, down).map_err(|_| "Couldn't send the paste keystroke.")?;
        e.set_flags(CGEventFlags::CGEventFlagCommand);
        e.post(CGEventTapLocation::HID);
    }
    Ok(())
}

/// One keystroke's worth of typing: up to `TYPE_UNITS` UTF-16 units of text, or the Return key.
#[derive(Debug, PartialEq)]
enum Key<'a> {
    Text(&'a str),
    Return,
}

/// A key event carries at most 20 UTF-16 units; an emoji is two, and never gets split.
const TYPE_UNITS: usize = 20;

fn keys(text: &str) -> Vec<Key<'_>> {
    let mut out = vec![];
    for (i, line) in text.split('\n').enumerate() {
        if i > 0 {
            out.push(Key::Return);
        }
        let (mut start, mut units) = (0, 0);
        for (at, c) in line.char_indices() {
            if units + c.len_utf16() > TYPE_UNITS {
                out.push(Key::Text(&line[start..at]));
                (start, units) = (at, 0);
            }
            units += c.len_utf16();
        }
        if start < line.len() {
            out.push(Key::Text(&line[start..]));
        }
    }
    out
}

/// Types `text` as keystrokes, for apps that block pasting.
fn type_out(text: &str) -> Result<(), String> {
    use core_graphics::event::{CGEvent, CGEventTapLocation};
    use core_graphics::event_source::{CGEventSource, CGEventSourceStateID};
    const FAIL: &str = "Couldn't type your words.";
    // A private source, so modifiers still held from the hotkey don't join the keys.
    let src = CGEventSource::new(CGEventSourceStateID::Private).map_err(|_| FAIL)?;
    for key in keys(text) {
        for down in [true, false] {
            // Return is key code 36; text rides on a blank key event as its Unicode string.
            let e = CGEvent::new_keyboard_event(src.clone(), if key == Key::Return { 36 } else { 0 }, down).map_err(|_| FAIL)?;
            if let Key::Text(t) = key {
                e.set_string(t);
            }
            e.post(CGEventTapLocation::HID);
        }
        // shortcut: a fixed pause so apps don't drop keys; long text takes a moment, speed it up if that's felt.
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::{Fake, Segment};

    // Job 483, AC16: what the mic delivers after the tail cut never reaches the clip.
    #[test]
    fn samples_after_the_cut_are_not_in_the_clip() {
        let store = Samples::new();
        store.set_format(48_000, 2);
        // Half a second of quiet in 10 ms stereo buffers, the cut, then a quarter second of loud sound.
        for _ in 0..50 {
            store.keep(&[0.0; 960]);
        }
        store.cut();
        for _ in 0..25 {
            store.keep(&[1.0; 960]);
        }
        let clip = store.clip();
        assert_eq!(clip.len(), 8_000, "half a second at 16 kHz");
        assert!(clip.iter().all(|s| s.abs() < 1e-6), "a sample from after the cut reached the clip");
    }

    // Job 483: the tail reads the latest audio and where it ends; neither moves past the cut.
    #[test]
    fn the_latest_audio_ends_where_the_mic_is_and_stops_at_the_cut() {
        let store = Samples::new();
        assert_eq!((store.heard(), store.latest(1_600)), (0, (vec![], 0)), "nothing until the stream opens");
        store.set_format(48_000, 2);
        for i in 0..50 {
            store.keep(&[if i < 40 { 0.0 } else { 0.5 }; 960]); // 0.4 s of quiet, then 0.1 s of sound
        }
        assert_eq!(store.heard(), 8_000);
        let (audio, end) = store.latest(1_600);
        assert_eq!((audio.len(), end), (1_600, 8_000), "the last 0.1 s, ending at 0.5 s");
        assert!(audio[100..1_500].iter().all(|s| (s - 0.5).abs() < 1e-3), "only the sound");
        store.cut();
        store.keep(&[0.5; 960]);
        assert_eq!((store.heard(), store.latest(1_600).1), (8_000, 8_000));
    }

    /// `secs` of interleaved audio at `rate` with `channels`: a tone and a hiss, so the resampler's filter has work.
    fn sound(rate: u32, channels: u16, secs: f64) -> Vec<f32> {
        let frames = (secs * rate as f64) as usize;
        let mut noise = 0x2545_F491u32;
        (0..frames)
            .flat_map(|i| {
                let t = i as f32 / rate as f32;
                (0..channels).map(move |c| (t * 440.0 * std::f32::consts::TAU).sin() * 0.3 + c as f32 * 0.05)
            })
            .map(|x| {
                noise ^= noise << 13;
                noise ^= noise >> 17;
                noise ^= noise << 5;
                x + (noise % 1000) as f32 / 1000.0 * 0.02
            })
            .collect()
    }

    /// `input` through a store in 10 ms buffers, with `new_audio` called every 0.5 s: what it gave, and the store.
    fn streamed(input: &[f32], rate: u32, channels: u16) -> (Vec<f32>, Samples) {
        let store = Samples::new();
        store.set_format(rate, channels);
        let buffer = rate as usize / 100 * channels as usize;
        let mut given = vec![];
        for (i, b) in input.chunks(buffer).enumerate() {
            store.keep(b);
            if (i + 1) % 50 == 0 {
                given.extend(store.new_audio());
            }
        }
        (given, store)
    }

    /// `clip` is `want` in length and within 1e-5 a sample, and starts with what the store gave.
    fn same_clip(given: &[f32], clip: &[f32], want: &[f32], case: &str) {
        assert!(!given.is_empty(), "{case}: given: new_audio gave audio");
        assert_eq!(clip.len(), want.len(), "{case}: the clip's length");
        assert!(clip[..given.len()].iter().zip(given).all(|(a, b)| a == b), "{case}: the clip starts with what new_audio gave");
        let worst = clip.iter().zip(want).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
        assert!(worst < 1e-5, "{case}: a sample is {worst} off");
    }

    // AC49 (A2)
    #[test]
    fn what_the_recording_gave_and_the_rest_are_the_whole_clip() {
        for (rate, channels, secs) in [(48_000, 2, 7.77), (48_000, 2, 3.0), (44_100, 1, 5.33)] {
            let input = sound(rate, channels, secs);
            let (given, store) = streamed(&input, rate, channels);
            let case = format!("{rate} Hz x{channels}, {secs} s");
            same_clip(&given, &store.clip(), &to_16k_mono(&input, rate, channels), &case);
        }
    }

    // AC50 (A2)
    #[test]
    fn the_streamed_clip_stops_at_the_tail_cut() {
        for (rate, channels) in [(48_000, 2), (44_100, 1)] {
            let input = sound(rate, channels, 6.0);
            let buffer = rate as usize / 100 * channels as usize;
            // Reads up to 5 s, then 0.25 s more before the tail cut, then 0.5 s of loud sound after it.
            let kept = buffer * 525;
            let (given, store) = streamed(&input[..buffer * 500], rate, channels);
            for b in input[buffer * 500..kept].chunks(buffer) {
                store.keep(b);
            }
            store.cut();
            for _ in 0..50 {
                store.keep(&vec![1.0; buffer]);
            }
            let case = format!("{rate} Hz x{channels}");
            same_clip(&given, &store.clip(), &to_16k_mono(&input[..kept], rate, channels), &case);
        }
    }

    // AC51
    #[test]
    fn a_failed_mic_is_the_error_of_the_new_audio_and_of_finish() {
        let (stop, _stopped) = channel();
        let (done_tx, done) = channel();
        let rec = Recording::from_parts(stop, done, Arc::new(Samples::new()));
        let e = "Couldn't start the microphone: it's busy".to_string();
        done_tx.send(Err(e.clone())).unwrap(); // the mic's thread ends with its error
        assert_eq!(rec.new_audio(), Err(e.clone()));
        // `finish` doesn't wait on the mic's thread for a message `new_audio` already took: the sender is still open.
        let (tx, rx) = channel();
        std::thread::spawn(move || tx.send(rec.finish()));
        assert_eq!(rx.recv_timeout(std::time::Duration::from_secs(2)), Ok(Err(e)));
        drop(done_tx);
    }

    #[test]
    fn stereo_48k_becomes_16k_mono() {
        // One second of left 0.2 / right 0.6.
        let input: Vec<f32> = (0..48_000).flat_map(|_| [0.2, 0.6]).collect();
        let out = to_16k_mono(&input, 48_000, 2);
        assert_eq!(out.len(), 16_000);
        assert!(out[200..15_800].iter().all(|s| (s - 0.4).abs() < 1e-3), "the filter rings only at the very ends");
        assert_eq!(to_16k_mono(&[0.1, 0.2], RATE, 1), [0.1, 0.2]);
        assert_eq!(to_16k_mono(&vec![0.5; 44_100], 44_100, 1).len(), 16_000);
    }

    /// A second of a sine at `hz`, at 48 kHz, through the resampler: its loudness out (RMS, middle half).
    fn through(hz: f32) -> f32 {
        let tone: Vec<f32> = (0..48_000).map(|i| 0.5 * (std::f32::consts::TAU * hz * i as f32 / 48_000.0).sin()).collect();
        let out = to_16k_mono(&tone, 48_000, 1);
        let mid = &out[4_000..12_000];
        (mid.iter().map(|s| s * s).sum::<f32>() / mid.len() as f32).sqrt()
    }

    #[test]
    fn speech_passes_and_what_16_khz_cant_hold_doesnt_fold_back_as_hiss() {
        let full = 0.5 / 2f32.sqrt();
        assert!((through(1_000.0) / full - 1.0).abs() < 0.02, "1 kHz passes");
        assert!(through(6_000.0) / full > 0.9, "6 kHz, an \"s\", passes");
        for hz in [9_000.0, 10_500.0, 12_000.0] {
            assert!(through(hz) / full < 0.01, "{hz} Hz is at least 40 dB down, not folded back");
        }
    }

    #[test]
    fn a_stream_in_pieces_comes_out_as_the_whole_does() {
        let input: Vec<f32> = (0..96_000).map(|i| (i as f32 * 0.01).sin() * 0.3).collect();
        let whole = to_16k_mono(&input, 48_000, 2);
        let mut r = To16k::new(48_000, 2);
        let mut pieces: Vec<f32> = input.chunks(9_600).flat_map(|c| r.push(c)).collect();
        pieces.extend(r.finish());
        assert_eq!(pieces.len(), whole.len());
        assert!(pieces.iter().zip(&whole).all(|(a, b)| (a - b).abs() < 1e-5));
    }

    #[test]
    fn a_listening_copy_at_48k_keeps_the_highs_and_lines_up_with_the_input() {
        // A second of 44.1 kHz stereo: a 12 kHz tone the 16 kHz copy can't hold, and a click at half a second.
        let mut input: Vec<f32> = (0..44_100).flat_map(|i| { let v = (i as f32 * 12_000.0 * std::f32::consts::TAU / 44_100.0).sin() * 0.3; [v, v] }).collect();
        input[2 * 22_050] = 1.0;
        input[2 * 22_050 + 1] = 1.0;
        let mut r = To16k::to(44_100, 2, 48_000);
        let mut out: Vec<f32> = input.chunks(8_820).flat_map(|c| r.push(c)).collect();
        out.extend(r.finish());
        assert_eq!(out.len(), 48_000);
        let rms = |x: &[f32]| (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt();
        assert!(rms(&out[1_000..20_000]) > 0.18, "12 kHz passes at 48 kHz");
        let peak = (20_000..28_000).max_by(|&a, &b| (out[a] - out[a - 1]).abs().total_cmp(&(out[b] - out[b - 1]).abs())).unwrap();
        assert!((peak as i64 - 24_000).abs() < 8, "the click is where it was: {peak}");
    }

    #[test]
    fn loudness_spans_quiet_to_loud() {
        assert_eq!(loudness(&[]), 0.0);
        assert_eq!(loudness(&[0.0; 64]), 0.0);
        assert_eq!(loudness(&[0.5, -0.5]), 1.0);
        let mid = loudness(&[0.01, -0.01]); // -40 dBFS
        assert!((mid - 1.0 / 3.0).abs() < 1e-3, "{mid}");
    }

    fn heard(segs: &[&str], settings: &crate::rules::Settings) -> String {
        let r = hound::WavReader::open(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/two-speakers.wav")).unwrap();
        let (rate, ch) = (r.spec().sample_rate, r.spec().channels);
        let samples: Vec<f32> = r.into_samples::<i16>().map(|s| s.unwrap() as f32 / 32768.0).collect();
        let seg = |text: &str| Segment { start: 0.0, end: 1.0, text: text.into() };
        let mut t = Fake(segs.iter().map(|s| seg(s)).collect());
        crate::rules::clean(&text(&mut t, &to_16k_mono(&samples, rate, ch)).unwrap(), settings)
    }

    #[test]
    fn a_recording_becomes_the_text_to_paste() {
        let plain = crate::rules::Settings::default();
        assert_eq!(heard(&[" The report is ready. ", "", "Thanks."], &plain), "The report is ready. Thanks.");
    }

    #[test]
    fn rules_run_between_speech_to_text_and_paste_and_all_filler_is_nothing_heard() {
        let tmp = tempfile::tempdir().unwrap();
        let conn = crate::storage::open(tmp.path()).unwrap();
        let mut s = crate::rules::Settings::default();
        s.words.push(crate::rules::Word { spelling: "Postgres".into(), heard: None });
        crate::rules::save(&conn, &s).unwrap();
        let s = crate::rules::load(&conn).unwrap(); // the settings come back from the database
        assert_eq!(heard(&[" Uh, the the report", "is on post gres."], &s), "The report is on Postgres.");
        // Nothing left to paste: the command layer shows "didn't hear anything" for an empty text.
        assert_eq!(heard(&["Hmm,", " um."], &s), "");
    }

    #[test]
    fn typing_splits_text_without_cutting_characters_and_sends_newlines_as_return() {
        assert_eq!(keys("Hello"), [Key::Text("Hello")]);
        assert_eq!(keys("a\nb\n"), [Key::Text("a"), Key::Return, Key::Text("b"), Key::Return]);
        assert_eq!(keys(""), []);
        // 21 letters: 20 then 1. Emoji are 2 units each, so 10 fit; é stays whole.
        assert_eq!(keys(&"x".repeat(21)), [Key::Text(&"x".repeat(20)), Key::Text("x")]);
        let smileys = "😀".repeat(11);
        assert_eq!(keys(&smileys), [Key::Text(&"😀".repeat(10)), Key::Text("😀")]);
        let long = "é😀 ".repeat(40);
        let parts = keys(&long);
        assert!(parts.iter().all(|k| matches!(k, Key::Text(t) if t.encode_utf16().count() <= TYPE_UNITS)));
        let joined: String = parts.iter().map(|k| if let Key::Text(t) = k { *t } else { "" }).collect();
        assert_eq!(joined, long);
    }
}
