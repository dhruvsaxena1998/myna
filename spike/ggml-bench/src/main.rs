//! Throwaway benchmark for issue #486: Parakeet on ONNX Runtime (CPU) against transcribe.cpp (ggml, Metal).
//! See README.md for how to run it.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const RATE: u32 = 16_000;
const PASSES: usize = 3;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let arg = |i: usize| a.get(i).map(String::as_str).unwrap_or_else(|| panic!("missing argument {i}, see README.md"));
    match arg(0) {
        "ort" => bench(Ort::load(Path::new(arg(1)), Path::new(arg(2))), Path::new(arg(3)), Path::new(arg(4))),
        "gguf" => bench(Gguf::load(Path::new(arg(1))), Path::new(arg(2)), Path::new(arg(3))),
        "idle" => idle(Path::new(arg(1)), Path::new(arg(2)), arg(3).parse().unwrap()),
        "vad" => vad(Path::new(arg(1)), Path::new(arg(2))),
        "speech" => speech(Path::new(arg(1)), Path::new(arg(2))),
        "whisper-bin" => {
            let (mut m, ms) = Gguf::load(Path::new(arg(1)));
            let text = m.run(&clip(Path::new(arg(2))));
            std::fs::write("/tmp/ggml-bench/text-whisper-bin.txt", &text).unwrap();
            println!("transcribe.cpp loaded the whisper .bin in {ms:.0} ms, backend {}; text chars: {}", m.1.backend(), text.len());
        }
        #[cfg(feature = "whisper")]
        "link" => link(Path::new(arg(1)), Path::new(arg(2)), Path::new(arg(3)), a.get(4).map(Path::new)),
        c => panic!("unknown command {c}"),
    }
}

trait Engine {
    fn run(&mut self, pcm: &[f32]) -> String;
}

/// Parakeet TDT v3 on ONNX Runtime CPU, set up as Myna's `runtime.rs` does.
struct Ort(parakeet_rs::ParakeetTDT);

impl Ort {
    fn load(dir: &Path, dylib: &Path) -> (Self, f64) {
        let t = Instant::now();
        let env = parakeet_rs::ort::init_from(dylib).unwrap().with_name("myna").build().unwrap();
        let cfg = parakeet_rs::ExecutionConfig::new().with_environment(env);
        let m = parakeet_rs::ParakeetTDT::from_pretrained(dir, Some(cfg)).unwrap();
        (Ort(m), ms(t.elapsed()))
    }
}

impl Engine for Ort {
    fn run(&mut self, pcm: &[f32]) -> String {
        use parakeet_rs::Transcriber;
        let r = self.0.transcribe_samples(pcm.to_vec(), RATE, 1, Some(parakeet_rs::TimestampMode::Sentences)).unwrap();
        let joined = r.tokens.iter().map(|t| t.text.trim()).collect::<Vec<_>>().join(" ");
        if joined.trim().len() != r.text.trim().len() {
            eprintln!("note: sentence segments have {} chars, the full text {} chars", joined.trim().len(), r.text.trim().len());
        }
        joined
    }
}

/// A transcribe.cpp model and its session, on the default backend (Metal on this Mac).
struct Gguf(transcribe_cpp::Session, transcribe_cpp::Model);

impl Gguf {
    fn load(path: &Path) -> (Self, f64) {
        let t = Instant::now();
        let m = transcribe_cpp::Model::load(path).unwrap();
        let s = m.session().unwrap();
        (Gguf(s, m), ms(t.elapsed()))
    }
}

impl Engine for Gguf {
    fn run(&mut self, pcm: &[f32]) -> String {
        self.0.run(pcm, &transcribe_cpp::RunOptions::default()).unwrap().text.trim().to_string()
    }
}

fn bench<E: Engine>((mut e, load): (E, f64), clips_dir: &Path, out: &Path) {
    let clips = clips(clips_dir);
    println!("load_ms {load:.0} (transcribe.cpp {})", transcribe_cpp::version());
    // The first clip after load is a mid-length one, so it is the same clip for every setup.
    let (name, pcm) = &clips[clips.len() / 2];
    let t = Instant::now();
    e.run(pcm);
    println!("first_clip_ms {:.0} ({name}, {:.1} s)", ms(t.elapsed()), secs(pcm));
    for (_, pcm) in &clips {
        e.run(pcm); // warm-up pass: every clip length once
    }
    let mut all = vec![];
    let mut texts = vec![];
    for (name, pcm) in &clips {
        let mut runs = vec![];
        let mut text = String::new();
        for _ in 0..PASSES {
            let t = Instant::now();
            text = e.run(pcm);
            runs.push(ms(t.elapsed()));
        }
        runs.sort_by(f64::total_cmp);
        println!("clip {name} {:.1}s median_ms {:.0} x_realtime {:.0}", secs(pcm), runs[PASSES / 2], secs(pcm) * 1000.0 / runs[PASSES / 2]);
        all.extend(runs);
        texts.push(format!("{name}\t{text}"));
    }
    all.sort_by(f64::total_cmp);
    println!("all_clips_median_ms {:.0} p95_ms {:.0} runs {}", pct(&all, 0.5), pct(&all, 0.95), all.len());
    std::fs::write(out, texts.join("\n") + "\n").unwrap();
}

