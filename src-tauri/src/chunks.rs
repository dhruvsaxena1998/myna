//! The cut of a dictation into dictation chunks at pauses while it records: pure, on speech ranges (#518).

/// 16 kHz samples in `ms` milliseconds.
const fn ms(ms: usize) -> usize {
    ms * 16
}

/// A pause this long ends a chunk (Q6).
const PAUSE: usize = ms(600);
/// The cut falls this far into that pause, without waiting for it to end.
const CUT_INTO: usize = ms(300);
/// No chunk but the last is shorter.
const MIN_CHUNK: usize = ms(2_000);
/// From the chunk's first speech: with no `PAUSE` yet, cut in the longest pause of the last `LOOK_BACK`.
const LOOK: usize = ms(20_000);
/// The window `LOOK` searches.
const LOOK_BACK: usize = ms(10_000);
/// From the chunk's first speech: the hard cut, when no pause came at all (Q6).
const HARD: usize = ms(30_000);
/// Each read's speech check also gets this much audio before the read's new audio, as `meeting.rs` does.
pub const OVERLAP: usize = ms(1_000);

/// Cuts a recording into chunks, one read at a time.
pub struct Cutter {
    /// The speech ranges found so far, as positions in the recording, in order, joined across gaps under 140 ms.
    ranges: Vec<(usize, usize)>,
    /// The start of the current chunk.
    start: usize,
    /// The audio read so far.
    end: usize,
}

/// The audio after the last read: the last chunk and what the speech check found (#518).
#[derive(Debug, Clone, PartialEq)]
pub struct Rest {
    /// The last chunk, from the last cut to the end of the recording.
    pub chunk: (usize, usize),
    /// The last chunk holds speech.
    pub speech: bool,
    /// The whole recording held speech.
    pub heard: bool,
}

impl Default for Cutter {
    fn default() -> Self {
        Self::new()
    }
}

impl Cutter {
    pub fn new() -> Self {
        Self { ranges: Vec::new(), start: 0, end: 0 }
    }

    /// Adds the ranges a read found in the window `from..to` (positions in the window), and returns the chunks this
    /// read ends, in order, as positions in the recording.
    pub fn read(&mut self, from: usize, to: usize, found: &[(usize, usize)]) -> Vec<(usize, usize)> {
        self.add(from, to, found);
        let mut out = Vec::new();
        while let Some(cut) = self.cut() {
            out.push((self.start, cut));
            self.start = cut;
        }
        out
    }

    /// Adds the ranges of the audio after the last read, in the window `from..len`, and returns the last chunk.
    pub fn rest(&mut self, from: usize, len: usize, found: &[(usize, usize)]) -> Rest {
        self.add(from, len, found);
        let (start, end) = (self.start.min(len), len);
        Rest {
            chunk: (start, end),
            speech: self.ranges.iter().any(|&(a, b)| a < end && b > start),
            heard: self.ranges.iter().any(|&(a, _)| a < end),
        }
    }

    /// Whether any speech came after the last cut: speech still waiting for its chunk to end.
    pub fn speech_after_cut(&self) -> bool {
        self.ranges.iter().any(|&(_, b)| b > self.start)
    }

    /// Joins the ranges a window found into the held ones. A held range is never deleted, which can only remove a cut.
    fn add(&mut self, from: usize, to: usize, found: &[(usize, usize)]) {
        self.end = self.end.max(to);
        for &(a, b) in found {
            let (a, b) = (from + a, from + b);
            if a < b {
                self.ranges.push((a, b));
            }
        }
        self.ranges.sort_unstable();
        let mut joined: Vec<(usize, usize)> = Vec::with_capacity(self.ranges.len());
        for &(a, b) in &self.ranges {
            match joined.last_mut() {
                Some(last) if a < last.1 + crate::vad::JOIN_GAP => last.1 = last.1.max(b),
                _ => joined.push((a, b)),
            }
        }
        self.ranges = joined;
    }

