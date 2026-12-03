# Build

## Round 1

### What changed

- `.claude/skills/wayfinder/`, `.claude/skills/to-spec/`, `.claude/skills/to-tickets/`: new. Each `SKILL.md` copied unedited from `mattpocock-skills` 1.3.1 (`agents/openai.yaml` not copied); each `SOURCE.md` copied byte for byte from `.claude/skills/research/SOURCE.md`.
- `.claude/skills/factory/SKILL.md`: step 1.1 now stops on any `wayfinder:` label (map included, whatever the other labels or state) and tells the user to use `/wayfinder`; says neither stop writes to the tracker. `--yolo` removed from the argument hint, the flags line, step 2 and the high-risk stop in step 3.
- No README change: no user-visible app feature. No GLOSSARY term or ADR: the vendoring follows ADR 0004.

### Oath (author witness)

1. **Architecture:** no runtime code. The foreman reads `.claude/skills/factory/SKILL.md`; step 1.1 now checks the issue's `labels` (already returned by tracker *Read*, `trackers/github.md`) before step 1.2 creates a worktree. The three new skills load only when the owner types `/wayfinder`, `/to-spec`, `/to-tickets` (`disable-model-invocation: true`).
2. **Why this approach:** edits are the smallest wording that meets AC6-AC14. Alternatives: a label or comment on refused issues (ruled out by Q3); exempting `wayfinder:map` (ruled out by Q2); editing the vendored text (ruled out by Q1).
3. **Assumptions:** the upstream cache at `~/.claude/plugins/cache/.../mattpocock-skills/1.3.1/` is the real 1.3.1 (if not, AC2 still matches the local copy but not GitHub's); the foreman follows the skill text (it's instructions, not code); the plugin's own `wayfinder` may still be installed, so two skills share a name on this machine until it is removed (out of scope).
4. **Races & failure:** none; Markdown only. No stored data, so older Myna builds are unaffected.
5. **Proof:** an AC check script (kept outside the repo, `/tmp/f404/check.sh`, 23 checks: AC1-AC4 per skill, AC5-AC15) run from the worktree root. Before: `2 passing, 21 failing of 23`. After: `23 passing, 0 failing of 23`. Also `git grep -i yolo -- .claude` prints nothing.
6. **Blast radius:** every `/factory` run reads the changed skill. Anyone who typed `--yolo` now gets the interview and the high-risk stop (intended). Issues with `wayfinder:` labels are now refused at intake (intended).
7. **Not tested:** no live `/factory <issue>` run on a `wayfinder:` issue (e.g. #298); the refusal is checked by reading the text only.

### Gate

gate skipped: no code changed. `git diff main --stat` lists only Markdown under `.claude/skills/` and this pack; no file under `src/`, `src-tauri/`, `extension/`, `tests/` or any config.

- AC checks (stand-in for tests): 21 failing -> 0 failing, 23 passing.

<details><summary>AC check output (after)</summary>

```
ok  AC1 wayfinder
ok  AC2 wayfinder
ok  AC3 wayfinder
ok  AC4 wayfinder
ok  AC1 to-spec
ok  AC2 to-spec
ok  AC3 to-spec
ok  AC4 to-spec
ok  AC1 to-tickets
ok  AC2 to-tickets
ok  AC3 to-tickets
ok  AC4 to-tickets
ok  AC5
ok  AC6
ok  AC7
ok  AC8
ok  AC9
ok  AC10
ok  AC11
ok  AC12
ok  AC13
ok  AC14
ok  AC15
23 passing, 0 failing of 23
```

</details>

### Processes left running

None.
