# A spec by hand

Read when you write a spec outside the factory from what the conversation already settled. The factory writes its own spec (`factory-spec`, `.claude/skills/factory/format.md`).

1. When the conversation settled every decision, ask no more questions: write from what you know.
2. Sketch where the tests reach the feature. Prefer a seam that exists. Use the highest seam, and as few as you can: one is best. Check the seams with the user.
3. Write the spec in these sections, with the glossary's words:
   - **Problem:** what the user faces, from the user's side.
   - **Solution:** what changes for the user.
   - **User stories:** a long numbered list, `As a <actor>, I want <feature>, so that <benefit>`, one for each part of the feature.
   - **Implementation decisions:** the modules built or changed, their interfaces, schema changes, contracts, and the user's technical answers. No file paths or code: they go stale. A snippet from a prototype that states a decision better than prose (a state machine, a schema, a type) can stay, trimmed, marked as from the prototype.
   - **Testing decisions:** which modules are tested, at which seam, with tests of behaviour only, and the tests in the repo to copy.
   - **Out of scope.**
   - **Further notes.**
4. Publish it as the milestone's parent issue (`docs/agents/issue-tracker.md`) with the `ready-for-agent` label (`docs/agents/triage-labels.md`).
