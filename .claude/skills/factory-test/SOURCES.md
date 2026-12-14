# Sources

`factory-test` is ours. It is built from two skills and this repo's own test rules, rewritten in our words. The model never loads this file.

| Source | From | Licence |
|---|---|---|
| `tdd` (+ `tests.md`, `mocking.md`) | [mattpocock/skills](https://github.com/mattpocock/skills), plugin 1.3.1 | MIT, (c) 2026 Matt Pocock |
| `karpathy-guidelines` §4 | [multica-ai/andrej-karpathy-skills](https://github.com/multica-ai/andrej-karpathy-skills), plugin 1.0.0, commit `2c60614` | MIT, (c) forrestchang |
| The factory's tests-first rules | this repo: `.claude/agents/factory-test-writer.md`, `.claude/skills/factory/SKILL.md` step 3c (#523) | ours |
| This repo's test facts | this repo: `AGENTS.md` *Tests*, `.claude/factory/config.md` *Gate* | ours |

To check an update upstream: diff the new source against the version above and walk its new or changed rules through the tables below.

## Coverage

Every rule of every source, and where it went.

### tdd

| Rule | Outcome | Where |
|---|---|---|
| TDD is the red-green loop; the sections apply on every cycle | kept | `SKILL.md` steps 5 and 6 |
| Read `GLOSSARY.md` so test names use the domain words; respect the area's ADRs | kept | `SKILL.md` step 1 |
| A good test checks behaviour through public interfaces, reads like a spec, survives refactors | kept, disclosed | `good-tests.md` header |
| A seam is the public boundary you test at; tests never reach internals | kept, merged | `SKILL.md` step 2, with the seam of `factory-build/design.md` |
| Test only at seams agreed with the user first; one line each on what it catches and misses | kept | `SKILL.md` step 2, by hand; in the factory the spec's `Proved by:` is the agreed seam |
| When the interface shape is in question, use `codebase-design` | kept | `SKILL.md` step 2, now `factory-build/design.md` |
| Anti-pattern: implementation-coupled tests | kept, disclosed | `good-tests.md` *Bad tests* |
| Anti-pattern: tautological tests; expected values from an independent source | kept, merged | `SKILL.md` step 3 and `good-tests.md` *Bad tests* |
| Anti-pattern: horizontal slicing; work in vertical slices, each test a tracer bullet | kept, disclosed | `SKILL.md` step 6 and `good-tests.md` *Bad tests*, by hand only: the factory's acceptance tests come from stated criteria, not from guesses, so the factory writes them first on purpose |
| Red before green; only enough code to pass; no speculative features | kept | `SKILL.md` steps 5 and 6 |
| One slice at a time | kept, merged | `SKILL.md` step 6 |
| Refactoring is not part of the loop; it belongs to review | kept | `SKILL.md` step 6 |
| tests.md: good tests are integration-style, test caller behaviour, use the public API, survive refactors, describe what not how, one logical assertion | kept, disclosed | `good-tests.md` *A good test* |
| tests.md: red flags: internal mocks, private methods, call counts or order, breaks on refactor, name says how, verifies outside the interface | kept, disclosed | `good-tests.md` *Bad tests* |
| tests.md: the code examples | kept, shortened | `good-tests.md`: one good example and the tautology pair; the others are described in words |
| mocking.md: mock at system boundaries only (external APIs, sometimes the database, time and randomness, sometimes the file system) | kept, disclosed | `good-tests.md` *Mocks* |
| mocking.md: don't mock your own modules or internal collaborators | kept, disclosed | `good-tests.md` *Mocks* |
| mocking.md: dependency injection, with example | kept, disclosed | `good-tests.md` *Mocks*; the example dropped as a known pattern |
| mocking.md: SDK-style functions over a generic fetcher, and why | kept, disclosed | `good-tests.md` *Mocks* |

### karpathy-guidelines

| Rule | Outcome | Where |
|---|---|---|
| §1 Think before coding | moved: factory-understand | |
| §2 Simplicity first, §3 Surgical changes | moved: factory-build | |
| §4 Turn tasks into verifiable goals: validation, bug, refactor examples | kept | `SKILL.md` step 1 |
| §4 A multi-step task states a plan with a check per step | kept | `SKILL.md` step 1 |
| §4 Strong criteria let you loop alone; weak ones need clarification | kept, merged | `SKILL.md` step 1 (every goal becomes a check) and *Done when* |

### The factory's tests-first rules

| Rule | Outcome | Where |
|---|---|---|
| Test what the criterion says, not what is easy to test | kept, merged | `SKILL.md` step 3 |
| One test per criterion: the state, the action, the outcome the caller sees | kept | `SKILL.md` step 3 |
| The test file and name come from `Proved by:` | kept | `SKILL.md` step 2 |
| Security or data-loss *Must never happen* items get a fault-matrix or property test, one case per failure state | kept | `SKILL.md` step 3 |
| Match the style and helpers of nearby tests | kept | `SKILL.md` step 3 |
| Stubs: `todo!()` or `throw new Error("not built")`, so the crate compiles; a stub has no behaviour | kept | `SKILL.md` step 4 |
| Run only the new tests, with a time limit | kept | `SKILL.md` step 5, `run.md` |
| Red for the right reason; a test failing for another reason is broken; one that passes is rewritten or marked `already true` | kept | `SKILL.md` step 5 |
| Tests that passed before still pass, stubs included | kept | `SKILL.md` *Done when* |
| Never change a frozen test; when it looks wrong, stop and say why | kept | `SKILL.md` step 7 |
| `[reading]`, `[screenshot]`, `[after apply]` criteria get no test | left in place | `factory-test-writer.md`: factory only |
| The `tests.md` table, the commit message, the `events.md` line, the receipt | left in place | `factory-test-writer.md`; `SKILL.md` names the test writer |
| Sign-off by owner or reviewer, the freeze commit, a ruling on a frozen test | left in place | `factory/stages/3c-tests.md`, `factory-test-writer.md` |

### This repo's test facts

| Rule | Outcome | Where |
|---|---|---|
| Rust tests run with a time limit (Bash `timeout` or background with Monitor; macOS has no `timeout`); a run at the limit is a hung test | kept | `run.md` *Traps* |
| Never hold the database `Mutex` while calling code that takes it | kept | `run.md` *Traps* |
| Report every process left running | kept | `run.md` *Traps* |
| A red Playwright test fails in seconds: `actionTimeout` is 5 s; don't raise a timeout to wait for what isn't built | added | `run.md` *Traps* |
| Before done: Rust tests, `pnpm check`, clippy | kept, pointer | `run.md` points to `AGENTS.md` *Tests* |
| The gate's checks and deadlines | kept, pointer | `run.md` points to `config.md` *Gate*, so the list stays in one place |
| Where each kind of test lives and how to run some of them | added | `run.md` *Where tests live* |

## Licences

MIT License, Copyright (c) 2026 Matt Pocock; and MIT License, Copyright (c) forrestchang. The text of each:

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
