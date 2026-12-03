# Trial 2: job 401, retrial of round 2

Target: `36ab403..HEAD` (round 2's code commits `25e5e9e`, `3e9bee8`), on only trial 1's open charges: V1 and S1 (blocking), X1/U2 and X2 (ruled by the user as Q14 and Q15), and the optional fixes A2, A3 and U3.

## 1. Tier: low

Unchanged from trial 1: the diff stays in `factory/dashboard/`. Panel: architecture, security, evidence, ui, ux.

## 2. Testimony

Author witness: `build.md` → `## Round 2` → *Oath*. Retrial: no fresh witness (steps 4 to 7 only).

## 4. Charges

### From security

No charges.

S1: fixed. Every pack-derived string reaching `{@html}`:
- server.mjs:182 escapes the file name (`md.utils.escapeHtml(base(f))`), used at :186-187 (h2 for trials and research). nav titles (:183) go to Svelte text interpolation and `title=` attribute, auto-escaped (JobSheet.svelte:99-100).
- Headings (`p.head`, :141, :147) come from markdown-it `renderInline`, which escapes (html: false). `p.title` is only used in nav (escaped by Svelte) and slug().
- Ids come from `slug()` ([a-z0-9-] only), so attribute injection is impossible (:179, :139).
- Bodies are markdown-it rendered (html:false, validateLink blocks javascript: hrefs). `chips()` only adds a fixed span.
- Timeline events and exhibit names render as Svelte text, not html (JobSheet.svelte:128, :121). The image route's safeJoin (server.mjs:48) allows only [\w.-] names.
- Only one `{@html}` in src (JobSheet.svelte:113).
Regression test server.test.mjs "research file names are escaped" covers the fix.

### From the ui, ux and architecture panel

### ui

#### U5: the refresh-error line is not announced and sits above the tabs with no live-region role
- prosecutor: ui
- class: quality
- where: factory/dashboard/src/lib/JobSheet.svelte:78-80
- evidence: the `<p class="mb-2 text-sm text-destructive">` has no `role="alert"` / `aria-live`. Since Q15 it appears and disappears while the view stays, so a screen-reader user gets no notice that the view went stale. Before, the error replaced the whole body. It also shifts the tabs down by one line each time it appears or clears.
- experiment: none (light and dark exhibits of the error-over-view state would confirm text-destructive contrast; round 2 shows none)
- precedent: none

U3 (sidebar `py-1`): no charge. 4+4px padding plus the 16px line of text-xs gives 24px, and the entries are stacked with no gap.

### ux

#### X3: Expand all / Collapse all show on tabs with nothing to fold when the pack text mentions `data-fold` (Q14, AC14, Behaviour 7)
- prosecutor: ux
- class: correctness
- where: factory/dashboard/src/lib/JobSheet.svelte:106
- evidence: the test is `t.html.includes("data-fold")` on rendered html. Inline code or a code fence that names the attribute renders as text, `<code>data-fold</code>`, and the substring matches. This job's own build.md (Round 2, oath item 3) and the spec mention `data-fold` in backticks, so the Build tab shows two buttons that do nothing. The builder's oath calls this "harmless", but AC14 says a tab with nothing to fold shows neither, and a button that does nothing is the failure Q14 was meant to remove. The factory's own packs discuss the dashboard, so this is likely, not hypothetical.
- experiment: render a pack whose tab holds only `` `data-fold` `` in prose (no `###`/trial/round folds), open it and count the Expand/Collapse buttons; expect 0, will be 2.
- precedent: none

#### X4: a failed live refresh says "Couldn't load the pack", which reads as if nothing loaded, and gives no next step
- prosecutor: ux
- class: quality
- where: factory/dashboard/src/lib/JobSheet.svelte:79
- evidence: on a refresh failure the old view stays below the line (Q15), but the text is the first-load message. The person can't tell the view below is the last good copy and may be out of date, nor what to do (the next file change retries it; no Retry control, no hint). Spec only requires "an error line", so this is wording, not an AC failure.
- experiment: none
- precedent: none

### architecture

#### A5: Q14's "has a foldable part" is decided by searching the rendered html string for a server-private attribute
- prosecutor: architecture
- class: quality
- where: factory/dashboard/src/lib/JobSheet.svelte:106 (the attribute is written in factory/dashboard/server.mjs, the `data-fold` details in packView)
- evidence: `packView` is the only place that knows which parts fold, yet the client re-derives that by sniffing markup, a second copy of the knowledge that can drift (the oath concedes #414 will write down the `data-fold` contract) and that gives the false positive in X3. The server could return `foldable: boolean` on each `PackTab` (it already builds the folds, so it is one line there and a typed field in api.ts), which also drops the client's dependence on html shape and can be tested in server.test.mjs. Today there is no test for Q14 at all, since the client has no tests and the check lives in the template.
- experiment: none
- precedent: none

A3 (request counter): no charge. The logic is right: every effect run takes a new number, and the older answer, success or failure, is dropped, which also covers job switch and close then reopen. The oath admits ordering was not exercised and the dashboard has no client tests; that is existing debt, not new here.

Q15 states: no charge. First-load failure with `tabs === null` shows the error alone (the loading line is hidden when `error` is set). Refresh failure keeps `tabs` and `current`, and a good refresh clears `error`. A job switch resets both.

### Evidence (results and checks)

# Evidence prosecutor, round 2 (job branch f7a2742)

Ran: `pnpm --dir factory/dashboard test` 20/20 pass; `check` 654 files, 0 errors, 0 warnings. Browser matrix (WebKit, dark and light) on /tmp/fx401, port 4399, now stopped.

#### V1: fixed
Fixture `blank.md` = `---\n---`. Tab labels: `Spec|Design|Questions (2)|Context|Research|Prototype|Evidence|Trials|Build|Timeline|alpha|x3|zeta|Exhibits (1)`, "V1 blank tab: false".

#### S1: fixed
Research file `research/<img src=x onerror=alert(1)>.md`: "img elements: 0", h2 texts `<img src=x onerror=alert(1)>|H|a-topic|...`, dialogs: 0 (both themes). Trial file names are restricted by `/^trial-\d+\.md$/`, so they can't carry HTML; the escape there is defence only. Screenshot `job-sheet-r2-s1-research-*.png`.

#### A2: fixed
Dangling symlink `dangling.md` in the pack: view served, no `dangling` tab, no server error.

#### A3: fixed
First live refresh held 2.5 s (carrying a body with `stale-marker-A`), second refresh with `fresh-marker-B` answered at once: final Context text has B ("has fresh B: true"), the late answer didn't overwrite it.

#### U3: fixed
Sidebar button heights: min 24 (24,24,24,24,24,24,24).

#### Q14: fixed
Buttons absent with zero folds: fixture Context, Spec; #258 Context, Timeline, migration. Present with folds: fixture Build (4), #258 Spec (9), Evidence (3), Trials (47), Build (17), Questions.

#### Q15: fixed
Live refresh 500: error line count 1, 14 tabs kept, active tab Build. Next good refresh: error line 0, 14 tabs. First-load 500: error 1, tabs 0, loading line 0.

#### X3: proved
Fixture `x3.md` = `## Notes` plus a paragraph with `data-fold` in prose and in inline code, no folds. Output: "X3 details[data-fold]: 0 Expand buttons: 1" (both themes). The `html.includes("data-fold")` test shows Expand all / Collapse all on a tab with nothing to fold, breaking AC14/Q14. Job 401's own pack: Spec and Context have no mention (no buttons, correct); Questions, Evidence, Trials and Build have real folds (15, 2, 11, 8) so no false positive occurs there in practice. Screenshot `job-sheet-r2-q14-x3-*.png`. Class: correctness, low severity (prose that mentions the attribute; the fix is to test for `<details` or return a fold flag from the server).

#### Regression
Whole AC matrix re-run; all pass. One script-side label mismatch in AC22 (`Round 2 ` vs `Round 2 (`), fold states identical to expectation; not a defect. No new charges besides X3.

## 5. Rebuttal (author witness: the builder, evidence only)

# Rebuttals, trial 2 of #401 (author witness: the builder, evidence only)

#### U5
No rebuttal. The refresh-error `<p>` at JobSheet.svelte:79 has no `role="alert"` or `aria-live`, and it is inserted above the tabs, so the view shifts down by one line when it appears.

#### X3
No rebuttal. Evidence proved it ("X3 details[data-fold]: 0 Expand buttons: 1"). The check at JobSheet.svelte:106 is a substring test, and build.md's Round 2 oath, answer 3(b), already says that a pack whose prose mentions `data-fold` shows the buttons. Calling that "harmless" there doesn't hold against AC14 (spec.md:46), which says a tab with nothing to fold shows neither button.

#### X4
No rebuttal. AC8 (spec.md:37) only asks for "the error ... as a line above it". The wording at JobSheet.svelte:79 is the same as the first-load message and doesn't say that the view below is the last good copy.

#### A5
No rebuttal. The client works out foldability from the html string (JobSheet.svelte:106), and no test covers Q14. A `foldable` field from `packView` would fix X3 as well and could be tested in server.test.mjs.

## 6. Ruling (judge agent, opus; verbatim)

V1 (trial 1, blocking): closed
- why: Evidence round 2, fixture `blank.md` = `---\n---` yields no blank tab ("V1 blank tab: false"); tab list shown has no empty label.
- next: none

S1 (trial 1, blocking): closed
- why: Evidence round 2, research file `<img src=x onerror=alert(1)>.md` renders "img elements: 0", dialogs 0 in both themes; server.mjs:182 escapes the name and server.test.mjs "research file names are escaped" covers it. Security reports no new charges.
- next: none

U5: guilty (does not block)
- why: JobSheet.svelte:78-80 confirmed, the refresh-error `<p>` has no `role="alert"`/`aria-live` and is inserted above the tabs; builder concedes. Class quality (accessibility polish on a local dev tool).
- next: add `role="alert"` (or `aria-live="polite"`) to the error line; optionally reserve its space to avoid the shift.

X3: guilty (blocks)
- why: Evidence reproduced it ("X3 details[data-fold]: 0 Expand buttons: 1", both themes); JobSheet.svelte:106 is `t.html.includes("data-fold")`, so prose or inline code naming the attribute shows the buttons, against AC14 (spec.md:46) "buttons appear only on tabs with at least one foldable part". Correctness, guilty.
- next: decide foldability from real folds, e.g. a `foldable` boolean per tab from `packView` (see A5), or at minimum test for `<details data-fold`; add the x3 fixture as a server.test.mjs case. No AC changes.

X4: guilty (does not block)
- why: JobSheet.svelte:79 uses the first-load text "Couldn't load the pack" for refresh failures too; AC8 (spec.md:37) only requires an error line, so wording only. Quality.
- next: on refresh failure, say the view below is the last good copy and will retry on the next change (e.g. "Couldn't refresh the pack: … Showing the last loaded copy.").

A5: guilty (does not block)
- why: JobSheet.svelte:106 re-derives foldability by sniffing html for a server-written attribute; no test covers Q14; builder concedes. Architecture debt, and the root cause of X3.
- next: return `foldable: boolean` on each `PackTab` from `packView`, type it in api.ts, test it in server.test.mjs; this fix also closes X3.

Remarks: none.

## 7. Verdict

Tier low. Blocking: X3 (guilty correctness, AC14). Trial 1's V1 and S1 are closed. U5, X4, A5 are guilty but non-blocking (quality/architecture); A5's fix is the recommended way to close X3. No charge carries `spec-change: yes`; nothing escalated to the user. Back to the builder for X3, then merge per low-tier rules.

Architecture debt filed: none new (A5 is fixed with X3). Precedents: none proposed.
