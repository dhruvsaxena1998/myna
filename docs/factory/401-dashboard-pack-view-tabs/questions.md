## Open

## Answered

### Q1: Which gate does the builder run?

config.md's gate is the whole app's (Tauri build, cargo test, clippy, app UI tests), but this job only touches `factory/dashboard`.

Answer: dashboard only: `pnpm --dir factory/dashboard test` and `pnpm --dir factory/dashboard check`, as #400's Testing Decisions say. The app checks are skipped and `build.md` says so. (user)

### Q2: What happens to the Exhibits tab?

The job sheet has one today; #401's fixed tab list leaves it out.

Answer: keep it as the last tab, after Timeline, shown only when the pack has PNGs, with today's grid. (user)

### Q3: How do several research files show?

Answer: one Research tab; each `research/*.md` is a `##`-level block named after the file, listed in the sidebar. (user)

### Q4: What does the Timeline tab show until #406?

Answer: today's newest-first event list from the parsed events. #406 replaces it. (user)
