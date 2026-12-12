# `tests.md`

Part of the job files format, [format.md](../format.md). Its *Writing rules* apply.

From #523 on. Frontmatter:

```yaml
frozen: 3f2a9c1e…   # the commit the tests were frozen at; empty until the sign-off
signed: owner       # owner | reviewer; empty until the sign-off
```

Then a lead: the number of `[test]` criteria, how many tests are red and how many `already true`, and the rows that need the owner. Then `## Tests`, one table, one row per criterion, in AC order:

```markdown
| AC | Check | Test | Red because |
|---|---|---|---|
| AC1 | [test] | `src-tauri/src/stt.rs`, `ac1_local_pick_never_uploads` | `keep` is a stub (`todo!()`) |
| AC2 | [screenshot] | – | – |
| AC3 | [test] | `tests/pill.node-test.mjs`, `AC3 pill shows the pick` | already true |
```

Then `## Stubs`: one line per stub, `<file>: <signature>`, or `None.`
