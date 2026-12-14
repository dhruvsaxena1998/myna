---
tier: low
blocking: []
findings:
  F101: follow-up
  F102: follow-up
---
## Verdict

Tier low. No blocking findings. Two follow-ups, both smells in `scripts/factory-ledger.mjs`, filed in [#563](https://github.com/dhruvsaxena1998/myna/issues/563).

The diff touches no row of `risk.md`: no stored data of the app, no names a build looks up, no concurrency, sandbox, permissions or signing, IPC, background work, extension or shared frontend state. It is dev tooling: the ledger script and its tests, the factory skill's rules, docs, and one allow rule for factory branches in `.claude/settings.json` that the owner approved (Q21).

Reviewed range: `1b84a59b..HEAD`, without the pack.

## Frozen tests

`node scripts/frozen-tests.mjs`: 19 frozen tests unchanged.

## Spec

No findings. The reading criteria AC21 to AC24 match their spec lines, every changed file traces to a criterion, the wiki pages `context.md` lists carry their entries, and ADR 0007 exists. AC1 to AC20 rest on the frozen tests, which pass.

## Standards

No rule of `CODE_STANDARDS.md` has `paths` that match a changed file, so only the smells were checked.

### F101: The same "lose owner wait and machine time" marker is written twice

- axis: standards
- where: scripts/factory-ledger.mjs:248, scripts/factory-ledger.mjs:284 (and the near copy `LOG_KEYS`, lines 176 and 180)
- failure: `mark` and `lost` have the same body. A later change to the set of numbers a lost event marks could update one copy and not the other, so two kinds of lost line would mark different sets.
- impact: a ledger marks the wrong numbers partial for one kind of bad log line — the owner — only after a future change misses a copy
- source: Duplicated code
- ruling: follow-up. No failure today.

### F102: One-letter and role-blind names in the turn walk

- axis: standards
- where: scripts/factory-ledger.mjs:376, :440, :447, :660, :692
- failure: `own`, `other`, `c`, `$` and `tok` don't say which job's line or which cursor they hold, inside a 190-line function.
- impact: slower, error-prone edits to the turn rules — the builder — each time the function changes
- source: Mysterious name
- ruling: follow-up. No failure today.

## Correctness

No findings. The 21 ledger tests pass (`node --test tests/factory-ledger.node-test.mjs tests/factory-ledger-edges.node-test.mjs`). Against *Must never happen*, no failure in normal use or after one fault. The security pass: git runs through `spawnSync` with an argument array and no shell, the id must be digits, every value in `ledger.md` is a number, a time, the head hash or a name checked against a pattern or a fixed list, and errors print one fixed line.

## Manual checks

None.
