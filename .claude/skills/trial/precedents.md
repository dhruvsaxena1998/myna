# Precedents

Case law: patterns that earlier trials found more than once. Every prosecutor whose diff touches a precedent's `paths` treats it as a standing charge: check for it first.

Rules for this file:

- **Cap: 25 active precedents.** To add one past the cap, retire or merge an existing one. The user picks which.
- **Only the user approves new ones.** A trial proposes them in its record.
- **Not a copy of `AGENTS.md`.** A rule already in `AGENTS.md`, a test or a lint is enforced there. A precedent holds what nothing enforces yet.
- **Promote:** once a precedent can be a test, a lint or an `AGENTS.md` rule, make it one in a follow-up and delete it here.
- **Archive:** a precedent that hasn't matched in the last 20 trials moves to `precedents-archive.md`, which isn't loaded. Count trials from the records in `.scratch/trials/`.

Format, at most 3 lines each:

```
### P<n>: <pattern, one line>
- detect: what to look for in a diff
- paths: globs it applies to | hits: <n> | last: YYYY-MM-DD
```

## Active

None yet.
