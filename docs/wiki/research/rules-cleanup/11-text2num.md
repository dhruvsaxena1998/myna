# text2num for spoken numbers

Checked 2026-11-03 against `fixtures/parakeet/07-numbers.txt` and hand-written cases (scratch project in /tmp, `replace_numbers_in_text(text, &Language::english(), 10.0)`).

## The crate

- text2num 2.8.0, MIT, allo-media, updated 2026-08-21, ~22k recent downloads. Deps: bitflags, daachorse, phf. No AI, `no_std` capable.
- English, Danish, Dutch, Spanish, Portuguese, German, Italian, French.
- Threshold: isolated cardinals and ordinals below it stay as words (10 → "five minutes", "first two" stay).

## Speed

2,500 words in 1.7 ms (release, M-series), so a typical dictation of under 200 words takes about 0.1 ms. Not a concern.

## What it gets right

- "twenty five servers" → "25 servers"; "one thousand two hundred fifty dollars and fifty cents" → "1250 dollars and 50 cents"; "fifteen percent" → "15 percent"; "two point four" → "2.4".
- Leaves "the one I want", "two of us", "no one", "a one off", "four oh four", "at nine" alone.

## What it gets wrong or doesn't do

- Years: "twenty twenty seven" → "20 27".
- Times: "four thirty pm" → "4 30 pm".
- Phone digits: "four one five five five five zero one three four" → "4 1 5 5 5 5 01 3 4".
- Versions: "two point four point one" → "2.4 point one".
- Decades: "nineteen nineties" → "19 nineties".
- "a hundred things" → "a 100 things".
- No symbols: "percent" and "dollars" stay words.
- Ordinal dates: "March third" stays (below threshold).
- Parakeet's mishearings ("to five servers" for "twenty five") can't be fixed by any rule.

## Hand-written rules instead

Speed is the same either way (one linear token pass, microseconds). The cost is code and tests:

- Cardinal parser (words → number, scales, "and", decimals, ordinals): ~150–250 lines plus tests. This is what text2num already does well.
- Each context pattern on top (year pairs, clock times, phone digit runs, versions, decades, percent/currency symbols, "a hundred"): ~30–80 lines plus table tests each; ~7 patterns ≈ 300–500 lines.
- Total if fully hand-written: ~600–1,000 lines with tests. Using text2num for the cardinal parsing halves that, but its output then needs post-patterns ("20 27" → "2027") that fight its tokenisation.
