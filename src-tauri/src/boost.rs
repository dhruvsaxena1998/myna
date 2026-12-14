//! Raises a mic that macOS hands over far too quietly. While a WebKit browser (Safari, Search) holds the built-in mic
//! for a call, every other app gets it about 40 dB down: the voice is there, too quiet to transcribe. A normal mic is
//! never touched. Asked for while fixing mute and call audio (branch `fix/meeting-mute-and-call-audio`); no issue.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};

/// Whether a WebKit browser holds the mic for a call right now: the only time macOS turns the mic down for other apps.
/// Levels alone can't tell that from a good mic in a quiet room, so nothing is raised without it. The mic button
/// watcher (`lib.rs`) sets it 4 times a second while a meeting records.
pub static WEBKIT_ON_MIC: AtomicBool = AtomicBool::new(false);

/// The mic's quiet level (the 10th percentile of its 10 ms peaks over 10 s) below which it's taken to be handed over
/// turned down. A normal mic's room sits around -45 to -60 dBFS.
const ENGAGE_DB: f32 = -70.0;
/// The mic's loud level (the 95th percentile of its 10 ms peaks over 10 s) must also be below this to start: a voice
/// turned down by 40 dB peaked at -57 to -60 dBFS in Search; a normal mic, -8 to -25.
const QUIET_VOICE_DB: f32 = -45.0;
/// Starting also needs a voice heard: its loud level at least this far above the room. Silence alone can't tell a
/// good mic in a quiet room from a turned-down one.
const VOICE_OVER_ROOM_DB: f32 = 10.0;
/// A raised mic's quiet level is brought up to this and never above: a normal mic's, so it's never noisier than one.
const TARGET_DB: f32 = -45.0;
/// A raised mic's loud level is brought up to this at most, so a voice is never pushed toward clipping.
const VOICE_DB: f32 = -20.0;
/// The most it's ever raised.
pub(crate) const MAX_DB: f32 = 40.0;
/// How fast the raise comes in, and eases off when the room seems louder (a long stretch of talking does that). A
/// louder voice takes it down at once.
pub(crate) const RISE_DB_PER_S: f32 = 6.0;
const EASE_DB_PER_S: f32 = 2.0;
/// When the last second's quiet level is above this, the mic is back at its normal level: the raise goes fast.
const NORMAL_DB: f32 = -62.0;
const FALL_DB_PER_S: f32 = 60.0;
/// No raised sample goes above this.
pub(crate) const CEILING_DB: f32 = -1.0;
const WINDOW_BLOCKS: usize = 1000; // 10 s of 10 ms blocks
const RECENT_BLOCKS: usize = 100; // 1 s, also the wait before any raise
const BLOCK_SECS: f32 = 0.01;

pub struct Boost {
    /// Samples (all channels) in a 10 ms block.
    block: usize,
    /// The current block: samples seen and its peak.
    filled: usize,
    peak: f32,
    /// The last 10 s of block peaks, in dBFS.
    peaks: VecDeque<f32>,
    gain_db: f32,
    /// `WEBKIT_ON_MIC`, or a test's own.
    gate: &'static AtomicBool,
}

/// A sample's level in dBFS.
pub(crate) fn db(v: f32) -> f32 {
    20.0 * v.max(1e-9).log10()
}

/// The `pct` percentile of `v`. The 10th is the quiet between words, which a stretch of talking hardly moves; the
/// 95th is the voice.
fn percentile(v: impl Iterator<Item = f32>, pct: usize) -> f32 {
    let mut sorted: Vec<f32> = v.collect();
    sorted.sort_by(f32::total_cmp);
    sorted[(sorted.len() * pct / 100).min(sorted.len() - 1)]
}

impl Boost {
    pub fn new(rate: u32, channels: u16, gate: &'static AtomicBool) -> Boost {
        Boost { block: (rate as usize / 100).max(1) * channels.max(1) as usize, filled: 0, peak: 0.0, peaks: VecDeque::with_capacity(WINDOW_BLOCKS), gain_db: 0.0, gate }
    }

    /// The raise now, in dB; 0 for a normal mic.
    pub fn gain_db(&self) -> f32 {
        self.gain_db
    }

    /// Raises interleaved `samples` in place when the mic is far too quiet; leaves them alone otherwise.
    pub fn apply(&mut self, samples: &mut [f32]) {
        for v in samples.iter() {
            self.peak = self.peak.max(v.abs());
            self.filled += 1;
            if self.filled == self.block {
                self.end_block();
            }
        }
        if self.gain_db <= 0.0 {
            return;
        }
        // A loud sound never clips: the raise comes down at once to fit it under the ceiling.
        let loudest = db(samples.iter().fold(0f32, |m, v| m.max(v.abs())));
        self.gain_db = self.gain_db.min(CEILING_DB - loudest).max(0.0);
        let k = 10f32.powf(self.gain_db / 20.0);
        samples.iter_mut().for_each(|v| *v *= k);
    }