    /// Where the current chunk ends, given the audio read so far, or None while it doesn't end yet (design, step 2).
    fn cut(&self) -> Option<usize> {
        let (start, end) = (self.start, self.end);
        // A chunk with no speech yet never ends (Q6). The limits count from its first speech (Q7).
        let at = self.ranges.iter().position(|&(_, b)| b > start)?;
        let first = self.ranges[at].0.max(start);
        if first >= end {
            return None;
        }
        // The pauses after `first`: (start, end, closed). The last one is open at `end`.
        let mut pauses: Vec<(usize, usize, bool)> = self.ranges[at..].windows(2).map(|w| (w[0].1, w[1].0, true)).collect();
        if let Some(&(_, b)) = self.ranges.last() {
            if b < end {
                pauses.push((b, end, false));
            }
        }
        // 1: the first pause of `PAUSE` or more that leaves a chunk of `MIN_CHUNK`.
        if let Some(&(a, _, _)) = pauses.iter().find(|&&(a, b, _)| b - a >= PAUSE && a + CUT_INTO >= start + MIN_CHUNK && a + CUT_INTO <= first + HARD) {
            return Some(a + CUT_INTO);
        }
        if end >= first + LOOK {
            // 2: the middle of the longest pause in the last `LOOK_BACK` before `first + LOOK`.
            let (lo, hi) = (first + LOOK - LOOK_BACK, first + LOOK);
            let mut best: Option<(usize, usize)> = None;
            for &(a, b, _) in &pauses {
                let (a, b) = (a.max(lo), b.min(hi));
                if a < b && best.is_none_or(|(x, y)| b - a > y - x) {
                    best = Some((a, b));
                }
            }
            if let Some((a, b)) = best {
                return Some(a + (b - a) / 2);
            }
            // 3: the middle of the first closed pause after `first + LOOK`, up to `first + HARD`.
            if let Some(&(a, b, _)) = pauses.iter().find(|&&(a, _, closed)| closed && a >= first + LOOK) {
                let mid = a + (b - a) / 2;
                if mid <= first + HARD {
                    return Some(mid);
                }
            }
            // 4: the hard cut.
            if end >= first + HARD {
                return Some(first + HARD);
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `s` seconds as a 16 kHz sample count.
    fn at(s: f64) -> usize {
        (s * 16_000.0).round() as usize
    }

    /// Speech ranges given in seconds.
    fn secs(r: &[(f64, f64)]) -> Vec<(usize, usize)> {
        r.iter().map(|&(a, b)| (at(a), at(b))).collect()
    }

    /// The ranges of `speech` inside the window `from..to`, as positions in the window: what the speech check finds there.
    fn window(speech: &[(usize, usize)], from: usize, to: usize) -> Vec<(usize, usize)> {
        speech.iter().filter_map(|&(a, b)| {
            let (a, b) = (a.max(from), b.min(to));
            (a < b).then(|| (a - from, b - from))
        }).collect()
    }

    /// Reads of `step` samples up to `end`, each with the 1 s before it, as the reader makes them: each read's end and
    /// the chunks it cut.
    fn reads(c: &mut Cutter, speech: &[(usize, usize)], step: usize, end: usize) -> Vec<(usize, Vec<(usize, usize)>)> {
        let mut out = vec![];
        let mut to = 0;
        while to + step <= end {
            to += step;
            let from = (to - step).saturating_sub(at(1.0));
            out.push((to, c.read(from, to, &window(speech, from, to))));
        }
        out
    }

    /// Every chunk the reads cut, and the last chunk from the rest of the audio up to `len`.
    fn cut(speech: &[(usize, usize)], step: usize, len: usize) -> (Vec<(usize, usize)>, Rest) {
        let mut c = Cutter::new();
        let done = reads(&mut c, speech, step, len);
        let last = done.last().map_or(0, |(to, _)| *to);
        let from = last.saturating_sub(at(1.0));
        let rest = c.rest(from, len, &window(speech, from, len));
        (done.into_iter().flat_map(|(_, c)| c).collect(), rest)
    }

    // AC12
    #[test]
    fn no_chunk_but_the_last_is_shorter_than_2_s() {
        // 0.4 s of speech, then a 0.6 s pause, for 12 s.
        let speech: Vec<_> = (0..12).map(|k| (at(k as f64), at(k as f64 + 0.4))).collect();
        let (chunks, rest) = cut(&speech, at(0.5), at(12.0));
        assert!(chunks.len() >= 2, "given: the reads cut chunks: {chunks:?}");
        for &(a, b) in &chunks {
            assert!(b - a >= at(2.0), "a chunk of {} s: {chunks:?}", (b - a) as f64 / 16_000.0);
            assert!(speech.iter().any(|r| r.1 + at(0.3) == b), "the cut at {b} isn't 0.3 s into a pause: {chunks:?}");
        }
        let cuts: Vec<usize> = chunks.iter().map(|c| c.1).collect();
        assert_eq!(cuts, [2.7, 4.7, 6.7, 8.7, 10.7].map(at));
        assert_eq!(rest.chunk, (at(10.7), at(12.0)));
    }

    // AC13
    #[test]
    fn a_chunk_ends_0_3_s_into_the_first_0_6_s_pause() {
        let speech = secs(&[(0.0, 3.0), (3.8, 6.0)]);
        for (step, nothing_at, cuts_at) in [(0.1, 3.5, 3.6), (0.5, 3.5, 4.0)] {
            let mut c = Cutter::new();
            let done = reads(&mut c, &speech, at(step), at(6.0));
            let at_read = |end: f64| done.iter().find(|(to, _)| *to == at(end)).map(|(_, c)| c.clone()).unwrap();
            assert!(done.iter().filter(|(to, _)| *to <= at(nothing_at)).all(|(_, c)| c.is_empty()), "reads of {step} s: a cut by {nothing_at} s: {done:?}");
            assert_eq!(at_read(cuts_at), [(0, at(3.3))], "reads of {step} s: the read that ends at {cuts_at} s");
        }
    }

    // AC14
    #[test]
    fn a_stretch_with_no_speech_joins_the_next_chunk() {
        let speech = secs(&[(0.0, 3.0), (13.0, 16.0)]);
        let (chunks, rest) = cut(&speech, at(0.5), at(20.0));
        assert_eq!(chunks, secs(&[(0.0, 3.3), (3.3, 16.3)]));
        assert_eq!((rest.chunk, rest.speech, rest.heard), ((at(16.3), at(20.0)), false, true));
    }

    /// A seeded xorshift, so a failing layout can be found again.
    struct Rng(u64);

    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }
        /// A number from `lo` to `hi`.
        fn between(&mut self, lo: f64, hi: f64) -> f64 {
            lo + (self.next() % 1_000_000) as f64 / 1_000_000.0 * (hi - lo)
        }
    }

    /// Speech ranges from 0 to 120 s: short words and long runs of speech, with pauses short, medium and long, never
    /// under 0.15 s, so the speech check never joins two of them.
    fn layout(rng: &mut Rng) -> Vec<(usize, usize)> {
        let mut t = if rng.next() % 3 == 0 { rng.between(0.0, 25.0) } else { 0.0 };
        let mut out = vec![];
        while t < 120.0 {
            let talk = match rng.next() % 6 {
                0 => rng.between(5.0, 45.0),
                _ => rng.between(0.05, 5.0),
            };
            out.push((at(t), at((t + talk).min(120.0))));
            t += talk + match rng.next() % 4 {
                0 | 1 => rng.between(0.15, 0.55),
                2 => rng.between(0.6, 2.0),
                _ => rng.between(2.0, 15.0),
            };
        }
        out
    }

    // AC15
    #[test]
    fn chunks_cover_the_recording_once_in_order() {
        for case in 0..500u64 {
            let seed = 0x9E37_79B9_7F4A_7C15 ^ (case + 1).wrapping_mul(0x2545_F491_4F6C_DD1D);
            let mut rng = Rng(seed);
            let speech = layout(&mut rng);
            let len = at(rng.between(1.0, 120.0));
            let (chunks, rest) = cut(&speech, at(0.5), len);
            let say = format!("seed {seed:#x}, stop at {len}: chunks {chunks:?}, rest {:?}, speech {speech:?}", rest.chunk);
            let mut start = 0;
            for &(a, b) in &chunks {
                assert_eq!(a, start, "a gap or an overlap before a chunk: {say}");
                assert!(b > a, "{say}");
                start = b;
                let first = speech.iter().find(|r| r.1 > a && r.0 < b).map(|r| r.0.max(a));
                let Some(first) = first else { panic!("a chunk with no speech: ({a}, {b}): {say}") };
                assert!(b - a >= at(2.0), "a chunk under 2 s: ({a}, {b}): {say}");
                assert!(b - first <= at(30.0), "a chunk ends more than 30 s after its first speech: ({a}, {b}): {say}");
                if b < first + at(30.0) {
                    assert!(!speech.iter().any(|r| r.0 < b && b < r.1), "a cut inside speech before 30 s: ({a}, {b}): {say}");
                }
            }
            assert_eq!(rest.chunk, (start, len), "the last stretch: {say}");
            let heard = speech.iter().any(|r| r.0 < len);
            assert_eq!(rest.heard, heard, "{say}");
        }
    }

    // AC17
    #[test]
    fn at_20_s_the_cut_takes_the_longest_pause_in_the_last_10_s() {
        let speech = secs(&[(0.0, 12.0), (12.2, 16.0), (16.4, 25.0)]);
        let (chunks, _) = cut(&speech, at(0.5), at(25.0));
        assert_eq!(chunks.first(), Some(&(0, at(16.2))), "{chunks:?}");
    }

    // AC18
    #[test]
    fn past_20_s_the_cut_waits_for_the_first_pause_up_to_30_s() {
        let speech = secs(&[(0.0, 24.0), (24.2, 60.0)]);
        let (chunks, _) = cut(&speech, at(0.5), at(60.0));
        assert_eq!(chunks, secs(&[(0.0, 24.1), (24.1, 54.2)]));
    }

    // AC19 (Q7)
    #[test]
    fn the_limits_count_from_the_first_speech() {
        let speech = secs(&[(25.0, 37.0), (37.8, 40.0)]);
        let (chunks, _) = cut(&speech, at(0.5), at(40.0));
        assert_eq!(chunks, secs(&[(0.0, 37.3)]));
    }
}
