// Run with `pnpm test:unit`. Node strips the types from pillState.ts itself (#517, AC27 and AC28).
import assert from "node:assert/strict";
import test from "node:test";
import { shown } from "../src/lib/pillState.ts";

// The input of shown(): the page's values. `dictation` is today's `pill` while it shows (else null); `ask` is the
// thumbs question; `meeting` is `{ started, words, muted }`; `call`, `choice` and `notes` are the page's own values.
const NOW = 1_000_000;
const base = { dictation: null, ask: null, meeting: null, call: null, choice: null, notes: null, showPill: true, mini: false, paused: false, stopAsk: false };
const DICTATION = {
  none: [{}, null],
  Listening: [{ dictation: { state: "listening", hold: true, key: "Alt+Space", limit: 300 } }, "listening"],
  Writing: [{ dictation: { state: "writing" } }, "writing"],
  "Cleaning up": [{ dictation: { state: "cleaning" } }, "cleaning"],
  Added: [{ dictation: { state: "added" } }, "added"],
  "Added without cleanup": [{ dictation: { state: "fallback", reason: "Timed out" } }, "fallback"],
  Error: [{ dictation: { state: "error", title: "No speech model", hint: "Download one" } }, "error"],
  Ask: [{ dictation: { state: "added" }, ask: { trace: 7, rated: null } }, "ask"],
  "Ask after Added without cleanup": [{ dictation: { state: "fallback", reason: "Timed out" }, ask: { trace: 7, rated: null } }, "ask"],
};
const MEETING = {
  none: [{}, null],
  "Call detected": [{ call: { state: "offer", title: "Meeting detected", label: "Call in Chrome" } }, "detected"],
  Recording: [{ meeting: { started: NOW, words: "Mic live", muted: false } }, "recording"],
  "Stop?": [{ meeting: { started: NOW, words: "Mic live", muted: false }, stopAsk: true }, "recording"],
  Paused: [{ meeting: { started: NOW, words: "", muted: false }, paused: true }, "recording"],
  Hidden: [{ meeting: { started: NOW, words: "", muted: false }, mini: true }, "recording"],
  "Call ended": [{ meeting: { started: NOW, words: "", muted: false }, call: { state: "ending", at: NOW + 30_000 } }, "ending"],
  Transcribe: [{ choice: { id: 1, at: NOW + 10_000, default: "local", name: "Whisper", off: true, skip: true } }, "stt-ask"],
  "Writing up notes": [{ notes: { id: 1, state: "transcribing", progress: 0.4, error: null } }, "notes"],
  "Notes saved": [{ notes: { id: 1, state: "done", progress: 1, error: null } }, "notes-saved"],
  "Notes failed": [{ notes: { id: 1, state: "failed", progress: 0, error: "It broke" } }, "notes-failed"],
};

test("each pair of a dictation state and a meeting state", () => {
  for (const [dName, [dInput, dState]] of Object.entries(DICTATION))
    for (const [mName, [mInput, mState]] of Object.entries(MEETING)) {
      const got = shown({ ...base, ...mInput, ...dInput });
      const want = dState ?? mState;
      assert.equal(got?.state ?? null, want, `${dName} over ${mName}`);
    }
});

test("AC27: the Ask after Added without cleanup carries the fallback's reason, and the Ask its rating", () => {
  const afterFallback = shown({ ...base, ...DICTATION["Ask after Added without cleanup"][0], ask: { trace: 7, rated: "down" } });
  assert.equal(afterFallback.state, "ask");
  assert.equal(afterFallback.reason, "Timed out");
  assert.equal(afterFallback.rated, "down");
  const plain = shown({ ...base, ...DICTATION.Ask[0] });
  assert.equal(plain.rated, null);
  assert.ok(!plain.reason);
});

test("AC27: the recording's flags pass through as they are given", () => {
  const got = shown({ ...base, meeting: { started: NOW, words: "x", muted: true }, paused: true, stopAsk: true });
  assert.equal(got.state, "recording");
  assert.equal(got.paused, true);
  assert.equal(got.muted, true);
  assert.equal(got.stopAsk, true);
});

test("AC27: the order of the meeting states with no dictation", () => {
  const recording = { meeting: { started: NOW, words: "", muted: false } };
  const call = { state: "offer", title: "Meeting detected", label: "Call in Chrome" };
  const choice = { id: 1, at: NOW + 1000, default: "local", name: null, off: false, skip: false };
  const notes = { id: 1, state: "done", progress: 1, error: null };
  assert.equal(shown({ ...base, ...recording, call: { state: "ending", at: NOW + 5000 }, choice, notes }).state, "ending");
  assert.equal(shown({ ...base, ...recording, call, choice, notes }).state, "recording");
  assert.equal(shown({ ...base, call, choice, notes }).state, "detected");
  assert.equal(shown({ ...base, choice, notes }).state, "stt-ask");
  assert.equal(shown({ ...base, notes }).state, "notes-saved");
  assert.equal(shown({ ...base }), null);
});

test("showPill off hides the recording and keeps the call ending and the question", () => {
  const off = { ...base, showPill: false };
  assert.equal(shown({ ...off, meeting: { started: NOW, words: "", muted: false } }), null);
  assert.equal(shown({ ...off, meeting: { started: NOW, words: "", muted: false }, mini: true }), null);
  assert.equal(shown({ ...off, meeting: { started: NOW, words: "", muted: false }, call: { state: "ending", at: NOW + 30_000 } }).state, "ending");
  assert.equal(shown({ ...off, ...MEETING.Transcribe[0] }).state, "stt-ask");
});
