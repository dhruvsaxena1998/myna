//! The speech check: the bundled Silero VAD model finds the speech in one window of a meeting's track, so only speech
//! is transcribed (#463).

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use transcribe_cpp::{Backend, Model, ModelOptions, VadOptions, VadSession};

/// The model file, bundled beside the app's other resources.
pub const MODEL: &str = "ggml-silero-v5.1.2.bin";
/// Speech probability above this counts as speech: low, so quiet speech passes (Q7).
const THRESHOLD: f32 = 0.4;
/// Speech shorter than this (ms) is a click or a cough, not speech (Q7).
const MIN_SPEECH_MS: i32 = 250;
/// whisper.cpp joined two ranges less than 200 ms apart before it padded them by 30 ms each side; transcribe.cpp
/// doesn't join them, so this does, on the padded ranges: 140 ms (job 490, AC10).
pub(crate) const JOIN_GAP: usize = (200 - 2 * 30) * 16;

/// The loaded model, the first time it is needed; a failed load is not kept, so the next window tries again.
static VAD: Mutex<Option<(PathBuf, VadSession)>> = Mutex::new(None);

/// The model's path: the source folder in a debug build, the app's resources otherwise (as `addon_folder` in `lib.rs`).
pub fn model_path(resources: Option<PathBuf>) -> Result<PathBuf, String> {
    if cfg!(debug_assertions) {
        return Ok(Path::new(env!("CARGO_MANIFEST_DIR")).join("resources").join(MODEL));
    }
    resources.map(|r| r.join(MODEL)).ok_or_else(|| "no resource folder".to_string())
}

