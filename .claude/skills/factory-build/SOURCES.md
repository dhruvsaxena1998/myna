# Sources

`factory-build` is ours. It is built from three skills, rewritten in our words. The model never loads this file.

| Source | From | Licence |
|---|---|---|
| `ponytail` | [DietrichGebert/ponytail](https://github.com/DietrichGebert/ponytail), plugin `ponytail` 5.3.3, `skills/ponytail/` | MIT, (c) 2026 DietrichGebert |
| `karpathy-guidelines` | [multica-ai/andrej-karpathy-skills](https://github.com/multica-ai/andrej-karpathy-skills), plugin 1.0.0, commit `2c60614` | MIT, (c) forrestchang |
| `codebase-design` (+ `DEEPENING.md`, `DESIGN-IT-TWICE.md`) | [mattpocock/skills](https://github.com/mattpocock/skills), plugin 1.3.1 | MIT, (c) 2026 Matt Pocock |

To check an update upstream: diff the new source against the version above and walk its new or changed rules through the tables below.

## Coverage

Every rule of every source, and where it went.

### ponytail

| Rule | Outcome | Where |
|---|---|---|
| Persona: a lazy senior developer; the best code is never written; solve the whole problem with the least new code | kept, merged | `SKILL.md` steps 2 and 6; the persona dropped, the rules carry it |
| End the reply with what you skipped or didn't check, and any risk | kept, optional | `SKILL.md` step 7, by hand only; the factory builder returns its receipt instead |
| Active for the whole session; "stop ponytail", "normal mode"; switch level | dropped | A skill of ours has no session mode: the steps apply when it is loaded |
| Before you write: read the task and the code; list every place the change must reach; check what it could break for users; that is scope, extra features are not | kept | `SKILL.md` step 1 |
| Ladder 1: does it need to exist; name what you skip in one line; a vague request gets the smallest version | kept, merged | `SKILL.md` step 2.1, with karpathy "no features beyond what was asked" |
| Ladder 2: already in this codebase; use it as the code around it does | kept | `SKILL.md` step 2.2 |
| Ladder 3: standard library or platform, unless the project has its own; a house component beats a native widget | kept | `SKILL.md` step 2.3 |
| Ladder 4: an installed dependency; never add one for a few lines | kept | `SKILL.md` step 2.4 |
| Ladder 5: one line a reader gets at a glance | kept | `SKILL.md` step 2.5 |
| Ladder 6: otherwise the minimum code that works | kept | `SKILL.md` step 2.6 |
| Lazy about the solution, never about the change: finish callers, tests, fixtures the change breaks | kept, merged | `SKILL.md` step 1 and *Done when* |
| No abstraction, wrapper, type conversion, option, config, boilerplate or "for later" code | kept, merged | `SKILL.md` step 3, with karpathy "no abstractions for single-use code" |
| Keep values in the form the platform gives you | kept | `SKILL.md` step 3 |
| Deletion beats addition | kept | `SKILL.md` step 6 |
| Keep the codebase's structure: layers, interfaces, conventions | kept, merged | `SKILL.md` step 3, with karpathy "match existing style" |
| The shortest working diff wins, once you know all it must touch | kept, merged | `SKILL.md` step 6 and *Done when* (every place in step 1 changed) |
| A one-liner that needs decoding is not short | kept | `SKILL.md` step 2.5 ("understands at once") |
| Comment only the why, in one line | kept | `SKILL.md` step 3 |
| Bug fix: grep every caller first, fix the root cause once in shared code | kept | `SKILL.md` step 1 |
| Moved or merged code keeps its error handling and validation | kept | `SKILL.md` step 3 |
| Between equal sizes, take the one correct on edge cases | kept | `SKILL.md` step 3 |
| Non-trivial logic leaves one small test or self-check; trivial needs none | kept | `SKILL.md` step 5, which hands off to `factory-test` |
| `shortcut: <the limit>, <when to upgrade>` comment | kept | `SKILL.md` step 3 |
| Never cut: validation at trust boundaries, data-loss error handling, security, accessibility, hardware calibration, what was asked | kept | `SKILL.md` step 4 |
| Level lite: build what was asked, name the smaller option | dropped | One behaviour, no levels: the factory needs the same result each run |
| Level ultra: push back on parts the need does not justify | dropped | Questioning the request belongs to the spec interview (`factory-understand`), before the build |

### karpathy-guidelines

| Rule | Outcome | Where |
|---|---|---|
| Tradeoff: bias toward caution; use judgment on trivial tasks | kept, merged | `SKILL.md` step 5 (a trivial change needs no test) |
| §1 Think before coding: state assumptions, present readings, push back, stop and ask | moved: factory-understand | |
| §2 No features beyond what was asked | kept, merged | `SKILL.md` step 2.1 |
| §2 No abstractions for single-use code | kept, merged | `SKILL.md` step 3 |
| §2 No unrequested flexibility or configurability | kept, merged | `SKILL.md` steps 2.1 and 3 |
| §2 No error handling for impossible scenarios | kept | `SKILL.md` step 3 |
| §2 200 lines that could be 50: rewrite | kept | `SKILL.md` step 6 |
| §2 "Would a senior engineer call this overcomplicated?" | kept, merged | `SKILL.md` step 6 (the same check, stated as a size) |
| §3 Don't improve adjacent code, comments or formatting | kept | `SKILL.md` step 3 |
| §3 Don't refactor what isn't broken | kept, merged | `SKILL.md` step 3 ("change no adjacent code") |
| §3 Match existing style | kept | `SKILL.md` step 3 |
| §3 Mention unrelated dead code, don't delete it | kept | `SKILL.md` step 6 |
| §3 Remove what your change made unused | kept | `SKILL.md` step 6 |
| §3 Don't remove pre-existing dead code unless asked | kept, merged | `SKILL.md` step 6 |
| §3 Every changed line traces to the request | kept | `SKILL.md` *Done when* |
| §4 Goal-driven execution: verifiable goals, a plan with a check per step | moved: factory-test | |

### codebase-design

| Rule | Outcome | Where |
|---|---|---|
| Use the words exactly; avoid "component", "service", "API", "boundary" | kept, disclosed | `design.md` *Words* |
| Module, interface, implementation, depth, seam, adapter, leverage, locality | kept, disclosed | `design.md` *Words* |
| Deep and shallow, with diagrams | kept, disclosed | `design.md` *Words*; the diagrams dropped, the definition carries them |
| Ask: fewer methods, simpler params, hide more | kept, disclosed | `design.md` *Rules* |
| Depth is a property of the interface; internal seams | kept, disclosed | `design.md` *Rules* |
| The deletion test | kept, disclosed | `design.md` *Rules* |
| The interface is the test surface | kept, disclosed | `design.md` *Rules* |
| One adapter is a hypothetical seam, two make a real one | kept, disclosed | `design.md` *Rules* |
| Testability: accept dependencies, return results, small surface (with examples) | kept, disclosed | `design.md` *Rules*; the code examples dropped as known patterns |
| Relationships between the terms | kept, merged | `design.md` *Words* (each definition states its relation) |
| Rejected framings: depth as a line ratio, interface as a keyword, "boundary" | kept, merged | `design.md` *Words* |
| DEEPENING: four dependency categories and how each is tested | kept, disclosed | `design.md` *Dependencies across the seam*, examples changed to this app's |
| DEEPENING: seam discipline (one adapter; internal vs external seams) | kept, merged | `design.md` *Rules* |
| DEEPENING: replace, don't layer: delete old shallow tests; tests survive refactors | kept, disclosed | `design.md` *Dependencies across the seam* |
| DESIGN-IT-TWICE: frame the problem, show it, go on at once | kept, disclosed | `design.md` *Design it twice* step 1 |
| DESIGN-IT-TWICE: 3+ parallel subagents, one constraint each, a technical brief with both vocabularies | kept, disclosed | `design.md` *Design it twice* step 2 |
| DESIGN-IT-TWICE: the five outputs of each subagent | kept, disclosed | `design.md` *Design it twice* step 2 |
| DESIGN-IT-TWICE: show in turn, compare by depth, locality, seam; recommend, maybe a hybrid; be opinionated | kept, disclosed | `design.md` *Design it twice* step 3 |
| — | added | `design.md` header: a module the task doesn't need stays as it is, so deepening never widens a build's scope |

## Licences

MIT License, Copyright (c) 2026 DietrichGebert; MIT License, Copyright (c) forrestchang; and MIT License, Copyright (c) 2026 Matt Pocock. The text of each:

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
