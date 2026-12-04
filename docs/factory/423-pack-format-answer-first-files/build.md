## Round 1

### What changed

- `factory/dashboard/pack.mjs`: reads only the new format. `parseEvents` takes `<time> [<stage>] <actor>: <text>` and adds `stage`. The Overview gets `summary` and `changes` as the HTML of `## Summary` and `## What changes`. Evidence comes from `verify.md` frontmatter `proved` and `failing`. `trialStatus` reads `tier`, `blocking`, `charges` and the first paragraph of a leading `## Verdict`; charge titles keep today's heading lookup. The answer is a paragraph that opens with a bold `**Answer:**`, and the superseded chip comes from the end of the heading. Pack frontmatter goes through a helper that gives `{}` on bad YAML and drops a field of the wrong type. `packView` no longer takes `state`. Removed: the prose and ruling-heading trial rules, `failingRows`, the `## Problem` and `## Behaviour` Overview blocks, the plain `Answer:` and the `Superseded by` paragraph rules.
- `factory/dashboard/pack.test.mjs`: rewritten on the committed fixture pack. There are tests for #423 AC1 to AC8 and AC10 to AC14. The tests of the removed rules are gone, and the AC54 test is replaced by AC13's.
- `factory/dashboard/fixtures/pack/`: a new fixture pack, written wholly in the new format (AC11).
- `factory/dashboard/server.mjs`, `server.test.mjs`: `packView(job.pack)`. The AC9 `parseEvents` test, staged event fixtures, and `/view` reading `verify.md`, not `state.md`.
- `factory/dashboard/CONTRACT.md`, `src/lib/api.ts`, `src/lib/Overview.svelte`, `src/lib/JobSheet.svelte`, `src/app.css`: `summary` and `changes` as HTML fields (Overview shows them under *Summary* and *What changes*), `stage` on events, how trial and Evidence values are read. The unused `onjump`/`jump` and the `.changes` list styles are removed.
- `.claude/skills/factory/format.md`: the pack format (AC19 to AC30).
- `.claude/agents/factory-spec.md`, `factory-enrich.md`, `factory-builder.md`, `factory-router.md`, `.claude/skills/factory/SKILL.md`, `.claude/skills/trial/SKILL.md`, `.claude/skills/trial/prosecutors/evidence.md`: the writers follow `format.md` (AC31 to AC36). `judge.md` is unchanged, since it already uses the four ruling words.
- This pack on the board: I rendered it with `packView` in node, not in a browser with `pnpm factory:dash`. Tabs: Overview, Spec, Questions, Context, Design, Timeline. *Summary* and *What changes* show the spec's sections. 11 answers show, each with its `user` or `enrich` chip. Evidence is `—`, *No matrix yet*. The Timeline has stages spec, enrich and build.

### Oath

1. **Architecture:** `server.mjs` calls `parseEvents` on each job's `events.md` for the row (`lastEvent`), and `packView(pack)` for `GET /api/jobs/<id>/view`. In `pack.mjs`, `packFront` reads pack frontmatter safely. `proved`, `ids` and the `charges` check type the fields. `sectionHtml` renders a spec section. `trialStatus` builds the trial cards and *Latest trial*. `renderFile`'s `question()` builds the Questions tab. The Svelte side shows `overview.summary` and `overview.changes` with `{@html}`. No state is stored. Every value is read from the pack on each request.
2. **Why this approach:** Q3 drops the old-pack fallbacks, so each rule was replaced, not extended. `sectionHtml` re-parses the spec, so a section's `###` entries stay in its HTML ("as written"). I didn't rebuild it from `renderFile`'s split parts. The safe frontmatter helper is separate, so `state.md` and `main.md` still use the throwing `frontmatter` (design.md trap).
3. **Assumptions:** (a) markdown-it opens an inline with an empty text token before `**Answer:**`. I checked this, and the code skips empty text tokens. If a version changes that, answers stop being found. (b) YAML keeps the insertion order of `charges` keys. That holds for ids like `C1`, but an all-digit id (`1:`) would sort first. (c) A stage tag never holds spaces. A tag with a space is skipped as junk.
4. **Races & failure:** `packView` and `parseEvents` are read-only and per request. A file read mid-write gives a partial parse, the same as before. Bad YAML or a wrong type gives that field's empty state (AC12 test). Older packs render with less on the board (AC13 test). The change stores no Myna data.
5. **Proof:** `pnpm --dir factory/dashboard test` gives 79 pass and 0 fail. `pnpm --dir factory/dashboard check` gives 0 errors and 0 warnings. `pnpm --dir factory/dashboard build` ends with `✓ built`. Before the code change, the new tests failed: 19 failing on the old `pack.mjs`.
6. **Blast radius:** every job sheet and job row on the dashboard. Earlier packs lose their events, trial results, Evidence count and Overview blocks on the board. This is intended (Q3). The agent and skill files change what new jobs write. Job #384, still in spec, switches format when this merges.
7. **Not tested:** no browser or screenshot check of the Overview's new HTML blocks. The `.lead md` styling of a list inside *What changes* is unchecked. The `[reading]` criteria (AC15 to AC17, AC19 to AC36) are checked only by my own reading.

### Gate

The gate is the dashboard's three commands (spec AC18, design.md *Gate*). The app checks of `config.md` (app build, Rust tests, clippy, `pnpm check`, unit, extension and UI tests) are skipped, because the diff holds no app code (#421 `questions.md` Q9). There is no `config.local.md`.

- dashboard test: pass, 1 s
- dashboard check: pass, 2 s
- dashboard build: pass, 2 s
- tests: 80 before, 79 after. Old-rule tests were removed and new tests added; this run has 0 failing.

<details><summary>dashboard test (last lines)</summary>

```
✔ AC7: start reads the local config from root and config.md from its own checkout
ℹ tests 79
ℹ suites 0
ℹ pass 79
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
```

</details>

<details><summary>dashboard check (last lines)</summary>

```
$ svelte-check --tsconfig ./tsconfig.json
COMPLETED 657 FILES 0 ERRORS 0 WARNINGS 0 FILES_WITH_PROBLEMS
```

</details>

<details><summary>dashboard build (last lines)</summary>

```
$ vite build
✓ 735 modules transformed.
dist/index.html                    0.59 kB │ gzip:  0.37 kB
dist/assets/index-_Y4p6NeU.css    76.77 kB │ gzip: 13.06 kB
dist/assets/index-DGT8NOvh.js    242.05 kB │ gzip: 79.77 kB
✓ built in 825ms
```

</details>

### Left running

None.
