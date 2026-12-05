// Run with `pnpm test:unit`. Node strips the types from meetings.ts itself.
import assert from "node:assert/strict";
import test from "node:test";
import { changes, clips, groups, sentText } from "../src/lib/meetings.ts";

const marked = (heard, clean) => changes(heard, clean).filter((c) => c.heard !== undefined).map((c) => [c.text, c.heard]);
const shown = (heard, clean) => changes(heard, clean).map((c) => c.text).join(" ");

test("the cleaned line shows as it is, with each changed run marked with what was heard", () => {
  assert.deepEqual(marked("so um we ship on friday", "So we ship on Friday."), [["So", "so um"], ["Friday.", "friday"]]);
  assert.equal(shown("so um we ship on friday", "So we ship on Friday."), "So we ship on Friday.");
});

test("an unchanged line has nothing marked, and words only taken out don't show", () => {
  assert.deepEqual(changes("ship it now", "ship it now"), [{ text: "ship it now" }]);
  assert.deepEqual(marked("ship uh it", "ship it"), []);
  assert.equal(shown("ship uh it", "ship it"), "ship it");
});

test("a word cleanup added is marked with nothing heard", () => {
  assert.deepEqual(marked("call me at nine", "Call me at 9."), [["Call", "call"], ["9.", "nine"]]);
  assert.deepEqual(marked("ship it", "ship it today"), [["today", ""]]);
  assert.deepEqual(changes("", "Hi."), [{ text: "Hi.", heard: "" }]);
});

const l = (id, speaker, start_ms, end_ms, flags = {}) => ({ id, speaker, start_ms, end_ms, text: `t${id}`, clean: null, muted: false, included: false, hidden: false, ...flags });
const ids = (rows) => rows.map((g) => ("left" in g ? ["left", ...g.left.map((x) => x.id)] : g.lines.map((x) => x.id)));

test("one speaker's lines with short pauses read as one paragraph; a long pause, a new speaker or a minute starts another", () => {
  const rows = groups([
    l(1, "Me", 0, 1000), l(2, "Me", 1500, 3000), l(3, "Me", 5000, 6000), // 2 s pause: new paragraph
    l(4, "Them", 6100, 7000), l(5, "Me", 7100, 8000), // speaker changes
  ]);
  assert.deepEqual(ids(rows), [[1, 2], [3], [4], [5]]);
  const long = Array.from({ length: 70 }, (_, i) => l(i, "Me", i * 1000, i * 1000 + 900));
  assert.deepEqual(groups(long).map((g) => g.lines.length), [60, 10]);
});

test("left-out lines collapse into their own row, and an included line never joins ordinary ones", () => {
  const rows = groups([l(1, "Me", 0, 1000), l(2, "Me", 1100, 2000, { hidden: true }), l(3, "Me", 2100, 3000, { hidden: true }), l(4, "Me", 3100, 4000), l(5, "Me", 4100, 5000, { included: true })]);
  assert.deepEqual(ids(rows), [[1], ["left", 2, 3], [4], [5]]);
});

test("a speaker's clips are their three longest paragraphs, longest first, never a line left out", () => {
  const l = (id, speaker, start_ms, end_ms, hidden = false) => ({ id, speaker, start_ms, end_ms, text: "x", clean: null, muted: hidden, included: false, hidden });
  const lines = [
    l(1, "Ana", 0, 2000), l(2, "Ana", 2500, 6000), // one paragraph, 6 s
    l(3, "Bo", 7000, 30000),
    l(4, "Ana", 31000, 34000), l(5, "Ana", 40000, 41000), l(6, "Ana", 50000, 53000), l(7, "Ana", 60000, 90000, true),
  ];
  assert.deepEqual(clips(lines, "Ana"), [{ start_ms: 0, end_ms: 6000 }, { start_ms: 31000, end_ms: 34000 }, { start_ms: 50000, end_ms: 53000 }]);
  assert.deepEqual(clips(lines, "Bo"), [{ start_ms: 7000, end_ms: 30000 }]);
  assert.deepEqual(clips(lines, "Cy"), []);
});

test("a left-out run splits where the reason changes: muted, then echo", () => {
  const l = (id, extra) => ({ id, speaker: "Me", start_ms: id * 1000, end_ms: id * 1000 + 500, text: "", clean: null, muted: false, included: false, hidden: true, ...extra });
  const rows = groups([l(1, { muted: true }), l(2, { muted: true }), l(3, { echo: true }), l(4, { echo: true }), l(5, { muted: true })]);
  assert.deepEqual(rows.map((r) => r.left.map((x) => x.id)), [[1, 2], [3, 4], [5]]);
});

// #463: the minutes an Endpoint got, out of the audio of both tracks.
test("under a minute sent shows as <1 (AC43)", () => {
  assert.equal(sentText(30_000, 3_600_000), "<1 of 120 min sent");
});

test("each number is rounded to whole minutes and the second is never in hours (AC44)", () => {
  assert.equal(sentText(2_050_000, 7_190_000), "34 of 240 min sent");
});

test("without the meeting's length only the minutes sent show (AC45)", () => {
  assert.equal(sentText(2_040_000, null), "34 min sent");
  assert.equal(sentText(30_000, null), "<1 min sent");
});

test("a record from before #463 has no minutes text", () => {
  assert.equal(sentText(undefined, 3_600_000), undefined);
});
