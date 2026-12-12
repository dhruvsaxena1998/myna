---
name: factory-test
description: Tests first, red for the right reason, then green. Use when you write or fix tests, build a feature or fix a bug test-first, or turn a task or acceptance criteria into checks.
---

# Test

1. **Turn the task into checks.** "Add validation" is a test per invalid input; "fix the bug" is a test that reproduces it; "refactor X" is tests that pass before and after. A task of several steps gets a plan with a check after each step. Name tests with `GLOSSARY.md`'s words, and keep to the area's ADRs.
2. **Pick the seam:** the interface a caller uses, where you see the behaviour without reaching inside. By hand, list the seams with what each catches and misses, and agree them with the person first. In the factory, each criterion's `Proved by:` names the test. When the interface itself is in question, read [design.md](../factory-build/design.md) of `factory-build`.
3. **Write one test per criterion:** the given state, the action, the outcome the caller sees. Take the expected value from a source independent of the code: a known literal, a worked example, the spec. A promise against a security hole or data loss gets a fault matrix: one case per failure state. Match the style and helpers of nearby tests. Read [good-tests.md](good-tests.md) before you write a test or a mock.
4. **Stub what doesn't exist yet.** A compile error fails every test in the crate. Add the signature with a body of `todo!()` in Rust or `throw new Error("not built")` in TypeScript, and no behaviour.
5. **See it red for the right reason.** Run only the new tests, with a time limit ([run.md](run.md)). Each must fail because the behaviour is missing. A test failing for another reason (a compile error, a wrong fixture) is broken: fix it. A test that already passes tests nothing new: rewrite it, or record that the code already does it.
6. **Go green** with only enough code to pass. By hand, work in vertical slices: one test, its code, then the next test. Refactor in review, not in this loop.
7. **Keep it frozen.** A test that judges the work never changes to fit the code. When you think it is wrong, stop and tell its owner why.

The factory's test writer adds the `tests.md` table, the sign-off and the freeze commit (`.claude/agents/factory-test-writer.md`).

Done when: every criterion has a test that was red for the right reason before the code and is green after, and every test that passed before still passes.
