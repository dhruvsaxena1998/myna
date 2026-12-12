---
name: factory-domain
description: Where Myna's knowledge lives and how to keep it current. Use before you work on a feature or area, when a term, decision or file location is unclear, and when a change must update the glossary, an ADR or a wiki page.
---

# Domain

The knowledge base is the files below. This skill holds none of it: it says which file answers which question, and what each change must update. A fact you can look up here is yours to find, never the user's.

1. **Find the source** for your question, and read only that:

   | Question | Source |
   |---|---|
   | What does this word mean here? | `GLOSSARY.md` |
   | How does feature X work today, and which files make it up? | its page in `docs/wiki/product/stories/` (index: `docs/wiki/product/stories/README.md`); the lead's **Code:** line lists its files |
   | Why was it built this way, why not another way? | the page's *Decisions*, then the pack or issue each one links |
   | What must it always or never do? | the page's *Requirements* |
   | Which decision binds the whole app or area? | `docs/adr/` |
   | How does the factory or other dev tooling work? | `docs/wiki/factory/`, `AGENTS.md` |
   | What did research or a live run find? | `docs/wiki/research/`, `docs/wiki/local-ai/` |
   | What is planned, open or in progress? | GitHub issues and milestones (`docs/agents/issue-tracker.md`), never the wiki |

   The wiki index is `docs/wiki/README.md`. A page says what is true today in one line per fact, with a link to the source of each line: follow the link for the details, and don't treat the page as the details.
2. **Use what you read.** Name each domain idea with its glossary term, in prose, code, test names, issues and PRs, and never a word under its `_Avoid_`. When your work contradicts an ADR or a page's *Decisions*, say so with its link before you go on; don't override it in silence.
3. **When the code and a page disagree,** the code is what is true. Say which, and fix the page in the change that found it, or file an issue when the fix is outside your task.
4. **Keep it current, in the same commit as the change:**
   - A change to what a feature does: its page's *How it works today*, *Requirements* or *Decisions*, in the page format of `docs/wiki/README.md`. A new, moved or deleted main file of the feature: its **Code:** line. A user-visible change: `README.md` too (`AGENTS.md`, *Shipping*).
   - A new term, or a term whose meaning changed: `GLOSSARY.md`, with [glossary.md](glossary.md).
   - A decision that is hard to reverse, surprising and a real trade-off: an ADR, with [adr.md](adr.md).
   - A change to the factory or other dev tooling: its page in `docs/wiki/factory/`.
   - A new page: add it to its index.

Done when: each fact you used came from its source in step 1; every term matches `GLOSSARY.md`; every ADR or decision you contradict is named with its link; and each update in step 4 that your change calls for is in the same commit.
