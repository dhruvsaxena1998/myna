//! On-device model runtimes behind the `Transcriber` and `Diarizer` traits.
//! Audio in is 16 kHz mono f32; times out are seconds from the start of that audio.

use crate::models;
use parakeet_rs::sortformer::{DiarizationConfig, Sortformer};
use parakeet_rs::{ExecutionConfig, ParakeetTDT, ParakeetUnified, TimestampMode};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use transcribe_cpp::{Backend, ModelOptions, RunOptions};

pub const RATE: u32 = 16_000;

#[derive(Debug, Clone, PartialEq, serde::Deserialize)]
pub struct Segment {
    pub start: f32,
    pub end: f32,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, serde::Deserialize)]
pub struct Turn {
    pub start: f32,
    pub end: f32,
    pub speaker: usize,
}

pub trait Transcriber: Send {
    fn transcribe(&mut self, audio: &[f32]) -> Result<Vec<Segment>, String>;
    /// Nudges the next `transcribe` toward these words' spelling. Only Whisper takes one.
    fn bias(&mut self, _words: &str) {}
}

pub trait Diarizer: Send {
    fn diarize(&mut self, audio: &[f32]) -> Result<Vec<Turn>, String>;
}

/// Which runtime runs `m`: as it was added under Advanced, or the catalog's by id.
fn engine(m: &models::Model) -> &str {
    match m.id.as_str() {
        _ if !m.engine.is_empty() => &m.engine,
        "parakeet-tdt-v3" => "parakeet-tdt",
        "parakeet-unified-en" => "parakeet-unified",
        "parakeet-tdt-v3-gguf" => "parakeet-gguf",
        id if id.starts_with("whisper-") => "whisper",
        id => id,
    }
}

/// Loads the speech-to-text model `m` from `models_dir/<id>/`, or from where the user keeps it.
pub fn transcriber(m: &models::Model, models_dir: &Path) -> Result<Box<dyn Transcriber>, String> {
    let dir = models_dir.join(&m.id);
    let err = |e: String| format!("Couldn't load {}: {e}", m.name);
    match engine(m) {
        "parakeet-tdt" => {
            let cfg = ort(models_dir).map_err(err)?;
            Ok(Box::new(Parakeet(ParakeetTDT::from_pretrained(folder(m, models_dir), Some(cfg)).map_err(|e| err(e.to_string()))?)))
        }
        "parakeet-unified" => {
            let cfg = ort(models_dir).map_err(err)?;
            Ok(Box::new(Parakeet(ParakeetUnified::from_pretrained(folder(m, models_dir), Some(cfg)).map_err(|e| err(e.to_string()))?)))
        }
        e @ ("whisper" | "parakeet-gguf") => {
            let path = first_file(m, models_dir);
            let on = |backend| transcribe_cpp::Model::load_with(&path, &ModelOptions { backend, ..Default::default() }).and_then(|g| g.session()).map_err(|e| e.to_string());
            let session = metal_or_cpu(&m.name, || on(Backend::Metal), || on(Backend::Cpu), |line| eprintln!("{line}"))?;
            // No language detects it, as "auto" did on whisper.cpp; transcribe.cpp refuses "auto".
            let language = (!m.language.is_empty()).then(|| m.language.clone());
            Ok(Box::new(Ggml { session, whisper: e == "whisper", language, prompt: String::new() }))
        }
        "apple-speech" => Ok(Box::new(AppleSpeech)),
        "voz" => Ok(Box::new(crate::voz::Voz::load(&dir).inspect_err(|_| models::forget_installed(&dir)).map_err(err)?)),
        _ => Err(format!("{} can't run in Myna yet", m.name)),
    }
}

/// Loads with `metal`, or when that fails with `cpu`, and says so in one line through `log`, so a dictation still gets
/// its text on a Mac where Metal won't start (#490, Q3). Err is the CPU load's reason.
fn metal_or_cpu<T>(name: &str, metal: impl FnOnce() -> Result<T, String>, cpu: impl FnOnce() -> Result<T, String>, log: impl FnOnce(&str)) -> Result<T, String> {
    metal().or_else(|why| {
        let t = cpu().map_err(|e| format!("Couldn't load {name}: {e}"))?;
        log(&format!("{name} runs on the CPU: it couldn't load on Metal ({why})"));
        Ok(t)
    })
}

/// Whisper (30 s windows) and Desert Ant Voz (15 s) read a long clip in short windows themselves, and Voz lost text
/// when cut; every other model, one Myna doesn't know included, reads the whole clip in one call (#490, Q23).
pub fn reads_short_windows(m: &models::Model) -> bool {
    matches!(engine(m), "whisper" | "voz")
}

/// `m` can transcribe while you talk: its dictation is cut at pauses while it records (#518).
pub fn live(m: &models::Model) -> bool {
    engine(m) == "parakeet-gguf"
}

/// Finds the speech in audio, as sample ranges: the bundled speech check in the app (`vad::speech`).
pub type SpeechCheck = Box<dyn Fn(&[f32]) -> Result<Vec<(usize, usize)>, String> + Send>;

/// `t`, the loaded model `m`, behind the cut unless it reads short windows itself (#490, Q23).
pub fn with_cut(m: &models::Model, t: Box<dyn Transcriber>, check: SpeechCheck) -> Box<dyn Transcriber> {
    if reads_short_windows(m) { t } else { Box::new(Cut { model: t, check, log: |line| eprintln!("{line}") }) }
}