/// Loads a model, runs one clip, then sits idle with the model loaded so `top` can count wakeups.
fn idle(model: &Path, clip_path: &Path, secs: u64) {
    let (mut g, _) = Gguf::load(model);
    g.run(&clip(clip_path));
    println!("idle pid {} for {secs} s", std::process::id());
    std::thread::sleep(Duration::from_secs(secs));
}

/// Loads Myna's whisper.cpp Silero VAD file with transcribe.cpp and runs it on a clip.
fn vad(bin: &Path, clip_path: &Path) {
    let m = transcribe_cpp::Model::load(bin).unwrap();
    let mut s = m.vad_session().unwrap();
    let r = s.run(&clip(clip_path), &transcribe_cpp::VadOptions::default()).unwrap();
    println!("transcribe.cpp VAD on the .bin: {} speech segments", r.segments.len());
}

/// Prints the speech spans of a 16 kHz mono s16 WAV as `start end` seconds, for `cut_clips.py`.
fn speech(bin: &Path, wav: &Path) {
    let r = hound::WavReader::open(wav).unwrap();
    assert!(r.spec().sample_rate == RATE && r.spec().channels == 1, "{} is not 16 kHz mono", wav.display());
    let pcm: Vec<f32> = r.into_samples::<i16>().map(|s| s.unwrap() as f32 / 32768.0).collect();
    let m = transcribe_cpp::Model::load(bin).unwrap();
    for s in m.vad_session().unwrap().run(&pcm, &transcribe_cpp::VadOptions::default()).unwrap().segments {
        println!("{:.2} {:.2}", s.start_sample as f64 / RATE as f64, s.end_sample as f64 / RATE as f64);
    }
}

/// One binary with whisper-rs and transcribe-cpp, one call of each.
#[cfg(feature = "whisper")]
fn link(gguf: &Path, vad_bin: &Path, clip_path: &Path, whisper_bin: Option<&Path>) {
    use whisper_rs::{WhisperVadContext, WhisperVadContextParams, WhisperVadParams};
    let pcm = clip(clip_path);
    let mut ctx = WhisperVadContext::new(vad_bin.to_str().unwrap(), WhisperVadContextParams::new()).unwrap();
    let n = ctx.segments_from_samples(WhisperVadParams::new(), &pcm).unwrap().count();
    println!("whisper-rs VAD: {n} segments");
    if let Some(w) = whisper_bin {
        let c = whisper_rs::WhisperContext::new_with_params(w.to_str().unwrap(), Default::default()).unwrap();
        let mut s = c.create_state().unwrap();
        s.full(whisper_rs::FullParams::new(whisper_rs::SamplingStrategy::Greedy { best_of: 1 }), &pcm).unwrap();
        let text: String = s.as_iter().map(|g| g.to_str_lossy().unwrap().into_owned()).collect();
        std::fs::write("/tmp/ggml-bench/text-link-whisper-rs.txt", &text).unwrap();
        println!("whisper-rs full: {} segments, {} chars", s.full_n_segments(), text.trim().len());
    }
    let (mut g, _) = Gguf::load(gguf);
    println!("transcribe-cpp: backend {}, {} chars", g.1.backend(), g.run(&pcm).len());
}

fn clips(dir: &Path) -> Vec<(String, Vec<f32>)> {
    let mut paths: Vec<PathBuf> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).filter(|p| p.extension().is_some_and(|x| x == "wav")).collect();
    paths.sort();
    assert!(!paths.is_empty(), "no clips in {}", dir.display());
    paths.iter().map(|p| (p.file_stem().unwrap().to_string_lossy().into_owned(), clip(p))).collect()
}

/// A 16 kHz mono f32 WAV.
fn clip(p: &Path) -> Vec<f32> {
    let r = hound::WavReader::open(p).unwrap();
    let s = r.spec();
    assert!(s.sample_rate == RATE && s.channels == 1 && s.sample_format == hound::SampleFormat::Float, "{} is not 16 kHz mono f32", p.display());
    r.into_samples::<f32>().map(Result::unwrap).collect()
}

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

fn secs(pcm: &[f32]) -> f64 {
    pcm.len() as f64 / RATE as f64
}

/// Nearest-rank percentile of a sorted list.
fn pct(sorted: &[f64], p: f64) -> f64 {
    sorted[((p * sorted.len() as f64).ceil() as usize).clamp(1, sorted.len()) - 1]
}

#[test]
fn pct_is_nearest_rank() {
    let v: Vec<f64> = (1..=20).map(f64::from).collect();
    assert_eq!((pct(&v, 0.5), pct(&v, 0.95), pct(&[7.0], 0.95)), (10.0, 19.0, 7.0));
}
