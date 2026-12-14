# Sources

`factory-review` is ours. It is built from the factory's review step and five skills, rewritten in our words. The model never loads this file.

| Source | From | Licence |
|---|---|---|
| factory step 5 | this repo, `.claude/skills/factory/SKILL.md` *5. Review* (#524) | ours |
| `trial` (SKILL, judge, oath, risk, precedents, 8 prosecutors) | this repo (#383 onward) | ours |
| `code-review` | [mattpocock/skills](https://github.com/mattpocock/skills), plugin 1.3.1 | MIT, (c) 2026 Matt Pocock |
| `security-audit` (SKILL.md and 4 reference files) | [cloudflare/security-audit-skill](https://github.com/cloudflare/security-audit-skill), `skills/security-audit/`, commit `c1c8a8c` | MIT, (c) 2025-2026 Cloudflare, Inc. |
| `karpathy-guidelines` section 3 | [multica-ai/andrej-karpathy-skills](https://github.com/multica-ai/andrej-karpathy-skills), commit `2c60614` | MIT, forrestchang |
| `in-your-own-words` | this repo | ours |
| `CODE_STANDARDS.md`, `AGENTS.md` *Review*, *Compatibility*, *Shipping* | this repo | ours; the reviewers check against them, nothing is copied |

To check an update upstream: diff the new source against the commit above and walk its new or changed rules through the tables below.

## Coverage

Every rule of every source, and where it went.

### factory step 5

| Rule | Outcome | Where |
|---|---|---|
| Frozen-test check with `scripts/frozen-tests.mjs`; changed or removed is blocking; skip a pack before #523 | kept | `SKILL.md` step 3 |
| A passing gate means every frozen test passes | kept, merged | `spec-reviewer.md` step 2 (*the gate already ran it*) |
| Tier from `risk.md`, highest row, the job's merge risk | kept | `SKILL.md` step 4; the merge use stays in the factory |
| Three fresh `general-purpose` reviewers in parallel, `reviewer` model, never `fork` | kept | `SKILL.md` step 5 |
| Target: merge-base in round 1, last seen commit after, with the last blocking findings | kept | `SKILL.md` step 1 |
| Brief: diff command, pack, finding format; changed lines only; 400 words; no finding without a concrete failure | kept | `SKILL.md` step 5 |
| Spec reviewer: restatement against `Q1`, every line traces, *Shipping* updates count, `[reading]` criteria, wiki pages | kept | `spec-reviewer.md` |
| Standards reviewer: matching `CODE_STANDARDS.md` rules copied whole, plus the smell baseline | kept | `SKILL.md` step 5, `smells.md` |
| Correctness reviewer: state, input or order, and the wrong outcome; *Must never happen* first; no style | kept | `correctness.md` header |
| Finding format `### F<n>`, axis, where, failure, impact, source | kept, impact added | `SKILL.md` step 5 |
| Four rulings and what blocks | kept | `SKILL.md` step 6 |
| `spec-change`: `waiting: spec-change`, record in `questions.md`, rerun step 3c | kept, factory-only | stays in the factory's step 5 |
| Follow-ups in one `needs-triage` issue in the milestone | kept | `SKILL.md` step 6 |
| Manual checks: `[screenshot]` to the owner, a failed one blocks, `[after apply]` waits | kept | `SKILL.md` step 6, `spec-reviewer.md` step 2; `waiting: verify` stays in the factory |
| Record `review-<round>.md`, the events line, rounds, `max_rounds`, the builder's failing test per correctness finding | kept, factory-only | stays in the factory's step 5 |

### code-review

| Rule | Outcome | Where |
|---|---|---|
| Two axes, Standards and Spec | kept, a third added | `SKILL.md` step 5 (correctness) |
| Parallel sub-agents so the axes don't share context | kept | `SKILL.md` step 5 |
| Tell the user to run a setup skill when no tracker is given | dropped | The tracker is `docs/agents/issue-tracker.md` |
| Pin the fixed point; ask if none; three-dot diff | kept, merged | `SKILL.md` step 1 (merge-base range, the default target) |
| Note the commit list | dropped | The reviewer can run `git log` on the range itself |
| Check the ref resolves and the diff is not empty before spawning | kept | `SKILL.md` step 1 |
| Spec source order: issue refs in commits, an argument, a spec file, ask | kept, merged | `SKILL.md` step 2 |
| With no spec, skip the spec axis and say so | kept, changed | `spec-reviewer.md` (README and wiki checks still run) |
| Find every standards file | kept, narrowed | `SKILL.md` step 5: `CODE_STANDARDS.md` is the one file here |
| Smell baseline, the 12 Fowler smells | kept, disclosed | `smells.md`, read only by the standards reviewer |
| The repo overrides the baseline | kept | `smells.md` |
| A smell is always a judgement call | kept | `smells.md` (a follow-up, never blocks) |
| Skip what tooling enforces | kept | `smells.md` *Rules* |
| Standards brief: cite the rule, hard vs judgement, 400 words | kept | `smells.md`, `SKILL.md` step 5 |
| Spec brief: missing or partial, scope creep, wrong; quote the spec line; 400 words | kept | `spec-reviewer.md` steps 2 and 3 |
| Aggregate verbatim; don't merge or rerank across axes | kept | `SKILL.md` step 7 |
| One-line summary with the worst issue per axis | dropped | The rulings and the verdict replace it |
| Why two axes: one can pass while the other fails | kept, shortened | `SKILL.md` step 7 |

### trial: SKILL.md

| Rule | Outcome | Where |
|---|---|---|
| Evidence over testimony: a test or command the reviewer runs beats an argument | kept | `SKILL.md` step 5 |
| Fresh agents, never `fork` | kept | `SKILL.md` step 5 |
| Target: argument, or merge-base plus uncommitted and untracked files | kept | `SKILL.md` step 1 |
| A linked spec or issue is the evidence of intent | kept | `SKILL.md` step 2 |
| Record in `.scratch/trials/` | kept, renamed | `SKILL.md` step 7 (`.scratch/reviews/`) |
| Tier: write the rows and lines that matched | kept | `SKILL.md` step 4 |
| Only the user can lower the tier | dropped | Nothing lowers it now: the tier only sets the merge rule |
| Witnesses, oath, leads, rebuttals | dropped | The restatement against the confirmed goal and the frozen tests do this work since #524 |
| Prosecutor roster by tier | dropped | Three reviewers at every tier; the sibling files are read by what the diff touches |
| Evidence phases (zero, one, two) | dropped | The tests are written and frozen before the build (#528); reviewers run what they need |
| Charge schema | kept, merged | The finding format, `SKILL.md` step 5 |
| `spec-change: yes` on a charge | kept | The `spec-change` ruling, `SKILL.md` step 6 |
| A judge agent rules from charge blocks only | dropped | The caller rules each finding from its own text and its cited lines |
| Architecture debt to a `needs-triage` issue | kept | `SKILL.md` step 6 (follow-up) |
| Precedents: propose, count hits | dropped | See *precedents* below |
| Verdict: what blocks; `should` never blocks; quality doesn't block | kept, merged | `SKILL.md` step 6 |
| At high tier, an unproven charge blocks | dropped | No finding without a concrete failure, at any tier |
| Retro: rule proposals from quality charges | dropped | `CODE_STANDARDS.md` stays lean; the user writes new rules |
| Retrial and the two-retrial limit | kept, factory-only | The factory's rounds and `max_rounds` |
| Permissions: stop and ask | dropped | Reviewers run only tests and commands in the worktree, which need no OS permission |
| Factory mode section | dropped | Replaced by the factory's step 5 (#524) |
| Closing: remove the Evidence worktree, list running processes | dropped | Reviewers make no worktree; `AGENTS.md` *Tests* already asks for the process list |

### trial: judge.md

| Rule | Outcome | Where |
|---|---|---|
| Guilty needs a failing test, an output, or an input to wrong-output path at `file:line` | kept, merged | `SKILL.md` step 5 (evidence) and step 6 (`blocking`: a correctness failure) |
| Read the cited lines before ruling | kept | `SKILL.md` step 6 |
| Acquitted when the cited code doesn't do what the charge says | kept | `dropped` ruling, `SKILL.md` step 6 |
| Unproven, with the experiment that would settle it | dropped | A finding with no concrete failure is dropped |
| Weigh only evidence | kept | `SKILL.md` step 5 |
| Escalate on conflicting evidence | dropped | Rare; the `spec-change` ruling covers what the owner must decide |
| `next` is a suggestion; prove the fix against the promise | kept, factory-only | The factory's builder writes a failing test per correctness finding |
| Add `spec-change` when the fix changes a criterion | kept | `SKILL.md` step 6 |
| Standards: guilty on the rule's words; acquitted outside the changed lines; escalate a `must` with two readings | kept | `SKILL.md` step 6, `smells.md` *Rules* |
| Output block per charge | dropped | The record's format is `formats/review.md` |

### trial: oath.md

| Rule | Outcome | Where |
|---|---|---|
| Seven questions to a witness | dropped | No witnesses. Question 4 (races, an older build reading new data) is in `correctness.md`; question 7 (not tested) is in `spec-reviewer.md` step 2 |

### trial: risk.md

| Rule | Outcome | Where |
|---|---|---|
| Match changed lines, not file names; the highest row | kept | `risk.md` |
| The high, medium and low tables | kept, copied | `risk.md` |
| Roster | dropped | Three reviewers at every tier |
| ui and ux when the diff touches routes, `.svelte` or `extension/` | kept | `SKILL.md` step 5 (`ui.md`) |
| Standards on every panel when a rule exists | kept | `SKILL.md` step 5 |
| Security always; general list when no sandbox row matched | kept, changed | `security.md` read when its rows or sinks match |
| At most 10 agents | dropped | Three reviewers |

### trial: precedents.md

| Rule | Outcome | Where |
|---|---|---|
| Cap, approval, promote, archive, format | dropped | The courtroom's case law; frozen tests and the rulings replace it |
| P1 (a script acts on stale state) | kept, merged | `correctness.md` *Patterns found here before* |
| P2 (a bare `#NNN` in text sent to GitHub) | dropped | Only one hit, about publishing text, not code |
| P3 (localhost listener: `Host` header, raw error text) | kept, merged | `security.md` *Extension and local listeners* |
| P4 (a charge undoes what a criterion pins) | kept | `SKILL.md` step 6 (`dropped`) |
| P5, P6, P7, P8 | kept, merged | `correctness.md` *Patterns found here before* |

### trial: prosecutors

| Rule | Outcome | Where |
|---|---|---|
| architecture: fit (existing helper, glossary names, ADRs) | kept | `smells.md` *Fit* |
| architecture: depth (shallow module, logic across a seam, repeated knowledge) | kept, merged | `smells.md` *Fit* and smells 2, 11 |
| architecture: weight (dead code, unused options, abstraction for later) | kept, merged | `smells.md` smell 9; `spec-reviewer.md` step 3 |
| architecture: tests test behaviour; `fakeTauri` drift | kept | `smells.md` *Fit*; `correctness.md` *Fakes* |
| architecture: shipping rules (README) | kept | `spec-reviewer.md` step 4 |
| architecture: quality vs architecture-debt classes | kept, merged | `follow-up` ruling |
| compatibility: three histories and the list of failures | kept | `correctness.md` *Compatibility* |
| correctness: logic, error paths, races, lifecycle; read the connected code | kept | `correctness.md` *Hunt* |
| correctness: leads | dropped | No witnesses, so no leads |
| evidence: own worktree, cold `target/`, Monitor deadline | kept, shortened | `correctness.md` *Evidence* (time limit; a hung run is a finding) |
| evidence: permissions | dropped | See trial *Permissions* |
| evidence: verify each criterion by its check tag | kept | `spec-reviewer.md` step 2 |
| evidence: the acceptance matrix in `verify.md` | dropped | `tests.md` and the frozen tests replace it (#523, #528) |
| evidence: exhibits with Playwright and `fakeTauri`, light and dark | kept, shortened | `ui.md` (a screenshot is evidence) |
| evidence: witness proofs | dropped | No witnesses |
| evidence: bite (revert, see red) | kept, changed | Frozen tests were red before the build; by hand, `spec-reviewer.md` step 2 names the test per behaviour |
| evidence: done-checks (Rust tests, `pnpm check`, clippy) | dropped | The gate runs them (`pnpm gate`) |
| evidence: fakes vs reality | kept | `correctness.md` *Fakes* |
| evidence: running app with `pnpm tauri dev` | dropped | `[screenshot]` criteria go to the owner as manual checks |
| evidence: manual checklist | kept | `SKILL.md` step 6 |
| evidence: wiki check, with a list and without | kept | `spec-reviewer.md` step 5 |
| A feature page's **Code:** line follows the files the diff deletes, moves or adds (`factory-domain`) | new | `spec-reviewer.md` step 5 |
| Each ADR in `context.md` *New ADR* exists and agrees with the spec and the diff | new | `spec-reviewer.md` step 5 |
| security: ADRs 0002 and 0003 first | kept | `security.md` |
| security: security-audit in guidance mode, topic files by diff | kept, distilled | `security.md` (the topic files' rules for this app are in it) |
| security: boundary, principal, outcome bar | kept | `security.md` *The bar* |
| security: sandbox, commands, meeting boundary, IPC, secrets, general | kept | `security.md` *Hunt* |
| standards: only new lines, no defence by style, the rule's words, two readings | kept | `smells.md` *Rules* |
| standards: style no rule covers goes elsewhere | kept, merged | Smells and *Fit* are follow-ups |
| ui: consistency, layout, themes, accessibility, states; read `DESIGN.md` | kept | `ui.md` |
| ui: class quality, except accessibility that blocks use | kept | `ui.md` header |
| ux: the promise, states, words, keyboard, surprise | kept | `ui.md` |
| ux: correctness when a criterion fails for a real person | kept | `ui.md` header |
| every prosecutor: check the precedents | dropped | See *precedents* |

### security-audit: SKILL.md

Only the parts a review of a diff needs. Everything else stays in the user-invoked `security-audit` skill for a full audit.

| Rule | Outcome | Where |
|---|---|---|
| Guidance mode vs full audit mode | kept, merged | `security.md` header points a full audit to `security-audit` |
| Platform terminology | dropped | Claude Code only |
| Execution safety: sandbox controls for target code | dropped | Reviewers run this repo's own tests in its worktree; the gate already runs them |
| Dummy data; probe no deployed service or other user's data | kept | `security.md` *The bar* |
| Full audit setup, write isolation, promotion procedure | stays in `security-audit` | |
| Coverage ledger, prior runs, profiles, budget | stays in `security-audit` | |
| Require a boundary and a result | kept | `security.md` *The bar* |
| Bounded local evidence | kept, merged | `SKILL.md` step 5, `security.md` *The bar* |
| Respect source visibility: unknown facts need validation | kept, changed | `security.md` (a follow-up that names the fact) |
| Severity only for confirmed; severity anchors | dropped | The four rulings replace severity |
| Smallest effective fix at the last trusted decision point | kept | `security.md` *The bar* |
| Six phases, validators, report files | stays in `security-audit` | |
| Anti-patterns 1, 2, 4, 5, 6 (checklist gaps, hardening, guessed deployment, self-impact, overstated effect) | kept, merged | `security.md` *The bar* |
| Anti-pattern 3 (live testing) | kept | `security.md` *The bar* |
| Anti-patterns 7 to 10 (structured output, prior runs, severity, report order) | stays in `security-audit` | |

### security-audit: DESKTOP-MOBILE-AND-LOCAL-IPC.md

| Rule | Outcome | Where |
|---|---|---|
| Name the realistic attacker; self-harm is not a finding | kept | `security.md` *The bar* |
| Paths, process names and claimed ids are not peer authentication | kept | `security.md` *The bar* |
| The bridge authorizes each operation after parsing | kept | `security.md` *IPC* |
| Sandbox, signing, entitlements, keychain ACLs are real controls | kept | `security.md` *The bar* |
| Deep links, account handoff, file-open authority | dropped | Myna registers no deep link or file type today; `security-audit` keeps them |
| Navigation origin to bridge; check after every navigation | kept | `security.md` *IPC* |
| Over-broad native bridge | kept | `security.md` *IPC* (capabilities widened, a command returns too much) |
| Webview file and universal access | kept, merged | `security.md` *IPC* (capabilities) |
| IPC peer authentication; claimed principal vs channel | kept | `security.md` *Extension and local listeners*, *Meeting boundary* |
| Exported mobile components | dropped | No mobile app |
| IPC lifecycle: reused handles, world-writable socket paths | kept, merged | `security.md` *Meeting boundary* (socket binding) |
| Privileged helper, install and update path | kept, merged | `security.md` *Supply chain*; `risk.md` *Permissions & signing* |
| Local file TOCTOU | kept | `security.md` *Files* |
| Credential store and secret leaks | kept | `security.md` *Secrets* |
| Account switch, pending actions | dropped | Myna has one local user and no accounts |
| Universal moves and validation rules | kept, merged | `security.md` *The bar* |

### security-audit: CLIENT-SIDE.md

| Rule | Outcome | Where |
|---|---|---|
| A finding needs a source and a sink; framework escaping is a control | kept | `security.md` *The bar*, *Webview* |
| Self-injection is not a finding | kept | `security.md` *The bar* |
| DOM XSS sinks (`innerHTML`, executable URLs, escape hatches) | kept | `security.md` *Webview* |
| DOM clobbering | dropped | Needs attacker markup in the page; Svelte escapes it |
| Prototype pollution with a gadget | kept, shortened | `security.md` *Webview* (deep merge of untrusted keys) |
| `postMessage` origin and target | kept | `security.md` *Extension and local listeners* |
| Cross-site WebSocket and credentialed CORS | kept, merged | `security.md` *Extension and local listeners* (who connects, `Host` allow-list) |
| Service workers, browser storage across accounts | dropped | No service worker; one local user |
| XS-Leaks, window opener, clickjacking | dropped | The webview loads only the app's own pages |
| Client-side navigation to `javascript:` or `data:` | kept | `security.md` *Webview* |

### security-audit: AI-AND-LLM.md

| Rule | Outcome | Where |
|---|---|---|
| Prompt injection alone is not a finding; a guardrail prompt is not a control | kept | `security.md` *The bar* |
| Model output, tool arguments, MCP responses are untrusted | kept | `security.md` *The bar* |
| Name attacker, principal, identity, resource, action, impact | kept, merged | `security.md` *The bar* (boundary, principal, outcome) |
| Indirect injection through ingested content (a transcript, a page) | kept, merged | `security.md` *The bar* and *Meeting boundary* |
| Cross-session context bleed | kept | `security.md` *Meeting boundary* |
| Persistent memory poisoning; role and provenance confusion | dropped | No cross-user memory; one local user |
| Tool arguments into a sink | kept | `security.md` *Commands*, *Files* |
| Excessive agency; MCP trust inheritance | kept | `security.md` *Sandbox* (tools and MCP servers beyond `myna`) |
| Action confirmation binding | kept | `security.md` *Meeting boundary* |
| Tool schema vs dispatcher disagreement | dropped | Rare here; `security-audit` keeps it |
| Unbounded action loops | dropped | Spend is the user's own; `security-audit` keeps it |
| MCP server identity, metadata as policy | kept, merged | `security.md` *Meeting boundary* (binding, not the run's claim) |
| Insecure output rendering | kept | `security.md` *Webview* (Markdown render) |
| Sensitive context extraction | kept, merged | `security.md` *Secrets* (Keychain values in a prompt) |

### security-audit: ATTACK-CLASSES.md

| Rule | Outcome | Where |
|---|---|---|
| Injection: trace input to sink, including stored then reused | kept | `security.md` header and *Hunt* |
| Access control | kept, merged | `security.md` *IPC*, *Meeting boundary* |
| Path traversal, symlinks, temp files, TOCTOU | kept | `security.md` *Files* |
| SSRF, archive extraction | dropped | Downloads go to fixed hosts; `security-audit` keeps them |
| Secrets in logs, hard-coded keys | kept | `security.md` *Secrets* |
| Crypto misuse | dropped | Myna does no cryptography of its own |
| Business logic: partial failure, races, defaults on failure | kept, merged | `correctness.md` *Error paths*, *Races*, *Patterns* (P5) |
| Feature abuse (export, import, search oracles, webhooks) | dropped | No multi-user data; `security-audit` keeps them |
| Chained vulnerabilities, second-order use | kept, merged | `security.md` header (outside input reaching a sink) |
| Wildcard and "obvious things" sweeps | stays in `security-audit` | A diff review reads only changed lines |
| New dependency with install scripts | kept | `security.md` *Supply chain* |

### karpathy-guidelines, section 3

Its full home is `factory-build`, written in parallel. The review uses only its test.

| Rule | Outcome | Where |
|---|---|---|
| Every changed line traces to the request | kept | `spec-reviewer.md` step 3 |
| Don't improve adjacent code, refactor, or reformat | kept, as a finding | `spec-reviewer.md` step 3 |
| Mention unrelated dead code, don't delete it | kept, as a finding | `spec-reviewer.md` step 3 (deleted old dead code) |
| Remove what your own change made unused | kept | `spec-reviewer.md` step 3 (counts as traced) |
| Match existing style | dropped here | `CODE_STANDARDS.md` decides style; `factory-build` keeps the rule |

### in-your-own-words

Its full home is `factory-understand`, written in parallel.

| Rule | Outcome | Where |
|---|---|---|
| Read only what the brief gives, not the conversation | kept | `spec-reviewer.md` header |
| Goal, Problem, Not asked, Unsure | kept | `spec-reviewer.md` step 1 |
| No solution in the goal | kept | `spec-reviewer.md` step 1 |
| Compare with the confirmed goal line by line; each difference is a gap | kept | `spec-reviewer.md` step 1 |
| Each Unsure point gives two readings | dropped here | `factory-understand` keeps it; the review compares, it doesn't interview |

## Licences

MIT License, Copyright (c) 2026 Matt Pocock; MIT License, Copyright (c) 2025-2026 Cloudflare, Inc.; and MIT License, forrestchang (`andrej-karpathy-skills`). The text of each:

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