/// The longest piece of the cut: 30 s.
const PIECE: usize = 30 * RATE as usize;

/// Where audio of `len` samples is cut, given its speech ranges: pieces of at most 30 s that cover every sample once,
/// in order, each cut in the middle of the longest pause 15 to 30 s after the piece starts, else 5 to 30 s, else at
/// 30 s, and the last piece at least 1 s long (#490, research/long-clip-drops.md, Q22). No ranges means no pauses.
pub fn pieces(len: usize, speech: &[(usize, usize)]) -> Vec<(usize, usize)> {
    let mut ranges: Vec<(usize, usize)> = speech.iter().map(|&(a, b)| (a.min(len), b.min(len))).filter(|(a, b)| a < b).collect();
    ranges.sort();
    // A pause is a gap between two ranges, or between a range and an end of the audio.
    let (mut pauses, mut end) = (Vec::new(), 0);
    for &(a, b) in &ranges {
        pauses.push((end, a));
        end = end.max(b);
    }
    if !ranges.is_empty() {
        pauses.push((end, len));
    }
    pauses.retain(|(a, b)| a < b);
    let mut out = Vec::new();
    let mut start = 0;
    while len - start > PIECE {
        // Only the part of a pause inside the window counts, so a cut is never more than 30 s ahead.
        let best = |from: usize| {
            pauses.iter().map(|&(a, b)| (a.max(start + from), b.min(start + PIECE))).filter(|(a, b)| a < b).max_by_key(|(a, b)| b - a).map(|(a, b)| (a + b) / 2)
        };
        let cut = best(15 * RATE as usize).or_else(|| best(5 * RATE as usize)).unwrap_or(start + PIECE).min(len - RATE as usize);
        out.push((start, cut));
        start = cut;
    }
    out.push((start, len));
    out
}

/// The cut: audio over 30 s goes to the model in pieces cut at pauses, and the texts come back in order with their
/// times in the whole audio (#490). The speech check only places the cuts; every sample is transcribed.
struct Cut {
    model: Box<dyn Transcriber>,
    check: SpeechCheck,
    log: fn(&str),
}

impl Transcriber for Cut {
    fn bias(&mut self, words: &str) {
        self.model.bias(words);
    }

    fn transcribe(&mut self, audio: &[f32]) -> Result<Vec<Segment>, String> {
        if audio.len() <= PIECE {
            return self.model.transcribe(audio); // one call and no retry, as before the cut (Q15)
        }
        let speech = (self.check)(audio).unwrap_or_else(|e| {
            (self.log)(&format!("the cut: the speech check failed ({e}), so the audio is cut every 30 s"));
            Vec::new() // no pauses: a cut every 30 s (Q9)
        });
        let mut out = Vec::new();
        for (a, b) in pieces(audio.len(), &speech) {
            // A piece that fails gets one more try; a second failure fails the whole call (Q12).
            let segs = self.model.transcribe(&audio[a..b]).or_else(|_| self.model.transcribe(&audio[a..b]))?;
            let at = a as f32 / RATE as f32;
            out.extend(segs.into_iter().map(|s| Segment { start: s.start + at, end: s.end + at, ..s }));
        }
        Ok(out)
    }
}

/// Loads the diarization model `m` from `models_dir/<id>/`, or from where the user keeps it.
pub fn diarizer(m: &models::Model, models_dir: &Path) -> Result<Box<dyn Diarizer>, String> {
    let err = |e: String| format!("Couldn't load {}: {e}", m.name);
    match engine(m) {
        "sortformer" => {
            let cfg = ort(models_dir).map_err(err)?;
            let model = Sortformer::with_config(first_file(m, models_dir), Some(cfg), DiarizationConfig::default());
            Ok(Box::new(Sort(model.map_err(|e| err(e.to_string()))?)))
        }
        "who" => {
            let dir = models_dir.join(&m.id);
            Ok(Box::new(crate::who::Who::load(&dir).inspect_err(|_| models::forget_installed(&dir)).map_err(err)?))
        }
        _ => Err(format!("{} can't run in Myna yet", m.name)),
    }
}

/// Loads `m` with its runtime and lets it go: Ok if it runs, else why not.
pub fn check(m: &models::Model, models_dir: &Path) -> Result<(), String> {
    if models::engine_task(engine(m)) == Some("diar") { diarizer(m, models_dir).map(drop) } else { transcriber(m, models_dir).map(drop) }
}

type Loaded = Result<Box<dyn Diarizer>, String>;

/// The diarizer for a meeting: the active model if it's downloaded and loads, else Sortformer.
/// Err says to download one when none is, or why the last one tried didn't load.
pub fn pick_diarizer(active: &str, installed: &dyn Fn(&str) -> bool, load: &dyn Fn(&str) -> Loaded) -> Loaded {
    let mut err = "Download a voice model in Settings › Meeting notes".to_string();
    for id in [active, "sortformer"] {
        if installed(id) {
            match load(id) {
                Ok(d) => return Ok(d),
                Err(e) => err = e,
            }
        }
    }
    Err(err)
}

/// Its first file: in `models/<id>/` (where a download keeps a repo's subfolder), or the file or folder the user added.
fn first_file(m: &models::Model, models_dir: &Path) -> PathBuf {
    if !m.path.is_empty() {
        return PathBuf::from(&m.path);
    }
    models_dir.join(&m.id).join(m.files.first().map_or("", |f| f.path.as_str()))
}

