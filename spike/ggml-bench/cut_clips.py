"""Cut speech clips at pauses, as 16 kHz mono f32 WAVs.

usage: python3 -I cut_clips.py OUT_DIR WAV SPANS [WAV SPANS ...]
SPANS is the output of `ggml-bench speech <vad.bin> WAV`: one `start end` line (seconds) per speech span.
A clip starts and ends in a pause of 0.3 s or more and is at least 75% speech.
Stdlib only; ffmpeg cuts. Prints only clip names and lengths.
"""
import os, subprocess, sys

TARGETS = [2.5, 3, 4, 5, 10, 12, 15, 18, 20, 30, 45, 58]
PAUSE, PAD = 0.3, 0.15


def spans(path):
    return [tuple(map(float, l.split())) for l in open(path) if l.strip()]


def pick(segs, targets, taken):
    """(target, start, end) for each target that fits, not overlapping `taken`."""
    out = []
    starts = [i for i, s in enumerate(segs) if i == 0 or s[0] - segs[i - 1][1] >= PAUSE]
    for t in targets:
        for i in starts:
            fit = None
            for j in range(i, len(segs)):
                a, b = segs[i][0], segs[j][1]
                if b - a > t * 1.1 + 0.5:
                    break
                ends_in_pause = j + 1 == len(segs) or segs[j + 1][0] - b >= PAUSE
                speech = sum(e - s for s, e in segs[i:j + 1])
                if ends_in_pause and abs(b - a - t) <= max(0.5, t * 0.1) and speech / (b - a) >= 0.75 \
                        and all(b <= x or a >= y for x, y in taken):
                    fit = (t, a, b)
                    break
            if fit:
                out.append(fit)
                taken.append(fit[1:])
                break
    return out


def main():
    dest, args = sys.argv[1], sys.argv[2:]
    os.makedirs(dest, exist_ok=True)
    pairs = list(zip(args[::2], args[1::2]))
    n, left = 0, list(TARGETS)
    taken = {wav: [] for wav, _ in pairs}
    # Spread the targets over the files, then give what is left to any file that has it.
    for share in [lambda k: TARGETS[k::len(pairs)], lambda k: list(left)]:
        for k, (wav, sp) in enumerate(pairs):
            for t, a, b in pick(spans(sp), [t for t in share(k) if t in left], taken[wav]):
                left.remove(t)
                n += 1
                name = f"clip{n:02d}.wav"
                subprocess.run(["ffmpeg", "-v", "error", "-y", "-ss", f"{max(0, a - PAD):.2f}", "-to", f"{b + PAD:.2f}", "-i", wav,
                                "-ar", "16000", "-ac", "1", "-c:a", "pcm_f32le", os.path.join(dest, name)], check=True)
                print(name, f"{b - a + 2 * PAD:.1f}s")
    if left:
        print("no clip found for", left)


if __name__ == "__main__":
    main()
