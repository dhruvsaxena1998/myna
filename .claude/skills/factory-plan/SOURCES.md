# Sources

`factory-plan` is ours. It is built from two skills, rewritten in our words. The model never loads this file.

| Source | From | Licence |
|---|---|---|
| `wayfinder` | [mattpocock/skills](https://github.com/mattpocock/skills), plugin 1.3.1 | MIT, (c) 2026 Matt Pocock |
| `to-tickets` | [mattpocock/skills](https://github.com/mattpocock/skills), plugin 1.3.1 | MIT, (c) 2026 Matt Pocock |

Both rely on `docs/agents/issue-tracker.md` (*Wayfinding operations*) and `docs/agents/triage-labels.md`. This skill points to those docs and copies nothing from them.

To check an update upstream: diff the new source against the version above and walk its new or changed rules through the tables below.

## Coverage

Every rule of every source, and where it went.

### wayfinder

| Rule | Outcome | Where |
|---|---|---|
| A map charts the way to a destination too big for one session | kept | `SKILL.md` step 2, `map.md` lead |
| Naming the destination comes first; it shapes every ticket | kept | `map.md` *Chart a map* step 1 |
| The map works for any domain | dropped | This repo uses it for software only |
| Plan, don't do; the pull to do it marks the edge; *Notes* may allow work | kept | `map.md` lead |
| Refer to issues by name, the link inside the name | kept | `SKILL.md` lead (both modes) |
| The map is one `wayfinder:map` issue; tickets are its children | kept | `map.md` *The map issue*, *Tickets* |
| The map is an index, not a store; a decision lives only in its ticket | kept | `map.md` *The map issue* |
| Tracker-specific operations come from the tracker doc | kept, by pointer | `map.md` lead |
| No tracker: tell the user to run `/setup-matt-pocock-skills`; default to local markdown | dropped | The tracker is GitHub Issues (`docs/agents/issue-tracker.md`) |
| The map body template | kept | `map.md` *The map issue* |
| Open tickets aren't listed in the map | kept | `map.md` *The map issue* |
| Ticket body `## Question`, sized to one session | kept | `map.md` *Tickets* |
| Only a `wayfinder:` type label, never a triage label | kept | `map.md` *Tickets* |
| Claim by assigning before any work | kept | `map.md` *Work a map* step 2 |
| Native blocking edges; body convention as a fallback | kept, by pointer | `map.md` *Tickets*; the tracker doc sets the `Blocked by:` line |
| The frontier: open, unblocked, unclaimed | kept | `map.md` *Tickets* |
| The answer goes in a resolution comment; assets are linked | kept | `map.md` *Tickets*, *Work a map* step 4 |
| HITL and AFK; the agent never answers for the user | kept | `map.md` *Tickets* table |
| Research: AFK, a subagent with the research skill | kept, merged | `map.md` table (`factory-prove` `research.md`) |
| Prototype: HITL, the prototype skill, linked | kept, merged | `map.md` table (`factory-prove` `prototype.md`) |
| Grilling: HITL, the default, grilling plus domain-modeling | kept, merged | `map.md` table (`factory-understand`, which holds both) |
| Task: work a decision waits on; AFK or a checklist; records resulting facts | kept | `map.md` table |
| Fog of war: chart only what you can see; *Not yet specified* | kept | `map.md` *Fog or ticket?* |
| Fog or ticket: can you state the question precisely now; don't pre-slice fog | kept | `map.md` *Fog or ticket?* |
| *Not yet specified* excludes decided, ticketed and out-of-scope items | kept, merged | `map.md` *Work a map* step 5 (graduated fog is deleted) |
| Out of scope: close the ticket, one line, not in *Decisions so far*; never graduates | kept | `map.md` *Fog or ticket?* |
| One ticket per session, except research | kept | `map.md` *Work a map* |
| Chart: destination, breadth-first questions, no fog means no map | kept | `map.md` *Chart a map* steps 1 and 2 |
| Chart: create the map, then tickets, then wire blockers in a second pass with real ids | kept | `map.md` *Chart a map* steps 3 and 4 |
| Chart: research subagents at once, findings on a pushed, never-merged `research/<name>` branch | kept | `map.md` *Chart a map* step 5 |
| Chart: stop, settle nothing | kept | `map.md` *Chart a map* step 6 |
| Work: load the map, not every ticket | kept | `map.md` *Work a map* step 1 |
| Work: the named ticket, else the first on the frontier; claim it | kept | `map.md` *Work a map* step 2 |
| Work: settle by the label's type; zoom into tickets; read *Notes*' skills | kept | `map.md` *Work a map* step 3 |
| Work: comment, close, add the pointer to the map | kept | `map.md` *Work a map* step 4 |
| Work: new tickets, graduate fog, rule out of scope, fix tickets the decision broke | kept | `map.md` *Work a map* step 5 |
| Expect other sessions to edit at the same time | kept | `map.md` *Work a map* |

### to-tickets

| Rule | Outcome | Where |
|---|---|---|
| Missing tracker: run `/setup-matt-pocock-skills` | dropped | The tracker is set in `docs/agents/` |
| Work from the conversation, or fetch the referenced issue with its comments | kept | `SKILL.md` step 1 |
| Explore the code; the glossary's words; respect ADRs | kept | `SKILL.md` step 1 |
| Prefactor first: make the change easy | kept | `SKILL.md` step 3 |
| Tracer-bullet vertical slices through every layer | kept, made concrete (storage, Rust command, Svelte UI, tests) | `SKILL.md` step 3 |
| A slice is demoable or checkable alone; fits one fresh session | kept | `SKILL.md` step 3 |
| Each ticket names its blockers | kept | `SKILL.md` step 3 |
| Wide refactor: expand, migrate in batches, contract; shared branch with a final integrate ticket | kept, disclosed | `refactor.md` |
| Quiz the user: title, blockers, behaviour; granularity, edges, merge or split; iterate | kept | `SKILL.md` step 4 |
| Local files tracker: one file per ticket under `.scratch/` | dropped | This repo publishes to GitHub Issues |
| Publish blockers first so edges name real issues | kept | `SKILL.md` step 5 |
| Native blocking where the tracker has it | kept, by pointer | The tracker doc sets the `Blocked by` form |
| Sub-issue of the source issue | kept, as the repo's form | `SKILL.md` step 5 (`Part of #<parent>`) |
| Label `ready-for-agent` unless told otherwise | kept | `SKILL.md` step 5 |
| Work the frontier | kept | `SKILL.md` step 5 |
| Don't close or modify the parent issue | kept | `SKILL.md` step 5, *Done when* |
| Issue template: Parent, What to build, Acceptance criteria, Blocked by | kept | `SKILL.md` step 5 |
| No file paths or code; the prototype snippet exception | kept | `SKILL.md` step 5 |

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
