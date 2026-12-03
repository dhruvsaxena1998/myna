# Context: #401

## Decisions

- [Issue #401](https://github.com/dhruvsaxena1998/myna/issues/401): the ticket; its criteria are the core of this spec.
- [Issue #400](https://github.com/dhruvsaxena1998/myna/issues/400), sections *Dashboard* and *Testing Decisions*: the tab and display rules, and that the pack view is tested at the server's exported functions with real packs, not mocks.
- [Issue #397](https://github.com/dhruvsaxena1998/myna/issues/397): the decision record that picked this pack-view layout.
- [ADR 0004](../../adr/0004-software-factory.md): the dashboard is read-only and renders the pack's markdown files; the pack is committed and must stay readable for old jobs.
- [`questions.md`](questions.md): Q1-Q4, the user's answers (gate, Exhibits, Research, Timeline).
- [`.claude/skills/factory/format.md`](../../../.claude/skills/factory/format.md): the pack's file names and what each holds; the source of the known-file list.
- [`.claude/skills/trial/risk.md`](../../../.claude/skills/trial/risk.md): the tier rows used in *Expected risk*.

## Glossary

`GLOSSARY.md` defines no factory terms; this spec uses `format.md`'s words (pack, job, round, trial, exhibits).

## Code

- [`factory/dashboard/server.mjs`](../../../factory/dashboard/server.mjs): `packFiles` lists the files (top level, `research/`, `exhibits/`), `/api/jobs/:id/files` and `/file` serve them, `md` is markdown-it with `html: false`. The pack view is built here.
- [`factory/dashboard/server.test.mjs`](../../../factory/dashboard/server.test.mjs): the `node --test` suite to extend; it already tests exported functions directly.
- [`factory/dashboard/src/lib/JobSheet.svelte`](../../../factory/dashboard/src/lib/JobSheet.svelte): the fixed `TABS` list, Exhibits grid and Timeline list to replace or keep; reloads on `version`.
- [`factory/dashboard/src/lib/api.ts`](../../../factory/dashboard/src/lib/api.ts): the client's endpoint calls and types.
- [`docs/factory/258-move-scratch-tracker-to-github/`](../258-move-scratch-tracker-to-github/): the real old-format pack for tests: suffixed `## Round <n> (…)` headings, `verify.md` with unheaded round 1, unknown `migration.md`, `gen/` and `migration/` subfolders, answers ending `(user)`.
- Branch `prototype/396-pack-view`, `factory/dashboard/proto-396/build.mjs`: throwaway prototype of these rules; ideas only.
