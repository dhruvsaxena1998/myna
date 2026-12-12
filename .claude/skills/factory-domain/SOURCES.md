# Sources

| Source | From | Licence |
|---|---|---|
| `docs/agents/domain.md` (how skills read the domain docs; deleted when this skill replaced it) | written by `/setup-matt-pocock-skills`, [mattpocock/skills](https://github.com/mattpocock/skills), plugin 1.3.1 | MIT, (c) 2026 Matt Pocock |
| `glossary.md`, `adr.md` | moved from `factory-understand` (#533), which distilled `domain-modeling` of [mattpocock/skills](https://github.com/mattpocock/skills), plugin 1.3.1; its rows stay in `factory-understand/SOURCES.md` | MIT, (c) 2026 Matt Pocock |
| *Shipping* rules and the wiki page format | this repo: `AGENTS.md`, `docs/wiki/README.md` | ours |

## Coverage

### `docs/agents/domain.md`

| Rule | Outcome | Where |
|---|---|---|
| Before exploring, read `GLOSSARY.md` | kept, merged | `SKILL.md` step 1, as one row of the source table |
| Read `GLOSSARY-MAP.md` and one glossary per context when it exists | dropped | This repo has one context |
| Read the ADRs that touch the area | kept | `SKILL.md` step 1 |
| Check context-scoped ADRs under `src/<context>/docs/adr/` | dropped | One context, one `docs/adr/` |
| Missing files: proceed silently, don't suggest creating them | dropped | `GLOSSARY.md` and `docs/adr/` exist |
| The two file-structure diagrams | dropped | The table names the real paths |
| Use the glossary's vocabulary in titles, proposals, hypotheses, test names | kept | `SKILL.md` step 2 |
| Don't drift to words the glossary avoids | kept | `SKILL.md` step 2 (`_Avoid_`) |
| A concept missing from the glossary is a signal: invented language or a real gap | kept, merged | `glossary.md` (a new term is pinned there) |
| Flag an ADR conflict explicitly, with a reason to reopen | kept | `SKILL.md` step 2, extended to a page's *Decisions* |

### This repo

| Rule | Outcome | Where |
|---|---|---|
| Which source answers which question | new | `SKILL.md` step 1 |
| The **Code:** line of each feature page | new | `SKILL.md` steps 1 and 4; format in `docs/wiki/README.md` |
| When code and a page disagree, the code is true; fix the page | new | `SKILL.md` step 3 |
| A feature change updates its page in the same commit (`AGENTS.md`, *Shipping*) | kept, by pointer | `SKILL.md` step 4 |
| A user-visible change updates `README.md` | kept, by pointer | `SKILL.md` step 4 |
| A new page goes into its index | kept | `SKILL.md` step 4 |
| GitHub holds the status, not the wiki (`docs/wiki/README.md`) | kept | `SKILL.md` step 1, last row |

## Licence

MIT License, Copyright (c) 2026 Matt Pocock:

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
