---
name: factory-understand
description: Understand the request before acting. Use to start an interview or spec, review a spec or diff without its conversation, on an unclear request or new term, "grill me", "in your own words".
---

# Understand

A small, clear request needs only steps 1 to 3, in a few lines.

1. **Read what you were given**: the request, the issue and its comments, or the files your brief names. A review without the conversation reads no record of it. Then find what the repo already knows with [`factory-domain`](../factory-domain/SKILL.md): the glossary, the ADRs and the feature's page with its **Code:** line, and read the code the request touches. A fact you can look up is yours to find, never the user's.
2. **Restate it** in plain words, with no jargon the user didn't use:
   - **Goal:** what is true when the work is done, in one to three sentences. Name no solution.
   - **Problem:** what is wrong or missing today, and for whom.
   - **Not asked:** what a reader could think is in scope, but the request doesn't ask for.
   - **Unsure:** each point the source allows more than one reading of, with the readings. Pick none silently.

   When a confirmed goal exists (in the factory, the newest `The goal, in my words` entry), compare yours line by line, and for each difference name the source line that led you to your reading. A review stops here.
3. **List the assumptions**: what the work relies on that nobody checked. Settle each one you can from the code, with its `file:line`; the rest go to [`factory-prove`](../factory-prove/SKILL.md). When a simpler way exists, say so. When something confuses you, stop, name it, and ask.
4. **Map the decisions** as a tree: the frontier is every decision whose prerequisites are settled. For a feature, add each topic of [coverage.md](coverage.md). A question that needs a fact waits for a subagent to find it; the rest of the frontier doesn't.
5. **Ask the whole frontier in one round**, in the form of [questions.md](questions.md), and wait: the decisions are the user's.
6. **Pin the words.** A word that conflicts with `GLOSSARY.md` or is vague, and a term the work names for the first time: `factory-domain`'s [glossary.md](../factory-domain/glossary.md). A decision that is hard to reverse: its [adr.md](../factory-domain/adr.md).
7. **Repeat** steps 4 to 6 with each round's answers until the frontier is empty. For a spec by hand, outside the factory: [spec.md](spec.md).

Done when: the restatement has its four parts and every **Unsure** point has two readings; each assumption is settled at a `file:line` or listed for a probe; each coverage topic is asked or ruled out in one line; the frontier is empty; and the user confirmed the shared understanding before you act.
