// Run with `pnpm test:unit`. The factory's frozen-test check (#524): a frozen test is found by name in its file,
// and any change to its lines, or its removal, is reported.
import assert from "node:assert/strict";
import test from "node:test";
import { block, rows, compare } from "../scripts/frozen-tests.mjs";

const RUST = `fn helper() {}

#[test]
fn ac1_local_pick_never_uploads() {
    let pick = Pick::Local;
    assert!(!uploads(pick));
}

#[test]
fn other() {}
`;
const JS = `test("AC3 pill shows the pick", () => {
  assert.equal(pill(), "Local");
});
`;

test("block finds a Rust test with its attribute and a JS test by its name", () => {
  assert.equal(block(RUST, "ac1_local_pick_never_uploads"), "#[test]\nfn ac1_local_pick_never_uploads() {\n    let pick = Pick::Local;\n    assert!(!uploads(pick));\n}");
  assert.equal(block(JS, "AC3 pill shows the pick"), JS.trimEnd());
  assert.equal(block(RUST, "missing"), null);
});

test("rows reads the Test cells of tests.md and skips rows without a test", () => {
  const md = "---\nfrozen: abc123\nsigned: owner\n---\n\nlead\n\n## Tests\n\n| AC | Check | Test | Red because |\n|---|---|---|---|\n| AC1 | [test] | `src/a.rs`, `ac1_x` | stub |\n| AC2 | [screenshot] | – | – |\n";
  assert.deepEqual(rows(md), { frozen: "abc123", tests: [{ ac: "AC1", file: "src/a.rs", name: "ac1_x" }] });
});

test("compare reports a changed, a removed and an unchanged test", () => {
  const changed = RUST.replace("Pick::Local", "Pick::Cloud");
  assert.deepEqual(compare(RUST, changed, "ac1_local_pick_never_uploads"), "changed");
  assert.deepEqual(compare(RUST, "fn other() {}", "ac1_local_pick_never_uploads"), "removed");
  assert.deepEqual(compare(RUST, RUST.replace("fn helper() {}", "fn helper() { work() }"), "ac1_local_pick_never_uploads"), "same");
  assert.deepEqual(compare(RUST, RUST.replace("#[test]\nfn ac1", "#[test]\n#[ignore]\nfn ac1"), "ac1_local_pick_never_uploads"), "changed");
});
