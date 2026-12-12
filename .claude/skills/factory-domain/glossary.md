# Words and glossary entries

Read when a word conflicts with `GLOSSARY.md`, is vague, or names something new, and when you add or change an entry. This repo has one context: `GLOSSARY.md` at the root.

## In the conversation

- When the user's word means something other than the glossary's, say so at once: "The glossary defines X as A, but you seem to mean B. Which is it?"
- When a word is vague or has two meanings, propose the one precise term.
- Test each boundary between two ideas with a concrete edge case the user must answer.
- When the user says how something works and the code does something else, show both and ask which is right.

## The entry

- Write the entry the moment a term is resolved, not in a batch at the end.
- Write it with [`factory-write`](../factory-write/SKILL.md).
- Add only terms of this project. A general programming idea (a timeout, an error type) stays out, even when the code uses it everywhere.
- Pick one word for each idea. List the other words under `_Avoid_`.
- Define what the term is, not what it does, in one or two sentences.
- Put no implementation detail in the glossary. It is not a spec or a notes file.
- Put the term under the subheading of its group (`## AI`, …). Add a subheading when a new group forms.

```md
**Endpoint**:
Any OpenAI-compatible URL the user points Myna at.
_Avoid_: cloud provider, local server
```
