# `proof.md`

Part of the job files format, [format.md](../format.md). Its *Writing rules* apply.

A lead first: the number of probes and how many hold, are wrong or are unproven, and the entries that need the owner. Then one `## Run <n>` per proof run, the newest first, with one `### A<n>: <the assumption>` per assumption, its id as in `spec.md` *Assumptions*:

```markdown
### A2: SQLite can refuse at COMMIT after the file write

**Result:** holds

- Probe: a scratch test with a commit hook that returns an error.
- Command: `cargo test --manifest-path src-tauri/Cargo.toml probe_commit_refused`
- Output: `test probe_commit_refused ... ok` (the hook ran, COMMIT returned SQLITE_CONSTRAINT_COMMITHOOK)
```

- `**Result:**` is `holds`, `wrong` or `unproven`, as its own paragraph.
- A `wrong` entry says what is true instead and names the criteria and *Must never happen* items it touches. An `unproven` entry says why no probe decided it and what would.
- A later run carries an item that held and didn't change: its entry is the heading and `**Result:** holds (carried from Run <k>, unchanged)`, with no probe lines.
- With nothing to probe, the file is the single line `Nothing to probe.`
