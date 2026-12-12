# Writing for an agent

An agent runs a document the same way each time only when the document leaves it one path. These are the levers.

## Pointers and load

- A **pointer** is a line that names material elsewhere and says when to read it: a skill's description, a line in `AGENTS.md`. Its words, not its target, decide when the agent reads the material. Put the key word first. Write one trigger per case the material handles; synonyms for one case are one trigger.
- **Context load** is what sits in every turn: `AGENTS.md`, every skill description. **Cognitive load** is what the person must remember. Move material behind a pointer to cut context load; a pointer the person must remember costs cognitive load. Spend that only where a person's choice matters.

## Where each piece goes

From most to least immediate: the steps in the file; reference in the file; reference in another file behind a pointer. Inline what every path through the document needs. Move behind a pointer what only some paths need. Keep a concept's definition, rules and exceptions under one heading. A document too long for its job thins the agent's attention on every line: move reference out, or split it.

## Steps

End each step on a **done-when** line the agent can check. A vague end ("understood") invites stopping early. Make it checkable first; make it demanding ("every modified model accounted for") to get thorough work. Split a run of steps only when the later steps tempt the agent to rush the current one, and only across a real boundary (a subagent or a hand-off).

## Words

- Use a **leading word**: one word the model already knows that carries a whole behaviour (_tight_ loop, the test goes _red_). Repeat the word, not its definition. Replace a phrase used in three places with one word.
- Say what to do. A ban puts the banned thing in mind. Keep a "never" only for a hard guardrail you can't state positively, and pair it with the target.

## Pruning

- One meaning, one place. A copy costs tokens, drifts, and makes the meaning look more important than it is.
- Don't restate what the agent can look up in one step (`package.json`, the config, `--help`). Write what it can't find: the unwritten rule, the reason, the trap.
- Delete each sentence that doesn't change what the model would do anyway. Settle a disagreement about that by running the document.
- Delete each line that no longer bears on the task. Shorter documents stay true longer.
