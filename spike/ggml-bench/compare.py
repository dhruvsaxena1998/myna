"""Word-level edit distance between setups, per clip.

usage: python3 -I compare.py TEXTS_MD NAME=FILE.tsv NAME=FILE.tsv ...
Each TSV has `clip<TAB>text` lines. Prints only counts. Writes the texts side by side to TEXTS_MD (local, private).
Words are compared lowercased, without punctuation.
"""
import itertools, re, sys


def words(s):
    return re.findall(r"[\w']+", s.lower())


def dist(a, b):
    prev = list(range(len(b) + 1))
    for i, x in enumerate(a, 1):
        cur = [i]
        for j, y in enumerate(b, 1):
            cur.append(min(prev[j] + 1, cur[j - 1] + 1, prev[j - 1] + (x != y)))
        prev = cur
    return prev[-1]


assert dist("a b c".split(), "a x c d".split()) == 2


def main():
    out, sets = sys.argv[1], [a.split("=", 1) for a in sys.argv[2:]]
    texts = {n: dict(l.rstrip("\n").split("\t", 1) for l in open(f) if "\t" in l) for n, f in sets}
    names = [n for n, _ in sets]
    clips = sorted(texts[names[0]])
    pairs = list(itertools.combinations(names, 2))
    print("| Clip | Words (" + names[0] + ") | " + " | ".join(f"{a} vs {b}" for a, b in pairs) + " |")
    print("|---" * (2 + len(pairs)) + "|")
    tot = [0] * len(pairs)
    for c in clips:
        d = [dist(words(texts[a].get(c, "")), words(texts[b].get(c, ""))) for a, b in pairs]
        tot = [t + x for t, x in zip(tot, d)]
        print(f"| {c} | {len(words(texts[names[0]][c]))} | " + " | ".join(map(str, d)) + " |")
    allw = sum(len(words(texts[names[0]][c])) for c in clips)
    print(f"| total | {allw} | " + " | ".join(map(str, tot)) + " |")
    with open(out, "w") as f:
        f.write("# Texts per clip (private, local only)\n\n")
        for c in clips:
            f.write(f"## {c}\n\n")
            for n in names:
                f.write(f"- **{n}**: {texts[n].get(c, '')}\n")
            f.write("\n")


if __name__ == "__main__":
    main()