    fn end_block(&mut self) {
        if self.peaks.len() == WINDOW_BLOCKS {
            self.peaks.pop_front();
        }
        self.peaks.push_back(db(self.peak));
        (self.filled, self.peak) = (0, 0.0);
        if !self.gate.load(Ordering::Relaxed) {
            self.gain_db = 0.0;
            return;
        }
        if self.peaks.len() < RECENT_BLOCKS {
            return;
        }
        if percentile(self.peaks.iter().rev().take(RECENT_BLOCKS).copied(), 10) > NORMAL_DB {
            self.gain_db = (self.gain_db - FALL_DB_PER_S * BLOCK_SECS).max(0.0);
            return;
        }
        let floor = percentile(self.peaks.iter().copied(), 10);
        // The voice over 10 s, or over the last second when that's louder, so a voice that starts is heard at once.
        let voice = percentile(self.peaks.iter().copied(), 95).max(percentile(self.peaks.iter().rev().take(RECENT_BLOCKS).copied(), 95));
        // Only a quiet voice is raised: a voice at a normal level means a normal mic, and the raise goes at once.
        // Starting needs the room far below normal and a voice heard above it; once raised, the raise follows the
        // room, so its quiet stays at TARGET_DB, and the voice, so it stays under VOICE_DB.
        let started = voice < QUIET_VOICE_DB && (self.gain_db > 0.0 || (floor < ENGAGE_DB && voice - floor >= VOICE_OVER_ROOM_DB));
        let (by_room, by_voice) = (TARGET_DB - floor, VOICE_DB - voice);
        if !started || by_voice < self.gain_db {
            self.gain_db = if started { by_voice.max(0.0) } else { 0.0 };
            return;
        }
        // A room that seems louder from talking only eases the raise down.
        let target = by_room.min(by_voice).clamp(0.0, MAX_DB);
        let step = if target > self.gain_db { RISE_DB_PER_S } else { EASE_DB_PER_S } * BLOCK_SECS;
        self.gain_db += (target - self.gain_db).clamp(-step, step);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A WebKit browser on the mic, or not, for the whole test.
    static ON: AtomicBool = AtomicBool::new(true);
    static OFF: AtomicBool = AtomicBool::new(false);

    /// Talking every other second, in syllables: speech always has short gaps between them.
    fn pauses(t: f32) -> bool {
        (t as u32) % 2 == 1 && syllables(t)
    }

    /// Talking without pauses: syllables of 190 ms with 60 ms gaps.
    fn syllables(t: f32) -> bool {
        (t * 4.0).fract() < 0.75
    }

    /// `secs` of interleaved audio: noise at `floor` dBFS, and a 300 Hz voice at `voice` dBFS whenever `talking(t)`.
    fn room(rate: u32, channels: u16, secs: f32, floor: f32, voice: f32, talking: fn(f32) -> bool) -> Vec<f32> {
        let (n, mut seed) = ((rate as f32 * secs) as usize, 7u32);
        let (f, v) = (10f32.powf(floor / 20.0), 10f32.powf(voice / 20.0));
        let mut out = Vec::with_capacity(n * channels as usize);
        for i in 0..n {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let noise = (seed as f32 / u32::MAX as f32 * 2.0 - 1.0) * f;
            let t = i as f32 / rate as f32;
            let speech = if talking(t) { (t * 300.0 * std::f32::consts::TAU).sin() * v } else { 0.0 };
            out.extend(std::iter::repeat_n(noise + speech, channels as usize));
        }
        out
    }

    fn peak_db(s: &[f32]) -> f32 {
        db(s.iter().fold(0f32, |m, v| m.max(v.abs())))
    }

    /// Runs `audio` through in 10 ms pieces, as a mic's callback hands it over.
    fn run(b: &mut Boost, audio: &mut [f32], piece: usize) {
        for c in audio.chunks_mut(piece) {
            b.apply(c);
        }
    }

    #[test]
    fn a_normal_mic_is_left_alone() {
        let (rate, ch) = (48_000, 1);
        let mut audio = room(rate, ch, 6.0, -45.0, -15.0, pauses);
        let before = audio.clone();
        run(&mut Boost::new(rate, ch, &ON), &mut audio, 480);
        assert_eq!(audio, before);
    }

    #[test]
    fn a_mic_handed_over_40_db_down_is_raised_to_a_normal_level() {
        let (rate, ch) = (48_000, 3);
        let mut audio = room(rate, ch, 12.0, -77.0, -60.0, pauses);
        let mut b = Boost::new(rate, ch, &ON);
        run(&mut b, &mut audio, 480 * 3);
        let second = rate as usize * ch as usize;
        let (quiet, voice) = (&audio[10 * second..11 * second], &audio[11 * second..12 * second]);
        assert!((peak_db(quiet) - -45.0).abs() < 4.0, "the room comes up to a normal mic's: {}", peak_db(quiet));
        assert!(peak_db(voice) > -35.0, "the voice is loud enough to transcribe: {}", peak_db(voice));
        assert!(b.gain_db() <= MAX_DB);
    }

    #[test]
    fn the_raise_comes_in_smoothly() {
        let (rate, ch) = (48_000, 1);
        let mut b = Boost::new(rate, ch, &ON);
        let mut last = 0.0;
        for c in room(rate, ch, 12.0, -77.0, -60.0, pauses).chunks(rate as usize / 10) {
            b.apply(&mut c.to_vec());
            assert!(b.gain_db() - last <= RISE_DB_PER_S / 10.0 + 0.01, "up {} dB in 100 ms", b.gain_db() - last);
            last = b.gain_db();
        }
    }

    #[test]
    fn talking_without_pauses_keeps_the_raise() {
        let (rate, ch) = (48_000, 3);
        let mut b = Boost::new(rate, ch, &ON);
        run(&mut b, &mut room(rate, ch, 12.0, -85.0, -60.0, pauses), 480 * 3);
        let before = b.gain_db();
        run(&mut b, &mut room(rate, ch, 6.0, -85.0, -60.0, syllables), 480 * 3);
        assert!(before - b.gain_db() < 3.0, "the raise went from {before} to {} dB while talking", b.gain_db());
    }

    #[test]
    fn the_raise_goes_within_two_seconds_once_the_mic_is_back_to_normal() {
        let (rate, ch) = (48_000, 1);
        let mut b = Boost::new(rate, ch, &ON);
        run(&mut b, &mut room(rate, ch, 12.0, -77.0, -60.0, pauses), 480);
        assert!(b.gain_db() > 20.0);
        run(&mut b, &mut room(rate, ch, 2.0, -50.0, -20.0, pauses), 480);
        assert_eq!(b.gain_db(), 0.0, "the browser let go of the mic: no raise on a normal mic");
    }

    #[test]
    fn a_quiet_room_on_a_good_mic_is_left_alone() {
        for (floor, voice) in [(-75.0, -25.0), (-80.0, -20.0), (-72.0, -30.0)] {
            let (rate, ch) = (48_000, 1);
            let mut audio = room(rate, ch, 30.0, floor, voice, pauses);
            let before = audio.clone();
            run(&mut Boost::new(rate, ch, &ON), &mut audio, 480);
            let changed = audio.iter().zip(&before).filter(|(a, b)| a != b).count();
            assert!(changed < rate as usize, "a good mic in a quiet room ({floor} dB room, {voice} dB voice): {changed} samples raised");
        }
    }

    #[test]
    fn a_good_mic_silent_for_a_while_is_left_alone_and_the_first_words_too() {
        let (rate, ch) = (48_000, 1);
        let mut b = Boost::new(rate, ch, &ON);
        let mut listening = room(rate, ch, 15.0, -75.0, -15.0, |_| false);
        let before = listening.clone();
        run(&mut b, &mut listening, 480);
        let changed = listening.iter().zip(&before).filter(|(a, b)| a != b).count();
        assert_eq!(changed, 0, "15 s of listening on a good mic: nothing raised");
        let mut talking = room(rate, ch, 2.0, -75.0, -15.0, syllables);
        run(&mut b, &mut talking, 480);
        assert!(peak_db(&talking) < -14.0, "the first words stay as said: {}", peak_db(&talking));
    }

    #[test]
    fn with_no_webkit_browser_on_the_mic_nothing_is_raised() {
        let (rate, ch) = (48_000, 1);
        // A good mic in a quiet room with keystrokes at -60 dBFS looks just like a turned-down one.
        let mut audio = room(rate, ch, 15.0, -77.0, -60.0, pauses);
        let before = audio.clone();
        run(&mut Boost::new(rate, ch, &OFF), &mut audio, 480);
        let changed = audio.iter().zip(&before).filter(|(a, b)| a != b).count();
        assert_eq!(changed, 0);
    }

    #[test]
    fn a_loud_sound_on_a_raised_mic_never_clips() {
        let (rate, ch) = (48_000, 1);
        let mut b = Boost::new(rate, ch, &ON);
        run(&mut b, &mut room(rate, ch, 10.0, -77.0, -60.0, pauses), 480);
        assert!(b.gain_db() > 20.0);
        let mut bang = room(rate, ch, 2.0, -77.0, -20.0, pauses);
        run(&mut b, &mut bang, 480);
        assert!(peak_db(&bang) <= CEILING_DB + 0.1, "peak {}", peak_db(&bang));
    }
}
