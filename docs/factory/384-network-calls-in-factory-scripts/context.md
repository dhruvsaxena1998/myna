# Context

- [`docs/adr/0004-software-factory.md`](../../adr/0004-software-factory.md): the factory's stages; enrich checks the pack before the builder spends hours on it, which is where this rule is enforced.
- [#382](https://github.com/dhruvsaxena1998/myna/issues/382): the #258 retrospective; the 4 h of network hangs this job prevents, and why a shared library was dropped.
- [`docs/factory/258-move-scratch-tracker-to-github/apply.sh`](../258-move-scratch-tracker-to-github/apply.sh): the script that hung; its `gh` wrapper (`spawnSync` with no `timeout`) is the pattern to avoid, and its lock and "re-run to continue" handling show a re-run that skips done work.
- [`.claude/agents/factory-enrich.md`](../../../.claude/agents/factory-enrich.md): gets the new check, beside its *Complete* check (partial failure, quit partway through).
- [`.claude/agents/factory-builder.md`](../../../.claude/agents/factory-builder.md): gets the rule the builder follows and the macOS `timeout` substitutes.
- [`.claude/skills/factory/SKILL.md`](../../../.claude/skills/factory/SKILL.md): a data job's script runs only after the user approves, as `waiting: apply`; that run is the long run `caffeinate -i` covers.
- [`.claude/skills/trial/risk.md`](../../../.claude/skills/trial/risk.md): sets the low tier for a docs-only diff.
- [`.claude/skills/writing-for-agents/SKILL.md`](../../../.claude/skills/writing-for-agents/SKILL.md): both agent files are read by agents, so the new text follows it.
