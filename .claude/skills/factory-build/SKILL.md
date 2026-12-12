---
name: factory-build
description: The smallest complete code change. Use when you write, fix or refactor code, choose a dependency, or when a request or a diff grows past what the task needs.
---

# Build

1. **Find the scope.** Read the task and the code it touches. List every place the change must reach (callers, tests, fixtures, config, exports) and what it could break for users: data destroyed or exposed, callers that stop working. For a bug, grep every caller first and fix the root cause once, in the shared code. Features nobody asked for are out of scope.
2. **Take the first rung that fully works.** When the task creates a module or changes a module's interface, read [design.md](design.md) first.
   1. Does it need to exist? Skip each feature, option or flexibility nobody asked for, and name it in one line. A vague request gets the smallest version that does the core job.
   2. Is it in this codebase already? Use it the way the code around it does.
   3. Does the platform or the standard library have it? Use it, unless the project has its own: a house component beats a native widget.
   4. Does an installed dependency have it? Use it. Add no dependency for a few lines.
   5. Can it be one line a reader understands at once? Write one line.
   6. Otherwise, write the minimum code that works.
3. **Write it surgically.** No abstraction, wrapper, type conversion, option or "for later" code for one use. Keep values in the form the platform gives them. Handle the errors that can happen, not impossible ones. Match the structure and style around it; change no adjacent code, comment or format. Comment only the reason the code can't show. Mark a known limit `shortcut: <the limit>, <when to upgrade>`. Moved code keeps its error handling and validation. Between options of equal size, take the one correct on edge cases.
4. **Never cut** validation at trust boundaries, error handling that prevents data loss, security, accessibility, hardware calibration, or anything the task asked for.
5. **Check it.** New non-trivial logic (a branch, a loop, a parser, money, security, a new script) gets one small test with the `factory-test` skill.
6. **Clean up.** Remove what your change made unused. Name unrelated dead code; don't delete it. Read the diff: deletion beats addition, and a diff that could be a quarter of its size gets rewritten.
7. **By hand, report.** End your reply with what you skipped or didn't check, and any risk the person must know.

Done when: every place in the step 1 list is changed, every changed line traces to the task, and the step 5 test passes.