/// The folder a Parakeet model's files are in.
fn folder(m: &models::Model, models_dir: &Path) -> PathBuf {
    let f = first_file(m, models_dir);
    if f.is_dir() { f } else { f.parent().map_or(f.clone(), Path::to_path_buf) }
}

/// ONNX Runtime allows one environment per process; every model shares it.
/// It loads the downloaded library first, and nothing may touch `ort` before that or it panics.
// shortcut: CPU only, try the Core ML execution provider when speed on long meetings matters.
fn ort(models_dir: &Path) -> Result<ExecutionConfig, String> {
    static ENV: Mutex<Option<parakeet_rs::ort::environment::Environment>> = Mutex::new(None);
    let mut env = ENV.lock().unwrap();
    if env.is_none() {
        let lib = models::runtime_dylib(models_dir);
        if !lib.is_file() {
            return Err("ONNX Runtime is missing. Download it again.".into());
        }
        let broken = |e: String| format!("ONNX Runtime didn't start ({e}). Download it again.");
        let builder = parakeet_rs::ort::init_from(&lib).map_err(|e| broken(e.to_string()))?;
        *env = Some(builder.with_name("myna").build().map_err(|e| broken(e.to_string()))?);
    }
    Ok(ExecutionConfig::new().with_environment(env.clone().unwrap()))
}

// shortcut: Parakeet takes about 4 to 5 minutes of audio per call; meetings must chunk before this (story 05).
struct Parakeet<T>(T);

impl<T: parakeet_rs::Transcriber + Send> Transcriber for Parakeet<T> {
    fn transcribe(&mut self, audio: &[f32]) -> Result<Vec<Segment>, String> {
        let r = self.0.transcribe_samples(audio.to_vec(), RATE, 1, Some(TimestampMode::Sentences)).map_err(|e| e.to_string())?;
        Ok(r.tokens.into_iter().map(|t| Segment { start: t.start, end: t.end, text: t.text.trim().to_string() }).collect())
    }
}

/// A Whisper or GGUF Parakeet model on transcribe.cpp (#490). Only Whisper takes the words to remember, as its prompt.
struct Ggml {
    session: transcribe_cpp::Session,
    whisper: bool,
    /// None detects it.
    language: Option<String>,
    prompt: String,
}

impl Transcriber for Ggml {
    fn bias(&mut self, words: &str) {
        if self.whisper {
            self.prompt = words.to_string();
        }
    }

    fn transcribe(&mut self, audio: &[f32]) -> Result<Vec<Segment>, String> {
        let options = RunOptions { language: self.language.clone(), prompt: (!self.prompt.is_empty()).then(|| self.prompt.clone()), ..Default::default() };
        let r = self.session.run(audio, &options).map_err(|e| e.to_string())?;
        // Whisper may end the last segment at the end of its 30 s window, past the audio (job 490, AC4).
        let len = audio.len() as f32 / RATE as f32;
        let secs = |ms: i64| (ms as f32 / 1000.0).min(len);
        Ok(r.segments.into_iter().map(|s| Segment { start: secs(s.t0_ms), end: secs(s.t1_ms), text: s.text.trim().to_string() }).collect())
    }
}

/// macOS holds the model, so there's nothing to load or unload.
struct AppleSpeech;

impl Transcriber for AppleSpeech {
    fn transcribe(&mut self, audio: &[f32]) -> Result<Vec<Segment>, String> {
        crate::apple::transcribe(audio)
    }
}

struct Sort(Sortformer);

impl Diarizer for Sort {
    fn diarize(&mut self, audio: &[f32]) -> Result<Vec<Turn>, String> {
        let segs = self.0.diarize(audio.to_vec(), RATE, 1).map_err(|e| e.to_string())?;
        let secs = |n: u64| n as f32 / RATE as f32;
        Ok(segs.into_iter().map(|s| Turn { start: secs(s.start), end: secs(s.end), speaker: s.speaker_id }).collect())
    }
}

/// Scripted output, so pipeline tests run in milliseconds without model downloads.
#[cfg(test)]
pub struct Fake<T>(pub Vec<T>);

#[cfg(test)]
impl Transcriber for Fake<Segment> {
    fn transcribe(&mut self, _: &[f32]) -> Result<Vec<Segment>, String> {
        Ok(self.0.clone())
    }
}

