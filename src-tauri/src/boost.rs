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

