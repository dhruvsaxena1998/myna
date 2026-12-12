# PR body

Use this template. Its headings and bold labels keep their form; the words inside follow `style.md`. Use the words of `GLOSSARY.md`. No preamble.

```markdown
## Summary

<diagram, diff sketch, or tree>

## Evidence

- **Before:** <screenshot, output, or failing test run>
  **After:** <screenshot, output, or passing test run>

## Merge danger

**Door:** <one-way or two-way>

<optional: what makes it so>

**Blast radius:** <one word>

<optional: what could break after the merge>
```

## Summary

Show the change in the smallest view that makes the point, next to a line of text. Keep only the calls, files, props, states and boundaries the reader needs. One view is usual; use more only when each adds something.

| Shows | Use |
|---|---|
| Logic or an algorithm | pseudocode (`on(save)`, `if unchanged → return cached`) |
| Runtime control flow | a call tree, indented by call |
| UI structure | a component tree with the state and module boundaries that matter |
| What each file does, a broad refactor | a shallow file tree with a comment per line |
| Interaction or data flow | a Mermaid sequence diagram |
| What changes in a shape that already exists | a `diff` block of the tree, call tree or state flow, `+` and `-` lines only where it changes |
| A target shape the reader copies, or mostly new code | the whole block |

## Evidence

A before and an after. A screenshot is best for a visual change, when the environment can take one. Next best: the test that failed and now passes (as pseudocode or its name), or the command output.

## Merge danger

- **Door:** two-way when the change is cheap to roll back; one-way when it destroys data or locks in a decision.
- **Blast radius:** everything the change could affect: layout shift, callers and consumers that break, other screens or platforms. Think through each one.
