# Sources

`factory-write` is ours. It is built from three skills and one credit, rewritten in our words. The model never loads this file.

| Source | From | Licence |
|---|---|---|
| `writing-for-humans` | this repo (#383); its rule list is unslop, below | ours |
| unslop | [cursor/plugins](https://github.com/cursor/plugins) `pstack/skills/unslop/SKILL.md`, commit `2f87c85` | MIT, (c) 2026 Lauren Tan |
| `writing-for-agents` (+ `SKILL-MECHANICS.md`) | [mattpocock/skills](https://github.com/mattpocock/skills), plugin 1.3.1 | MIT, (c) 2026 Matt Pocock |
| `pr` | [mattpocock/skills](https://github.com/mattpocock/skills), plugin 1.3.1 | MIT, (c) 2026 Matt Pocock |
| show-me (the visuals menu in `pr`) | [Dex Horthy](https://github.com/dexhorthy), [humanlayer/skills](https://github.com/humanlayer/skills/blob/main/plugins/show-me/skills/show-me/SKILL.md) | credited, as `pr` did |

To check an update upstream: diff the new source against the commit above and walk its new or changed rules through the table below.

## Coverage

Every rule of every source, and where it went.

### writing-for-humans

| Rule | Outcome | Where |
|---|---|---|
| Write in ASD-STE100 | kept | `SKILL.md` step 3 |
| Apply every unslop rule to each line; cite by number | kept | `SKILL.md` step 5, `style.md` |
| Fixed formats keep their form (PR template, pack fields, `events.md`, release layout, commit prefix) | kept | `SKILL.md` step 4 |
| Read each line against the rules before finishing | kept | `SKILL.md` *Done when* |
| Which texts it covers | kept, moved | `SKILL.md` step 1 and description |

### unslop

| Rule | Outcome | Where |
|---|---|---|
| Rules 3, 5, 7–20, 22–33 | kept, reworded, same ids | `style.md` |
| "Edit text to remove AI patterns, preserve meaning and tone" | kept | `SKILL.md` step 5 (rewrite each line that breaks a rule) |
| Stable ids, a removed rule leaves a gap | kept | `style.md` header |

### writing-for-agents

| Rule | Outcome | Where |
|---|---|---|
| Write in ASD-STE100, apply the unslop rules | kept | `SKILL.md` steps 3, 5 |
| Context pointers: wording decides reach; leading word first; one trigger per branch; cut identity | kept | `agents.md` *Pointers and load* |
| Context load and cognitive load | kept | `agents.md` *Pointers and load* |
| Information hierarchy: in-file steps, in-file reference, disclosed reference; progressive disclosure by branch | kept | `agents.md` *Where each piece goes* |
| Co-location; sprawl | kept | `agents.md` *Where each piece goes* |
| Completion criteria: clarity, premature completion, demand, legwork | kept | `agents.md` *Steps* |
| Split by sequence; hiding works only across a real context boundary | kept | `agents.md` *Steps* |
| Leading words; refactor triads into one word | kept | `agents.md` *Words* |
| Negation: prompt the positive; a ban only as a guardrail, paired with the target | kept | `agents.md` *Words* |
| Single source of truth; duplication | kept | `agents.md` *Pruning* |
| Environment as source of truth; cache only what can't be looked up | kept | `agents.md` *Pruning* |
| Relevance and sediment | kept | `agents.md` *Pruning* |
| No-ops; settle by running; a weak leading word is a no-op | kept, shortened | `agents.md` *Pruning* (the leading-word part: *Words*) |
| The two-load framing as a long explanation | dropped | The two definitions carry it |

### SKILL-MECHANICS (writing-for-agents)

| Rule | Outcome | Where |
|---|---|---|
| Model-invoked vs user-invoked, and the description each needs | kept | `skills.md` |
| Pick model-invocation only when an agent or a skill must reach it | kept | `skills.md` |
| Shared reference of two user-invoked skills goes in a plain file | kept | `skills.md` |
| Split by invocation only for a real trigger word or a skill that must reach it | kept | `skills.md` |
| Router skills | kept | `skills.md` |
| — | added | `SOURCES.md` with a coverage table for our skills |

### pr (and show-me)

| Rule | Outcome | Where |
|---|---|---|
| The template (Summary, Evidence, Merge danger: Door, Blast radius) | kept | `pr.md` |
| Skip preambles, keep prose brief, use the glossary's words | kept | `pr.md` |
| Write the words with writing-for-humans | kept | `pr.md` (follow `style.md`) |
| Summary: smallest view; pseudocode, call tree, component tree, file tree, Mermaid, diff by shape, whole block | kept, as a table | `pr.md` *Summary* |
| The worked examples of each view | dropped | The model knows these formats; the table names each one |
| Place each visual next to its text; keep only what the question needs; don't use them all | kept | `pr.md` *Summary* |
| Evidence: before and after; screenshots best, then test output; show the test that failed and passes | kept | `pr.md` *Evidence* |
| Merge danger: one-way and two-way doors; blast radius with examples | kept | `pr.md` *Merge danger* |

## Licences

MIT License, Copyright (c) 2026 Matt Pocock; and MIT License, Copyright (c) 2026 Lauren Tan. The text of each:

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
