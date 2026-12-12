# `events.md`

Part of the job files format, [format.md](../format.md). Its *Writing rules* apply.

One line per milestone, appended, never edited:

```
2026-12-02 10:42 [build] builder: tests red (3 failing)
2026-12-02 10:51 [trial] foreman: C2 guilty (correctness)
```

Format: `YYYY-MM-DD HH:MM [<stage>] <actor>: <what happened>`, local time.

- `<stage>` is one of `spec`, `enrich`, `build`, `trial`, `pr`, `apply`: the job's `state.md` `stage` when the line is written, with `review` written as `trial`, and `apply` for the lines of an approved apply step. A line written once the job is `done` or `abandoned` carries the stage the job was in before it ended: `pr` for a merged job, the stage it was dropped in for an abandoned one.
- Actors: `foreman`, `spec`, `enrich`, `research`, `prover`, `test-writer`, `builder`, `review`, `gate`, `user`. Packs before #525 also have `router` and `trial`.
- A milestone is a stage change, a verdict, a gate result, a question asked or answered, a model chosen, a PR opened or merged. Not every tool call.
- The dashboard skips a line without a stage. It counts the skipped lines in the older form `YYYY-MM-DD HH:MM <actor>: <text>` and says how many in the Timeline and under *Latest*.

From #406 on, the Timeline chart of a job without `steps` places the lines without a stage by their actor. The raw event tables and *Latest* still skip them.