#[cfg(test)]
impl Diarizer for Fake<Turn> {
    fn diarize(&mut self, _: &[f32]) -> Result<Vec<Turn>, String> {
        Ok(self.0.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_or_unsupported_models_say_so() {
        let empty = tempfile::tempdir().unwrap();
        // Job 490, AC6: every catalog speech-to-text model with files, the GGUF one and both ONNX ones included.
        let ids: Vec<String> = models::all().into_iter().filter(|m| !m.files.is_empty() && models::engine_task(engine(m)) != Some("diar") && engine(m) != "sortformer").map(|m| m.id).collect();
        for id in ["parakeet-tdt-v3-gguf", "parakeet-tdt-v3", "parakeet-unified-en", "whisper-small", "whisper-hinglish-apex"] {
            assert!(ids.iter().any(|i| i == id), "{id} is in the test");
        }
        for id in &ids {
            let m = models::find(id).unwrap();
            let err = transcriber(&m, empty.path()).err().unwrap();
            assert!(err.starts_with(&format!("Couldn't load {}", m.name)), "{id}: {err}");
        }
        assert!(diarizer(&models::find("sortformer").unwrap(), empty.path()).err().unwrap().starts_with("Couldn't load Sortformer"));
        assert_eq!(transcriber(&models::find("voz").unwrap(), empty.path()).err().unwrap(), "Couldn't load Desert Ant Voz: Voz is missing. Download it again.");
        assert_eq!(diarizer(&models::find("parakeet-tdt-v3").unwrap(), empty.path()).err().unwrap(), "Parakeet TDT v3 (ONNX) can't run in Myna yet");
    }

    #[test]
    fn a_missing_or_corrupt_runtime_is_an_error_not_a_crash() {
        let tmp = tempfile::tempdir().unwrap();
        let (parakeet, sortformer) = ("Couldn't load Parakeet TDT v3 (ONNX): ONNX Runtime", "Couldn't load Sortformer: ONNX Runtime");
        let both = |dir: &Path| {
            (transcriber(&models::find("parakeet-tdt-v3").unwrap(), dir).err().unwrap(), diarizer(&models::find("sortformer").unwrap(), dir).err().unwrap())
        };

        let (p, s) = both(tmp.path());
        assert_eq!(p, format!("{parakeet} is missing. Download it again."));
        assert_eq!(s, format!("{sortformer} is missing. Download it again."));

        let lib = models::runtime_dylib(tmp.path());
        std::fs::create_dir_all(lib.parent().unwrap()).unwrap();
        std::fs::write(lib, b"not a dylib").unwrap();
        let (p, s) = both(tmp.path());
        assert!(p.starts_with(&format!("{parakeet} didn't start")) && p.ends_with("Download it again."), "{p}");
        assert!(s.starts_with(&format!("{sortformer} didn't start")) && s.ends_with("Download it again."), "{s}");
    }

    #[test]
    fn the_diarizer_falls_back_to_sortformer_and_says_when_there_is_none() {
        let turn = Turn { start: 0.0, end: 1.0, speaker: 0 };
        let load = |id: &str| -> Loaded {
            if id == "who" { Err("Couldn't load Desert Ant Who".into()) } else { Ok(Box::new(Fake(vec![Turn { speaker: 7, ..turn.clone() }]))) }
        };
        let pick = |active: &str, there: &'static [&'static str]| pick_diarizer(active, &|id| there.contains(&id), &load).map(|mut d| d.diarize(&[]).unwrap()[0].speaker);
        assert_eq!(pick("who", &["who", "sortformer"]), Ok(7), "the active one won't load");
        assert_eq!(pick("who", &["sortformer"]), Ok(7), "the active one isn't downloaded");
        assert_eq!(pick("sortformer", &["sortformer"]), Ok(7));
        assert_eq!(pick("who", &["who"]).err().unwrap(), "Couldn't load Desert Ant Who");
        assert_eq!(pick("who", &[]).err().unwrap(), "Download a voice model in Settings › Meeting notes");
    }

    // Job 490, AC2: whisper-rs and transcribe.cpp each link their own ggml under the same symbol names (#486).
    #[test]
    fn the_app_links_one_copy_of_ggml() {
        let lock = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.lock")).unwrap();
        for name in ["whisper-rs", "whisper-rs-sys"] {
            assert!(!lock.lines().any(|l| l == format!("name = \"{name}\"")), "{name} is in Cargo.lock");
        }
        assert!(lock.lines().any(|l| l == "name = \"transcribe-cpp\""));
    }

    // Job 490, AC7
    #[test]
    fn a_model_that_wont_load_on_metal_runs_on_the_cpu_and_says_so_once() {
        let mut said = Vec::new();
        let t = metal_or_cpu("Parakeet TDT v3", || Err::<u8, _>("no Metal device".into()), || Ok(7), |l| said.push(l.to_string()));
        assert_eq!(t, Ok(7));
        assert_eq!(said.len(), 1, "{said:?}");
        assert!(said[0].contains("Parakeet TDT v3") && said[0].contains("runs on the CPU"), "{said:?}");
    }

    // Job 490, AC8
    #[test]
    fn a_model_that_loads_on_metal_never_tries_the_cpu() {
        let t = metal_or_cpu("Whisper small", || Ok(1), || -> Result<u8, String> { panic!("the CPU was tried") }, |l| panic!("logged {l}"));
        assert_eq!(t, Ok(1));
    }

    // Job 490, AC9
    #[test]
    fn a_model_that_loads_nowhere_gives_the_cpu_loads_reason() {
        let t = metal_or_cpu("Whisper small", || Err::<u8, _>("no Metal device".into()), || Err("bad magic".into()), |_| {});
        assert_eq!(t, Err("Couldn't load Whisper small: bad magic".into()));
    }

    // Job 490, AC27
    #[test]
    fn the_engines_under_advanced_are_unchanged_and_onnx_ones_still_load_on_onnx_runtime() {
        assert_eq!(
            models::ENGINES,
            [("whisper", "stt", "Whisper"), ("parakeet-tdt", "stt", "Parakeet TDT"), ("parakeet-unified", "stt", "Parakeet Unified"), ("sortformer", "diar", "Sortformer")]
        );
        let empty = tempfile::tempdir().unwrap();
        let custom = |engine: &str| models::Model { id: format!("custom-{engine}"), name: "Mine".into(), engine: engine.into(), runtime: true, ..Default::default() };
        let missing = "Couldn't load Mine: ONNX Runtime is missing. Download it again.";
        for engine in ["parakeet-tdt", "parakeet-unified"] {
            assert_eq!(transcriber(&custom(engine), empty.path()).err().unwrap(), missing, "{engine}");
        }
        assert_eq!(diarizer(&custom("sortformer"), empty.path()).err().unwrap(), missing);
    }

    // Job 490, AC49
    #[test]
    fn only_whisper_and_voz_read_short_windows() {
        let custom = |engine: &str| models::Model { id: "custom-x".into(), engine: engine.into(), ..Default::default() };
        let catalog = |id: &str| models::find(id).unwrap();
        for id in ["voz", "whisper-small", "whisper-medium", "whisper-large-v3-turbo", "whisper-large-v3", "whisper-hinglish-apex"] {
            assert!(reads_short_windows(&catalog(id)), "{id}");
        }
        assert!(reads_short_windows(&custom("whisper")));
        for id in ["parakeet-tdt-v3-gguf", "parakeet-tdt-v3", "parakeet-unified-en", "apple-speech"] {
            assert!(!reads_short_windows(&catalog(id)), "{id}");
        }
        for engine in ["parakeet-tdt", "parakeet-unified", "warp"] {
            assert!(!reads_short_windows(&custom(engine)), "{engine}");
        }
        assert!(!reads_short_windows(&models::Model { id: "a-model-from-later".into(), ..Default::default() }));
    }

    // Job 518, AC3
    #[test]
    fn only_parakeet_gguf_can_transcribe_while_you_talk() {
        let catalog = |id: &str| models::find(id).unwrap();
        assert!(live(&catalog("parakeet-tdt-v3-gguf")));
        let whisper: Vec<String> = models::all().into_iter().map(|m| m.id).filter(|id| id.starts_with("whisper-")).collect();
        assert!(whisper.len() >= 5, "given: the catalog's Whisper models: {whisper:?}");
        for id in ["parakeet-tdt-v3", "parakeet-unified-en", "apple-speech", "voz"].into_iter().chain(whisper.iter().map(String::as_str)) {
            assert!(!live(&catalog(id)), "{id}");
        }
        for (engine, ..) in models::ENGINES {
            let custom = models::Model { id: format!("custom-{engine}"), name: "Mine".into(), engine: engine.into(), ..Default::default() };
            assert!(!live(&custom), "added under Advanced on {engine}");
        }
        assert!(!live(&models::Model { id: "a-model-from-later".into(), ..Default::default() }));
    }

    const S: usize = RATE as usize;

    /// Audio whose samples are their own index, so a piece says where it starts.
    fn counting(len: usize) -> Vec<f32> {
        (0..len).map(|i| i as f32).collect()
    }

    type Calls = std::sync::Arc<Mutex<Vec<(usize, usize)>>>;

    /// Notes each call's start sample and length, fails the calls numbered in `fails`, and hears where the piece starts.
    struct Heard {
        calls: Calls,
        fails: Vec<usize>,
        bias: std::sync::Arc<Mutex<String>>,
    }

    impl Transcriber for Heard {
        fn bias(&mut self, words: &str) {
            *self.bias.lock().unwrap() = words.into();
        }
        fn transcribe(&mut self, audio: &[f32]) -> Result<Vec<Segment>, String> {
            let mut calls = self.calls.lock().unwrap();
            let n = calls.len();
            calls.push((audio[0] as usize, audio.len()));
            if self.fails.contains(&n) {
                return Err(format!("call {n} failed"));
            }
            Ok(vec![Segment { start: 0.5, end: 1.0, text: (audio[0] as usize).to_string() }])
        }
    }

    thread_local! {
        static LOGGED: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
    }

    /// The cut around `Heard`, with `check` as the speech check, and the calls it gets.
    fn cut(fails: &[usize], check: SpeechCheck) -> (Cut, Calls) {
        let calls = Calls::default();
        let model = Box::new(Heard { calls: calls.clone(), fails: fails.to_vec(), bias: Default::default() });
        (Cut { model, check, log: |l| LOGGED.with(|v| v.borrow_mut().push(l.to_string())) }, calls)
    }

    fn ranges(r: &[(usize, usize)]) -> SpeechCheck {
        let r = r.to_vec();
        Box::new(move |_| Ok(r.clone()))
    }

    fn never() -> SpeechCheck {
        Box::new(|_| panic!("the speech check ran"))
    }

    // Job 490, AC28
    #[test]
    fn audio_of_30_s_or_less_goes_to_the_model_whole_without_the_speech_check() {
        for len in [S / 4, 10 * S, 30 * S] {
            let (mut c, calls) = cut(&[], never());
            assert_eq!(c.transcribe(&counting(len)).unwrap().len(), 1);
            assert_eq!(*calls.lock().unwrap(), [(0, len)]);
        }
        let (mut c, calls) = cut(&[0], never());
        assert_eq!(c.transcribe(&counting(10 * S)), Err("call 0 failed".into()), "no retry under 30 s (Q15)");
        assert_eq!(calls.lock().unwrap().len(), 1);
    }

    /// A small seeded generator, so the property test runs the same cases each time.
    struct Rng(u64);

    impl Rng {
        fn below(&mut self, n: usize) -> usize {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            (self.0 % n as u64) as usize
        }
    }

    /// Sample `i` is in a pause: no speech range holds it, and there are ranges at all (none means no pauses).
    fn in_pause(len: usize, speech: &[(usize, usize)], i: usize) -> bool {
        !speech.is_empty() && i < len && !speech.iter().any(|&(a, b)| a <= i && i < b)
    }

    // Job 490, AC29, AC30, AC31
    #[test]
    fn the_pieces_cover_every_sample_once_in_order_for_any_audio_and_ranges() {
        let mut rng = Rng(0x490);
        for case in 0..200 {
            let len = 30 * S + 1 + rng.below(10 * 60 * S);
            let speech: Vec<(usize, usize)> = (0..rng.below(25))
                .map(|_| {
                    let a = rng.below(len + S);
                    (a, a + rng.below(40 * S))
                })
                .collect();
            let p = pieces(len, &speech);
            // A range wholly past the end holds no speech of this audio.
            let speech: Vec<(usize, usize)> = speech.iter().map(|&(a, b)| (a.min(len), b.min(len))).filter(|(a, b)| a < b).collect();
            let why = format!("case {case}: len {len}, speech {speech:?}, pieces {p:?}");
            assert_eq!(p[0].0, 0, "{why}");
            assert!(p.windows(2).all(|w| w[0].1 == w[1].0), "{why}");
            assert_eq!(p.last().unwrap().1, len, "{why}");
            assert!(p.iter().all(|&(a, b)| a < b && b - a <= PIECE), "{why}");
            assert!(p.last().map(|(a, b)| b - a).unwrap() >= S, "{why}");
            for &(a, b) in &p[..p.len() - 1] {
                if b == len - S {
                    continue; // moved back so the last piece is 1 s (Q22)
                }
                if b - a == PIECE {
                    // AC31: no pause 5 to 30 s ahead, looked for every 50 ms (a shorter one may slip past this check).
                    assert!(!(a + 5 * S..a + PIECE).step_by(800).any(|i| in_pause(len, &speech, i)), "a pause was skipped: {why}");
                } else {
                    // AC30: the cut is inside a pause, at least 5 s ahead.
                    assert!(in_pause(len, &speech, b) && b >= a + 5 * S, "a cut outside a pause: {why}");
                }
            }
        }
    }

    // Job 490, AC30, AC31: the rule on examples.
    #[test]
    fn a_cut_falls_in_the_longest_pause_15_to_30_s_ahead_else_5_to_30_else_at_30() {
        let len = 70 * S;
        // Pauses at 10-12 s (outside 15-30), 20-21 s and 24-27 s: the longest in 15-30 s wins, cut in its middle.
        let speech = [(0, 10 * S), (12 * S, 20 * S), (21 * S, 24 * S), (27 * S, len)];
        assert_eq!(pieces(len, &speech)[0], (0, 25 * S + S / 2));
        // Only a pause at 8-10 s: 5 to 30 s ahead.
        assert_eq!(pieces(len, &[(0, 8 * S), (10 * S, len)])[0], (0, 9 * S));
        // A pause reaching past 30 s counts only up to 30 s (Q16).
        assert_eq!(pieces(len, &[(0, 26 * S), (40 * S, len)])[0], (0, 28 * S));
        // No pause: every 30 s, and none at all with no ranges.
        assert_eq!(pieces(len, &[(0, len)]), [(0, 30 * S), (30 * S, 60 * S), (60 * S, len)]);
        assert_eq!(pieces(len, &[]), [(0, 30 * S), (30 * S, 60 * S), (60 * S, len)]);
        // 30.01 s: the last piece is 1 s, not 0.01 s (Q22).
        assert_eq!(pieces(30 * S + 160, &[]), [(0, 29 * S + 160), (29 * S + 160, 30 * S + 160)]);
    }

    // Job 490, AC32
    #[test]
    fn each_piece_goes_to_the_model_once_in_order_and_its_times_move_by_its_start() {
        let len = 70 * S;
        let (mut c, calls) = cut(&[], ranges(&[(0, 20 * S), (22 * S, 45 * S), (47 * S, len)]));
        let segs = c.transcribe(&counting(len)).unwrap();
        assert_eq!(*calls.lock().unwrap(), [(0, 21 * S), (21 * S, 25 * S), (46 * S, 24 * S)]);
        assert_eq!(segs.iter().map(|s| s.text.as_str()).collect::<Vec<_>>(), ["0", &(21 * S).to_string(), &(46 * S).to_string()]);
        assert_eq!(segs.iter().map(|s| (s.start, s.end)).collect::<Vec<_>>(), [(0.5, 1.0), (21.5, 22.0), (46.5, 47.0)]);
    }

    // Job 490, AC33
    #[test]
    fn the_words_to_remember_reach_the_model_under_the_cut() {
        let bias = std::sync::Arc::new(Mutex::new(String::new()));
        let model = Box::new(Heard { calls: Calls::default(), fails: vec![], bias: bias.clone() });
        let mut c = with_cut(&models::find("parakeet-tdt-v3-gguf").unwrap(), model, ranges(&[]));
        c.bias("Myna, Tauri");
        assert_eq!(*bias.lock().unwrap(), "Myna, Tauri");
    }

    // Job 490, AC35: the fault matrix on the cut.
    #[test]
    fn a_speech_check_that_fails_or_finds_nothing_gives_a_cut_every_30_s() {
        let len = 75 * S;
        let every_30 = [(0, 30 * S), (30 * S, 30 * S), (60 * S, 15 * S)];
        LOGGED.with(|v| v.borrow_mut().clear());
        let (mut c, calls) = cut(&[], Box::new(|_| Err("no model at /x".into())));
        assert_eq!(c.transcribe(&counting(len)).unwrap().len(), 3);
        assert_eq!(*calls.lock().unwrap(), every_30);
        let logged = LOGGED.with(|v| v.borrow().clone());
        assert_eq!(logged.len(), 1, "{logged:?}");
        assert!(logged[0].contains("speech check failed") && logged[0].contains("no model at /x"), "{logged:?}");
        let (mut c, calls) = cut(&[], ranges(&[]));
        assert_eq!(c.transcribe(&counting(len)).unwrap().len(), 3);
        assert_eq!(*calls.lock().unwrap(), every_30);
    }

    #[test]
    fn a_piece_that_fails_once_is_tried_again_and_kept_once() {
        let len = 75 * S;
        let starts = ["0", "480000", "960000"];
        // Call numbers: the first piece is call 0, a middle one call 1, the last call 2.
        for (fail, again) in [(0, [0, 0, 30, 60]), (1, [0, 30, 30, 60]), (2, [0, 30, 60, 60])] {
            let (mut c, calls) = cut(&[fail], ranges(&[]));
            let segs = c.transcribe(&counting(len)).unwrap();
            assert_eq!(segs.iter().map(|s| s.text.as_str()).collect::<Vec<_>>(), starts, "piece {fail}");
            assert_eq!(calls.lock().unwrap().iter().map(|c| c.0 / S).collect::<Vec<_>>(), again, "piece {fail}");
        }
    }

    #[test]
    fn a_piece_that_fails_twice_fails_the_whole_call_and_stops_there() {
        let len = 75 * S;
        for (piece, sent) in [(0, 2), (1, 3), (2, 4)] {
            let (mut c, calls) = cut(&[piece, piece + 1], ranges(&[]));
            assert_eq!(c.transcribe(&counting(len)), Err(format!("call {} failed", piece + 1)), "piece {piece}");
            assert_eq!(calls.lock().unwrap().len(), sent, "no later piece goes to the model: piece {piece}");
        }
    }

    // Job 490, AC50
    #[test]
    fn a_model_that_reads_short_windows_gets_long_audio_whole_and_others_get_pieces() {
        let len = 75 * S;
        for (id, want) in [("whisper-small", vec![(0, len)]), ("voz", vec![(0, len)]), ("parakeet-tdt-v3-gguf", vec![(0, 30 * S), (30 * S, 30 * S), (60 * S, 15 * S)])] {
            let calls = Calls::default();
            let model = Box::new(Heard { calls: calls.clone(), fails: vec![], bias: Default::default() });
            let check = if want.len() == 1 { never() } else { ranges(&[]) };
            with_cut(&models::find(id).unwrap(), model, check).transcribe(&counting(len)).unwrap();
            assert_eq!(*calls.lock().unwrap(), want, "{id}");
        }
    }

    #[test]
    fn fakes_return_their_script() {
        let seg = Segment { start: 0.0, end: 1.0, text: "hi".into() };
        let mut t: Box<dyn Transcriber> = Box::new(Fake(vec![seg.clone()]));
        assert_eq!(t.transcribe(&[]).unwrap(), [seg]);
        let turn = Turn { start: 0.0, end: 1.0, speaker: 0 };
        let mut d: Box<dyn Diarizer> = Box::new(Fake(vec![turn.clone()]));
        assert_eq!(d.diarize(&[]).unwrap(), [turn]);
    }

    // Slow tests: real models on a 9 s fixture (two macOS `say` voices, switch at ~4.6 s).
    // Run with `cargo test --release -- --ignored`. Models come from MYNA_MODELS or the app's models folder.

    const SAID: &str = "The quarterly report is ready. Sales grew in every region except the north. \
                        Thanks. Let's review the numbers on Monday and plan the next steps.";

    fn models_dir() -> PathBuf {
        std::env::var_os("MYNA_MODELS").map(PathBuf::from).unwrap_or_else(|| {
            PathBuf::from(std::env::var_os("HOME").unwrap()).join("Library/Application Support/Myna/models")
        })
    }

    fn fixture() -> Vec<f32> {
        let r = hound::WavReader::open(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/two-speakers.wav")).unwrap();
        assert_eq!((r.spec().sample_rate, r.spec().channels), (RATE, 1));
        r.into_samples::<i16>().map(|s| s.unwrap() as f32 / 32768.0).collect()
    }

    fn words(s: &str) -> Vec<String> {
        s.split_whitespace()
            .map(|w| w.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_lowercase())
            .filter(|w| !w.is_empty())
            .collect()
    }

    /// Word error rate: word-level edit distance over the reference length.
    fn wer(reference: &str, heard: &str) -> f32 {
        let (r, h) = (words(reference), words(heard));
        let mut row: Vec<usize> = (0..=h.len()).collect();
        for (i, rw) in r.iter().enumerate() {
            let mut prev = row[0];
            row[0] = i + 1;
            for (j, hw) in h.iter().enumerate() {
                let cur = (prev + (rw != hw) as usize).min(row[j] + 1).min(row[j + 1] + 1);
                prev = row[j + 1];
                row[j + 1] = cur;
            }
        }
        row[h.len()] as f32 / r.len() as f32
    }

    #[test]
    fn wer_counts_edits() {
        assert_eq!(wer("the cat sat", "The cat, sat."), 0.0);
        assert_eq!(wer("the cat sat", "the dog sat down"), 2.0 / 3.0);
    }

    fn transcribes_the_fixture(id: &str) {
        let mut t = transcriber(&models::find(id).unwrap(), &models_dir()).unwrap();
        let audio = fixture();
        let segs = t.transcribe(&audio).unwrap();
        let heard = segs.iter().map(|s| s.text.as_str()).collect::<Vec<_>>().join(" ");
        let wer = wer(SAID, &heard);
        assert!(wer < 0.2, "{id} heard: {heard}");
        // Job 490, AC4, AC21: times inside the audio, in order.
        let secs = audio.len() as f32 / RATE as f32;
        assert!(!segs.is_empty() && segs.iter().all(|s| 0.0 <= s.start && s.start < s.end && s.end <= secs), "{id}: {segs:?}");
        assert!(segs.windows(2).all(|w| w[0].start <= w[1].start), "{id}: {segs:?}");
        eprintln!("{id}: WER {wer:.3}, {} segments", segs.len());
    }

    /// Job 490, AC52: a Whisper model on transcribe.cpp handles audio longer than its 30 s window in one run, so it
    /// needs no cut (Q26).
    fn reads_long_audio_itself(id: &str) {
        let m = models::find(id).unwrap();
        let g = transcribe_cpp::Model::load(first_file(&m, &models_dir())).unwrap();
        assert!(g.supports(transcribe_cpp::Feature::LongForm), "{id}");
        eprintln!("{id}: LongForm");
    }

    #[test]
    #[ignore = "slow: needs the downloaded GGUF Parakeet model"]
    fn parakeet_transcribes() {
        transcribes_the_fixture("parakeet-tdt-v3-gguf");
    }

    // Job 482, AC28: the first run of the clip after a fresh load, without and with a warm-up on 1.5 s of silence
    // first. The last load runs without a warm-up again, so the in-process order can't favour the warm-up.
    #[test]
    #[ignore = "slow: needs the downloaded GGUF Parakeet model"]
    fn a_warm_up_speeds_up_the_first_run_after_a_load() {
        let m = models::find("parakeet-tdt-v3-gguf").unwrap();
        let audio = fixture();
        let timed = |f: &mut dyn FnMut()| {
            let at = std::time::Instant::now();
            f();
            at.elapsed().as_millis()
        };
        for warm in [false, true, false] {
            let mut t = None;
            let load = timed(&mut || t = Some(transcriber(&m, &models_dir()).unwrap()));
            let mut t = t.unwrap();
            let warm_up = if warm { timed(&mut || drop(t.transcribe(&[0.0; crate::session::WARM_UP]).unwrap())) } else { 0 };
            let first = timed(&mut || drop(t.transcribe(&audio).unwrap()));
            eprintln!("warm-up {warm}: load {load} ms, warm-up {warm_up} ms, first run {first} ms");
        }
    }

    #[test]
    #[ignore = "slow: needs the downloaded ONNX Parakeet models"]
    fn onnx_parakeet_transcribes() {
        transcribes_the_fixture("parakeet-tdt-v3");
        transcribes_the_fixture("parakeet-unified-en");
    }

    #[test]
    #[ignore = "slow: needs the downloaded Whisper models"]
    fn whisper_transcribes() {
        for id in ["whisper-small", "whisper-medium", "whisper-large-v3-turbo", "whisper-large-v3"] {
            transcribes_the_fixture(id);
            reads_long_audio_itself(id);
        }
    }

    #[test]
    #[ignore = "slow: needs the downloaded Whisper Hinglish model"]
    fn whisper_hinglish_transcribes() {
        // Told it hears English, as Oriserve's card says: English speech comes out as English.
        transcribes_the_fixture("whisper-hinglish-apex");
        reads_long_audio_itself("whisper-hinglish-apex");
    }

    #[test]
    #[ignore = "slow: downloads Voz through its SDK (macOS 15+)"]
    fn voz_transcribes() {
        crate::voz::download(&models_dir().join("voz"), |_| {}).unwrap();
        transcribes_the_fixture("voz");
    }

    #[test]
    #[ignore = "slow: needs macOS 26 and Apple's model for the Mac's language"]
    fn apple_speech_transcribes() {
        transcribes_the_fixture("apple-speech");
    }

    #[test]
    #[ignore = "slow: needs the downloaded Sortformer model"]
    fn sortformer_tells_the_two_voices_apart() {
        tells_the_two_voices_apart("sortformer");
    }

    #[test]
    #[ignore = "slow: downloads Who through its SDK (macOS 15+)"]
    fn who_tells_the_two_voices_apart() {
        crate::who::download(&models_dir().join("who"), |_| {}).unwrap();
        tells_the_two_voices_apart("who");
    }

    fn tells_the_two_voices_apart(id: &str) {
        let turns = diarizer(&models::find(id).unwrap(), &models_dir()).unwrap().diarize(&fixture()).unwrap();
        let at = |t: f32| turns.iter().find(|s| s.start <= t && t <= s.end).map(|s| s.speaker);
        let (first, second) = (at(2.0), at(7.0));
        assert!(first.is_some() && second.is_some() && first != second, "{turns:?}");
    }
}
