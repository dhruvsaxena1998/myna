# `verify.md`

Part of the job files format, [format.md](../format.md). Its *Writing rules* apply.

Frontmatter, rewritten for the newest round:

```yaml
proved: 5/6        # criteria proved as of the newest round / the spec's criteria
failing: [AC4]     # ids of the criteria whose result is fail as of the newest round; [] when none
```

- `proved` is `<n>/<m>`: the acceptance criteria proved as of the newest round over the spec's criteria. It is the same value as `state.md` `verify`, and never a count of table rows: a retrial's matrix may group or split criteria.
- `failing` lists the ids of the criteria whose result is fail as of the newest round, `[]` when none.

Then, before the first `##`, the lead: the line `<n>/<m> proved`, followed by the failing rows. Then the rounds (*Rounds*), each with its acceptance matrix and, below it, its manual checklists.
