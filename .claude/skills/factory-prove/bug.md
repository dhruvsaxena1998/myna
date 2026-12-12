# A bug

Read for something broken, throwing, failing or slow. The claim is "this loop goes red on the user's bug". The factory's diagnosis stops after step 3 and changes no product code (`.claude/skills/factory/SKILL.md`, *Diagnosis*). Read `GLOSSARY.md` and the ADRs for the area first.

## 1. Build a loop that goes red

The loop is the work: with a pass/fail signal that goes red on this bug, the cause will be found. Without one, reading code finds nothing. Spend most of the effort here. Try, in about this order:

1. a failing test at the seam that reaches the bug (unit, integration, end to end);
2. an HTTP script against a running dev server;
3. a CLI run on a fixture input, diffed against a known-good output;
4. a headless browser script that drives the UI and asserts on the DOM, console or network;
5. a captured trace (a request, a payload, an event log) saved to disk and replayed through the code path;
6. a throwaway harness: the smallest part of the system that runs the bug's code path in one call;
7. a property or fuzz loop over 1000 random inputs, for output that is wrong sometimes;
8. a bisection script that `git bisect run` can drive, when the bug came between two known states;
9. a differential loop: the same input through the old and the new version, outputs diffed;
10. last, a human in the loop: copy [hitl-loop.template.sh](hitl-loop.template.sh), edit its steps, and run it. The user follows its prompts; you read its `KEY=VALUE` output.

Then tighten it: faster (cache setup, narrow the scope), sharper (assert on the symptom, not "didn't crash"), deterministic (pin time, seed the random numbers, isolate the file system and network). For a bug that comes and goes, raise the reproduction rate until it is high enough to debug: run the trigger 100 times, in parallel, under stress, with sleeps that narrow the timing window.

When no loop can be built, stop and say so, with what you tried. Ask the user for access to a setup that reproduces it, a redacted capture (a log, a crash report, a screen recording with times), or leave to add temporary logging in a release build. Form no hypothesis without a loop.

The loop is ready when you can name one command you have already run, with its output, that is red-capable (it drives the bug's code path and asserts the user's exact symptom), deterministic, fast (seconds), and runs without you (a person only through the HITL script).

## 2. Reproduce and minimise

Run it red. Check that it shows the failure the user described, not a nearby one; that it fails on every run, or at the rate you pinned; and capture the exact symptom (the message, the wrong output, the time). Then cut inputs, callers, config, data and steps one at a time, running the loop after each cut, until removing any remaining element turns it green.

## 3. Hypothesise

Write 3 to 5 ranked hypotheses before you test any. Each one predicts: "If X is the cause, changing Y makes the bug go away, and changing Z makes it worse." Sharpen or drop one with no prediction. Show the ranked list to the user, who may know one is ruled out; go on with your ranking when they are away.

## 4. Instrument

Each probe tests one prediction and changes one thing. Prefer a debugger, then logs at the boundaries that tell two hypotheses apart; never log everything. Tag each debug log with one prefix, such as `[DEBUG-a4f2]`, so one `grep` removes them. For slowness, measure a baseline first (a timing harness, a profiler, a query plan), then bisect.

## 5. Fix with a regression test

Find a seam where a test runs the bug as it happens at the call site. A seam too shallow to show it (one caller when the bug needs two) gives false confidence: when no right seam exists, record that as a finding. With one:

1. Turn the minimised repro into a test at that seam and watch it fail. When you forced the red by changing code or a fixture, `diff` against a clean copy to show the change landed.
2. Fix it and watch the test pass.
3. Run the step 1 loop on the original, unminimised case.

## 6. Clean up

The original case no longer goes red, the regression test passes (or the missing seam is recorded), `grep` finds no `[DEBUG-` tag, throwaway code is gone, and the commit or PR names the hypothesis that was right.
