# Sources

`factory-prove` is ours. It is built from three skills and the factory's probe method, rewritten in our words. The model never loads this file.

| Source | From | Licence |
|---|---|---|
| `research` | [mattpocock/skills](https://github.com/mattpocock/skills), plugin 1.3.1 | MIT, (c) 2026 Matt Pocock |
| `prototype` (+ `LOGIC.md`, `UI.md`) | [mattpocock/skills](https://github.com/mattpocock/skills), plugin 1.3.1 | MIT, (c) 2026 Matt Pocock |
| `diagnosing-bugs` (+ `scripts/hitl-loop.template.sh`) | [mattpocock/skills](https://github.com/mattpocock/skills), plugin 1.3.1 | MIT, (c) 2026 Matt Pocock |
| factory probe method | this repo, `.claude/agents/factory-prover.md` | ours |

`hitl-loop.template.sh` is copied unchanged from `diagnosing-bugs`. The prover keeps its own pack, events and receipt rules; this skill holds only the method.

To check an update upstream: diff the new source against the version above and walk its new or changed rules through the tables below.

## Coverage

Every rule of every source, and where it went.

### Factory probe method

| Rule | Outcome | Where |
|---|---|---|
| Write the smallest probe that can prove the assumption wrong | kept | `SKILL.md` step 2 |
| Pick prototype, research or a diagnosis loop by the kind of claim | kept | `SKILL.md` step 1 |
| Probes under `.scratch/probes/`; one that must compile in the test folders stays there only while it runs | kept | `SKILL.md` step 2 |
| Run with a time limit; more than once when timing matters | kept | `SKILL.md` step 3 |
| Record the command, the deciding output and the result | kept | `SKILL.md` step 4 |
| A `settled` item whose `file:line` disagrees is probed | kept | `SKILL.md` step 1 |
| Results `holds`, `wrong` (what is true instead, what it touches), `unproven` (why, what would decide it) | kept | `SKILL.md` step 4 |
| Don't change the spec; a bad result goes back | kept | `SKILL.md` step 4 |
| Delete every probe, stop every process, `git status` clean, commit no probe | kept | `SKILL.md` step 5, *Done when* |

### research

| Rule | Outcome | Where |
|---|---|---|
| Run the research in a background agent | kept | `research.md` step 1 |
| Primary sources only; follow each claim to its owner | kept | `research.md` step 2 |
| One Markdown file, each claim cited | kept | `research.md` step 3 |
| Save it where the repo keeps notes, or say where | kept, made concrete | `research.md` step 4 |

### prototype

| Rule | Outcome | Where |
|---|---|---|
| A prototype is throwaway code that answers one question | kept | `prototype.md` lead |
| Pick logic or UI by the question | kept | `prototype.md` lead |
| Ambiguous and user away: pick by the surrounding code, state the assumption | kept | `prototype.md` lead |
| Throwaway and marked, next to its code, the project's routing | kept, made concrete (SvelteKit) | `prototype.md` rule 2 |
| Trivial to run | kept | `prototype.md` rule 3 |
| No persistence; a scratch store named to wipe | kept | `prototype.md` rule 4 |
| Skip the polish: no tests, error handling or abstractions | kept | `prototype.md` rule 5 |
| Surface the state after each action | kept | `prototype.md` rule 6 |
| Capture: fold the decision in, prototype to a throwaway branch with a pointer, record the verdict | kept | `prototype.md` rule 8 |
| Local change: delete the prototype files after the commit | kept | `prototype.md` rule 8 |

### LOGIC

| Rule | Outcome | Where |
|---|---|---|
| When it fits: state, transitions, data shape | kept | `prototype.md` lead |
| State the question visibly at the top | kept, merged | `prototype.md` rule 1 |
| Logic in one pure module; pick reducer, machine, functions or class by the question | kept | `prototype.md` *Logic* |
| One HTML file, inline, no framework, bundler or server | kept | `prototype.md` *Logic* |
| Domain language for a non-developer | kept | `prototype.md` *Logic* |
| Layout: title, state panel, free-play buttons, scenario tabs that reset | kept | `prototype.md` *Logic* |
| Scenarios: happy path, edge case, an illegal attempt | kept | `prototype.md` *Logic* |
| Restrained styling | kept | `prototype.md` *Logic* |
| Hand it over; add actions and scenarios asked for | kept, merged | `prototype.md` rule 7 |
| Capture: the module moves into the code, the page to the throwaway branch | kept, merged | `prototype.md` rule 8 and *Logic* |
| Anti-patterns: no tests, no real database, no generalising, keep logic out of the page, no framework, don't ship the page | kept, merged | Rules 4, 5 and 8, *Logic*; "no generalising" is rule 5's "no abstractions" |

### UI

| Rule | Outcome | Where |
|---|---|---|
| When it fits: what a page should look like | kept | `prototype.md` lead |
| Prefer the existing page; a new route only when nothing can host it | kept | `prototype.md` *UI* |
| Name a new route as a prototype | kept, merged | `prototype.md` rule 2 |
| Three variants by default, five at most | kept | `prototype.md` *UI* |
| Write the plan in one line | kept, merged | `prototype.md` rule 1 |
| Variants differ in structure; the project's styling; a name each | kept | `prototype.md` *UI* |
| A switcher on the route, under the existing data loading | kept | `prototype.md` *UI* |
| The switcher code example (React) | dropped | This app is SvelteKit; the rule says what it does |
| Floating bar: arrows that wrap, label with name, URL through the router, arrow keys except in inputs, styled apart, hidden in production | kept | `prototype.md` *UI* (`dev` from `$app/environment`) |
| One shared switcher component | dropped | One prototype at a time needs one bar |
| Hand over the URL; expect "B's header with C's sidebar" | kept, merged | `prototype.md` rule 7, *UI* |
| Capture: fold the winner, losers and bar to the throwaway branch | kept, merged | `prototype.md` rule 8, *UI* |
| Anti-patterns: colour-only variants, a shared layout, real writes, shipping the prototype as is | kept, merged | `prototype.md` *UI*, rules 5 and 8 |

### diagnosing-bugs

| Rule | Outcome | Where |
|---|---|---|
| Read the glossary and ADRs | kept | `bug.md` lead |
| Redact every secret; credentials in env vars; quote only signal lines; ask when redacted output isn't enough | kept, merged: it now covers every probe | `SKILL.md` step 3; the ask for a redacted capture is in `bug.md` step 1 |
| The feedback loop is the skill; spend most effort on it | kept | `bug.md` step 1 |
| Ten ways to build a loop, in order | kept | `bug.md` step 1 |
| Tighten: faster, sharper, deterministic | kept | `bug.md` step 1 |
| Non-deterministic: raise the reproduction rate | kept | `bug.md` step 1 |
| No loop: stop, list what was tried, ask for access, a capture or instrumentation; no hypothesis without a loop | kept | `bug.md` step 1 |
| Loop criteria: one command already run, red-capable, deterministic, fast, agent-runnable | kept | `bug.md` step 1 |
| Reproduce: the user's failure, reproducible, symptom captured | kept | `bug.md` step 2 |
| Minimise one cut at a time until every element is load-bearing | kept | `bug.md` step 2 |
| 3 to 5 ranked falsifiable hypotheses with a prediction; show the user, don't block | kept | `bug.md` step 3 |
| Each probe maps to one prediction; one variable at a time | kept | `bug.md` step 4 |
| Debugger, then targeted logs, never log everything | kept | `bug.md` step 4 |
| Tag debug logs with a unique prefix | kept | `bug.md` step 4 |
| Performance: baseline, then bisect | kept | `bug.md` step 4 |
| Regression test first, only at a correct seam; no seam is a finding | kept | `bug.md` step 5 |
| Fix steps, with `diff` against a clean copy for a forced red | kept | `bug.md` step 5 |
| Cleanup checklist, with the right hypothesis in the commit or PR | kept | `bug.md` step 6 |
| "Be aggressive, be creative, refuse to give up" | dropped | "Spend most of the effort here" carries it |
| HITL script template | kept, copied | `hitl-loop.template.sh` |

## Licences

MIT License, Copyright (c) 2026 Matt Pocock. The text:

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