/// The stretches of `audio` (one window, 16 kHz mono) that hold speech, as sample ranges, with the model at `model`.
/// Err says why it couldn't tell.
pub fn speech(model: &Path, audio: &[f32]) -> Result<Vec<(usize, usize)>, String> {
    let mut vad = VAD.lock().unwrap();
    if vad.as_ref().is_none_or(|(p, _)| p != model) {
        *vad = None;
        if !model.is_file() {
            return Err(format!("no model at {}", model.display()));
        }
        // On the CPU, so the same audio gives the same ranges on every try (Q15).
        let cpu = ModelOptions { backend: Backend::Cpu, ..Default::default() };
        let session = Model::load_with(model, &cpu).and_then(|m| m.vad_session()).map_err(|e| format!("couldn't load {}: {e}", model.display()))?;
        *vad = Some((model.to_path_buf(), session));
    }
    let (_, session) = vad.as_mut().expect("loaded above");
    // The rest are whisper.cpp's defaults, which the whisper-rs build used (job 490).
    let options = VadOptions { threshold: THRESHOLD.into(), min_speech_ms: MIN_SPEECH_MS, ..Default::default() };
    let found = session.run(audio, &options).map_err(|e| format!("the speech check failed: {e}"))?;
    let at = |n: i64| (n.max(0) as usize).min(audio.len());
    let mut ranges: Vec<(usize, usize)> = Vec::new();
    for (a, b) in found.segments.iter().map(|s| (at(s.start_sample), at(s.end_sample))).filter(|(a, b)| a < b) {
        match ranges.last_mut() {
            Some(last) if a < last.1 + JOIN_GAP => last.1 = last.1.max(b),
            _ => ranges.push((a, b)),
        }
    }
    Ok(ranges)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("resources").join(MODEL)
    }

    /// The fixture's speech, as f32.
    fn fixture() -> Vec<f32> {
        let r = hound::WavReader::open(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/two-speakers.wav")).unwrap();
        r.into_samples::<i16>().map(|s| s.unwrap() as f32 / 32768.0).collect()
    }

    // AC21
    #[test]
    fn a_missing_model_is_an_error_that_names_the_file() {
        let err = speech(Path::new("/nowhere/ggml-silero-v5.1.2.bin"), &[0.0; 16_000]).unwrap_err();
        assert!(err.contains("/nowhere/ggml-silero-v5.1.2.bin"), "{err}");
    }

    // AC22
    #[test]
    fn speech_placed_at_ten_seconds_is_found_there_in_samples() {
        let said = fixture();
        let mut audio = vec![0.0; 30 * 16_000];
        let at = 10 * 16_000;
        audio[at..at + said.len()].copy_from_slice(&said);
        let found = speech(&model(), &audio).unwrap();
        assert!(!found.is_empty());
        let end = at + said.len() + 16_000;
        assert!(found.iter().all(|&(a, b)| a >= 9 * 16_000 && b <= end), "{found:?}");
        let covered: usize = found.iter().map(|(a, b)| b - a).sum();
        assert!(covered * 10 >= said.len() * 8, "{covered} of {}: {found:?}", said.len());
    }

    // AC23
    #[test]
    fn silence_has_no_speech_and_no_error() {
        assert_eq!(speech(&model(), &vec![0.0; 30 * 16_000]), Ok(vec![]));
    }

    // AC26, AC46
    #[test]
    fn the_model_and_its_licence_are_bundled() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        let bin = std::fs::read(model()).unwrap();
        assert!(bin.len() < 1_000_000);
        // The hash recorded in the pack's build.md (Q23): a changed model file fails here.
        use sha2::{Digest, Sha256};
        assert_eq!(format!("{:x}", Sha256::digest(&bin)), "29940d98d42b91fbd05ce489f3ecf7c72f0a42f027e4875919a28fb4c04ea2cf");
        let licence = std::fs::read_to_string(dir.join("resources/silero-vad-LICENSE.txt")).unwrap();
        assert!(licence.contains("MIT License") && licence.lines().any(|l| l.starts_with("Copyright")));
        let conf: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(dir.join("tauri.conf.json")).unwrap()).unwrap();
        let res = &conf["bundle"]["resources"];
        assert!(res.get("resources/ggml-silero-v5.1.2.bin").is_some() && res.get("resources/silero-vad-LICENSE.txt").is_some(), "{res}");
    }

    /// 84 s: the fixture six times, with pauses of 3 to 7 s around each (job 490, AC10).
    fn long_clip() -> Vec<f32> {
        let said = fixture();
        let mut audio = Vec::new();
        for secs in [3, 5, 2, 6, 4, 7] {
            audio.extend(std::iter::repeat_n(0.0, secs * 16_000));
            audio.extend_from_slice(&said);
        }
        audio.extend(std::iter::repeat_n(0.0, 3 * 16_000));
        audio
    }

    // Job 490, AC10: the ranges the whisper-rs build gave on `long_clip`, recorded before the swap to transcribe.cpp.
    // 672 samples: one Silero frame (512) plus whisper.cpp's rounding to hundredths of a second (160), Q27.
    #[test]
    fn the_ranges_are_the_ones_the_whisper_rs_build_gave() {
        let found = speech(&model(), &long_clip()).unwrap();
        let recorded = [
            (47680, 73760), (76320, 114720), (125440, 192960), (275040, 341440), (352800, 419840), (453600, 479680), (482400, 520640),
            (531520, 599040), (696800, 763360), (774720, 842240), (907840, 933920), (936480, 974240), (985600, 1053120),
            (1166880, 1192960), (1195520, 1233440), (1244640, 1312160),
        ];
        assert_eq!(found.len(), recorded.len(), "{found:?}");
        for (f, r) in found.iter().zip(recorded) {
            assert!(f.0.abs_diff(r.0) <= 672 && f.1.abs_diff(r.1) <= 672, "{f:?} vs {r:?}: {found:?}");
        }
    }

    // Job 483, AC7: the stop sound, as the mic hears it in the tail, is not speech.
    #[test]
    fn the_stop_sound_alone_is_not_speech() {
        let r = hound::WavReader::open(concat!(env!("CARGO_MANIFEST_DIR"), "/sounds/stop.wav")).unwrap();
        let spec = r.spec();
        let raw: Vec<f32> = r.into_samples::<i16>().map(|s| s.unwrap() as f32 / 32768.0).collect();
        let sound = crate::dictation::to_16k_mono(&raw, spec.sample_rate, spec.channels);
        assert!(!sound.is_empty());
        let mut audio = vec![0.0; 16_000];
        audio[8_000..8_000 + sound.len()].copy_from_slice(&sound);
        assert_eq!(speech(&model(), &audio), Ok(vec![]));
    }

    // AC25: one full window, timed. Run: cargo test --release --manifest-path src-tauri/Cargo.toml -- --ignored one_window_is_timed --nocapture
    #[test]
    #[ignore]
    fn one_window_is_timed() {
        let said = fixture();
        let window = 4 * 60 * 16_000;
        let audio: Vec<f32> = said.iter().copied().chain(std::iter::repeat_n(0.0, 3 * 16_000)).cycle().take(window).collect();
        speech(&model(), &[0.0; 16_000]).unwrap(); // load the model first: the time is the check's
        let t = std::time::Instant::now();
        let found = speech(&model(), &audio).unwrap();
        eprintln!("one 4-minute window: {:?}, {} ranges", t.elapsed(), found.len());
    }
}
