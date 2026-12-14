# Sources

`factory-understand` is ours. It is built from five skills and the factory's interview, rewritten in our words. The model never loads this file.

| Source | From | Licence |
|---|---|---|
| `in-your-own-words` | this repo | ours |
| `grilling` | [mattpocock/skills](https://github.com/mattpocock/skills), plugin 1.3.1 | MIT, (c) 2026 Matt Pocock |
| `karpathy-guidelines`, section 1 only | [multica-ai/andrej-karpathy-skills](https://github.com/multica-ai/andrej-karpathy-skills), plugin 1.0.0, commit `2c60614` | MIT, (c) forrestchang |
| `to-spec` | [mattpocock/skills](https://github.com/mattpocock/skills), plugin 1.3.1 | MIT, (c) 2026 Matt Pocock |
| `domain-modeling` (+ `GLOSSARY-FORMAT.md`, `ADR-FORMAT.md`) | [mattpocock/skills](https://github.com/mattpocock/skills), plugin 1.3.1 | MIT, (c) 2026 Matt Pocock |
| factory interview | this repo, `.claude/skills/factory/SKILL.md` step 2 and *Every step*, *Questions* | ours |

Sections 2 to 4 of `karpathy-guidelines` are not in this skill: they belong to the build and test skills. The factory keeps its own interview steps; this skill holds the method they share.

To check an update upstream: diff the new source against the version above and walk its new or changed rules through the tables below.

## Coverage

Every rule of every source, and where it went.

### in-your-own-words

| Rule | Outcome | Where |
|---|---|---|
| Read only what you were given; no conversation record when the brief says so | kept | `SKILL.md` step 1 |
| Restate as Goal, Problem, Not asked, Unsure, in plain words with no jargon the user didn't use | kept | `SKILL.md` step 2 |
| Each Unsure point gives the readings; pick none silently | kept, merged with karpathy "present interpretations" | `SKILL.md` step 2 |
| No solution in the restatement | kept | `SKILL.md` step 2 |
| Compare with a confirmed goal line by line; name the source line behind each difference | kept | `SKILL.md` step 2 |
| Done when: four parts, two readings per Unsure point, each difference named | kept | `SKILL.md` *Done when* |

### grilling

| Rule | Outcome | Where |
|---|---|---|
| Interview until a shared understanding | kept | `SKILL.md` step 7, *Done when* |
| Map decisions as a design tree | kept | `SKILL.md` step 4 |
| The frontier: decisions whose prerequisites are settled | kept | `SKILL.md` step 4 |
| Ask the whole frontier in one round, numbered, each with a recommendation; then wait | kept | `SKILL.md` step 5, `questions.md` |
| The round format (`❓ **Q<n>** - title`, `➡️` recommendation) | kept, merged with the factory's form (blocking label, options list, `💥` impact line) | `questions.md` |
| Word each question so "yes" takes the recommendation | kept | `questions.md` |
| Each round's answers move the frontier; recompute it | kept | `SKILL.md` step 7, `questions.md` |
| A question that depends on another open one in this round waits for a later round | kept | `questions.md` |
| Facts are the agent's job: a subagent looks them up; ask the rest of the frontier meanwhile | kept | `SKILL.md` steps 1 and 4 |
| Decisions are the user's | kept | `SKILL.md` step 5 |
| Done when the frontier is empty; act only after the user confirms | kept | `SKILL.md` *Done when* |

### karpathy-guidelines, section 1

| Rule | Outcome | Where |
|---|---|---|
| Caution over speed; use judgment on trivial tasks | kept | `SKILL.md` first line |
| State assumptions; when unsure, ask | kept, merged with the factory's assumption list | `SKILL.md` step 3 |
| Present each interpretation; don't pick silently | kept, merged | `SKILL.md` step 2 (*Unsure*) |
| Say when a simpler approach exists; push back | kept | `SKILL.md` step 3 |
| When something is unclear, stop, name it, ask | kept | `SKILL.md` step 3 |

### to-spec

| Rule | Outcome | Where |
|---|---|---|
| Synthesise from the conversation; don't interview | kept, narrowed: only when the conversation settled every decision | `spec.md` step 1 |
| Missing tracker: tell the user to run `/setup-matt-pocock-skills` | dropped | The tracker is set in `docs/agents/issue-tracker.md` |
| Explore the repo; use the glossary's words; respect ADRs | kept, merged | `SKILL.md` step 1, `spec.md` step 3 |
| Sketch the test seams: existing first, highest, fewest; check with the user | kept | `spec.md` step 2 |
| Template: Problem, Solution, User stories, Implementation decisions, Testing decisions, Out of scope, Further notes | kept | `spec.md` step 3 |
| User stories: a long numbered list, `As a … I want … so that …` | kept | `spec.md` step 3 |
| The worked user-story example | dropped | The form is enough |
| No file paths or code; the prototype snippet exception | kept | `spec.md` step 3 |
| Testing decisions: behaviour only, which modules, prior art | kept | `spec.md` step 3 |
| Publish to the tracker with `ready-for-agent` | kept, disclosed | `spec.md` step 4, pointing to `docs/agents/` |

### domain-modeling

| Rule | Outcome | Where |
|---|---|---|
| Reading the glossary is a habit; changing the model is this discipline | kept, merged | `SKILL.md` step 1 (read), step 6 (change) |
| Single context: root `GLOSSARY.md` and `docs/adr/` | kept | `factory-domain/glossary.md`, `factory-domain/adr.md` |
| Multiple contexts with `GLOSSARY-MAP.md` | dropped | This repo has one context |
| Create the files lazily | dropped | Both exist in this repo |
| Local change: write each entry and ADR with `factory-write` | kept | `factory-domain/glossary.md`, `factory-domain/adr.md` |
| Challenge a word that conflicts with the glossary | kept, disclosed | `factory-domain/glossary.md` *In the conversation* |
| Propose a precise term for a vague one | kept, disclosed | `factory-domain/glossary.md` |
| Test relationships with concrete edge-case scenarios | kept, disclosed | `factory-domain/glossary.md` |
| Cross-check the user's claims with the code | kept, disclosed | `factory-domain/glossary.md`; also `SKILL.md` step 3 |
| Update the glossary at once, not in a batch | kept | `factory-domain/glossary.md` |
| No implementation detail in the glossary | kept | `factory-domain/glossary.md` |
| Offer ADRs only when all three tests pass | kept, disclosed | `factory-domain/adr.md` |

### GLOSSARY-FORMAT

| Rule | Outcome | Where |
|---|---|---|
| The entry form: bold term, definition, `_Avoid_` | kept, with an example from our glossary | `factory-domain/glossary.md` |
| A context heading and description | dropped | `GLOSSARY.md` already has them |
| Be opinionated: one word, the rest under `_Avoid_` | kept | `factory-domain/glossary.md` |
| One or two sentences; define what it is | kept | `factory-domain/glossary.md` |
| Only terms of this project | kept | `factory-domain/glossary.md` |
| Group terms under subheadings | kept | `factory-domain/glossary.md` |
| `GLOSSARY-MAP.md` format and how to infer the structure | dropped | One context |

### ADR-FORMAT

| Rule | Outcome | Where |
|---|---|---|
| `docs/adr/NNNN-slug.md`, next number after the highest | kept | `factory-domain/adr.md` |
| Create `docs/adr/` lazily | dropped | It exists |
| Template: a title and one to three sentences | kept | `factory-domain/adr.md` |
| Optional Status, Considered options, Consequences only when they help | kept | `factory-domain/adr.md` |
| The three tests and why each matters | kept, shortened | `factory-domain/adr.md` |
| What qualifies: seven kinds | kept, as one list | `factory-domain/adr.md` |
| The examples under each kind | dropped | The kinds name them |

### Factory interview

| Rule | Outcome | Where |
|---|---|---|
| Restate the goal first; the user corrects it as `Q1` | kept, merged | `SKILL.md` step 2; the `Q1` record stays in the factory skill |
| Ground the interview: glossary words, ADRs, don't ask what the code answers | kept, merged | `SKILL.md` step 1 |
| Coverage list: empty, loading, error, first run; partial failure; crash; older data; second press | kept, disclosed | `coverage.md` |
| Ask each topic or record why it doesn't apply | kept | `coverage.md`, *Done when* |
| Failure model for security or data-loss guarantees | kept, disclosed | `coverage.md` |
| New states: list each state the change creates and ask every topic inside it; "as today" can't answer a new state | new | `coverage.md`; the factory's rule is in `factory/stages/2-spec.md` |
| Size: one job or slices, by its signals | new | `coverage.md`; the factory's check is in `factory/stages/2-spec.md` |
| Assumptions: settle from the code, hand the rest on | kept | `SKILL.md` step 3 |
| Ask every open question in one message, blocking first | kept | `questions.md` |
| Show each question in full in the round format | kept | `questions.md` |
| The line before the non-blocking questions | kept | `questions.md` |
| Never ask the owner to confirm a label | kept | `questions.md` |
| The blocking rule | kept, by pointer | `questions.md` points to `formats/questions.md`, which keeps it |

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
