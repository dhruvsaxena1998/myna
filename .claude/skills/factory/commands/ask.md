# Ask

Part of the [factory skill](../SKILL.md). Its *Every step*, *Receipts* and *Handoff* rules apply here.

`/factory ask <query>` answers a "what", "why" or "why not" question from the wiki.

1. With no query, print `/factory ask <query>` and stop. Read nothing.
2. Read `docs/wiki/README.md`, then the pages its index names for the query's subject. Follow the links of those pages into packs (`docs/factory/`), ADRs (`docs/adr/`) and `GLOSSARY.md`, as far as the question needs. Answer from these files only.
3. Answer the question first. End with `Sources:` and one line per file the answer uses: the path from the repo root, with the section, `Q<n>` or `AC<n>` when the file has one (`docs/factory/429-factory-rules-file-overrides-defaults/questions.md Q7`). Every statement in the answer comes from a listed source.

- **Read only.** Write no file: no `state.md`, no `events.md` line, no pack file, no wiki page. Make no commit, and create no issue, worktree or job. Start no dashboard and no other process that keeps running. A command that only reads, such as `git log`, is allowed.
- **A gap.** When a pack that a page links holds the answer and the page doesn't state it, answer from the pack, name the page and the pack, and suggest `/factory status <id>` with that pack's id, which fixes the page. When a page and a pack it links say different things, give both statements with their sources, say which file is newer by its last commit date (`git log -1 --format=%cs -- <file>`), and suggest `/factory status <id>` with that pack's id. Never pick one without saying so.
- **Not recorded.** When no file you may read holds the answer, say that the wiki doesn't record it, list the files you read, and state nothing as fact. When the subject's page holds the not-filled marker (`docs/wiki/README.md`, *Page format*), say that the page isn't filled yet. Answer from its *Plan (history)* only when you say that this is the plan and not what works today.

Done when: the answer and its `Sources:` list are shown, or the user is told that the wiki doesn't record the answer.
