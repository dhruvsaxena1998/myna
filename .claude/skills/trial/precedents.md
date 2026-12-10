# Precedents

Case law: patterns that earlier trials found more than once. Every prosecutor whose diff touches a precedent's `paths` treats it as a standing charge: check for it first.

Rules for this file:

- **Cap: 25 active precedents.** To add one past the cap, retire or merge an existing one. The user picks which.
- **Only the user approves new ones.** A trial proposes them in its record.
- **Not a copy of `AGENTS.md` or `CODE_STANDARDS.md`.** A rule already in `AGENTS.md` or `CODE_STANDARDS.md`, a test or a lint is enforced there. A precedent holds what nothing enforces yet.
- **Promote:** once a precedent can be a test, a lint or an `AGENTS.md` rule, make it one in a follow-up and delete it here.
- **Archive:** a precedent that hasn't matched in the last 20 trials moves to `precedents-archive.md`, which isn't loaded. Count trials from the records committed in factory packs (`docs/factory/*/trial-*.md`); hand-run trials are not counted.

Format, at most 3 lines each:

```
### P<n>: <pattern, one line>
- detect: what to look for in a diff
- paths: globs it applies to | hits: <n> | last: YYYY-MM-DD
```

## Active

### P1: A one-shot script that writes to an external system acts on state captured earlier, with no lock and no re-check before it writes or deletes
- detect: a create, close or comment loop keyed on numbers from a table or from a preflight list, with no lock file and no check of live title or body; or a local delete justified by remote content that is never re-read
- paths: docs/factory/**/apply.sh, scripts/** | hits: 4 | last: 2026-12-02

### P2: Text published to GitHub carries a bare `#NNN` that means another repo's issue
- detect: `#[0-9]+` in an issue or comment body near an upstream project's name, instead of `owner/repo#N` or a URL
- paths: docs/factory/**/migration/**, **/*.md sent with gh | hits: 1 | last: 2026-12-02

### P3: A localhost HTTP listener trusts any `Host` header, or puts raw error text in a response
- detect: `http.createServer`/`listen` on 127.0.0.1 with no `Host` allow-list before acting on a request (DNS rebinding gets past content-type checks); a response body built from `e.message` or `String(e)`
- paths: factory/dashboard/**, scripts/**, extension/** | hits: 4 | last: 2026-12-04

### P4: A charge asks to undo what an acceptance criterion pins, or a scope choice the user made in `questions.md`
- detect: the fix would change a behaviour an AC states word for word, or reverse an answered question; acquit as matching the spec, and escalate only when the charge shows a case the user didn't foresee
- paths: ** | hits: 4 | last: 2026-12-08

### P5: When saving or reading a user's explicit choice fails, the code falls back to a default that can do the opposite of that choice
- detect: an `Err` from persisting or reading a pick, setting or consent that is logged or `.ok()`'d, after which a default is used; check the default can't contradict the choice (e.g. send data off the Mac after a Local pick). A fix that reorders the removal of a fallback copy and a store write: check what is left when that write fails in the state that made the fallback, and that a two-store clear (column, then file) puts the first back when the second fails
- paths: src-tauri/src/** | hits: 8 | last: 2026-12-09

### P6: An event that mirrors state held under a lock is emitted after the lock is released, so a stale event can overwrite a newer one
- detect: a `.lock()` whose guard ends in one statement, followed by an emit or notify about what it held; check every path that changes that state emits under the same lock. Also a read of state moved out from under the lock that guards its writes, then written back under that lock
- paths: src-tauri/src/** | hits: 2 | last: 2026-12-09

### P7: Per-meeting state (memory, side files, the folder) outlives a Delete and is picked up by a new meeting that reuses the id (`meeting.id` has no AUTOINCREMENT)
- detect: a per-meeting store keyed by id that Delete clears best-effort (`let _`) or after a gap, and that a later read trusts before the database
- paths: src-tauri/src/** | hits: 2 | last: 2026-12-07

### P8: A model or backend kept loaded in a slot stays there after a run fails, so a backend error state is reused by every later call
- detect: a cached model or session reused after an `Err` from a run, with no drop or reload; check what the backend does after a failure (ggml Metal keeps an error state until the backend is created again) and that a retry does not hit the same broken instance
- paths: src-tauri/src/** | hits: 1 | last: 2026-12-08
