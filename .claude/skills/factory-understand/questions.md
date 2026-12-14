# A round of questions

Read before you ask. The factory shows its questions the same way (`.claude/skills/factory/SKILL.md`, *Every step*, *Questions*).

- Ask every question of the frontier in one message, blocking ones first. Number them after the highest `Q<n>` asked so far.
- A question whose answer hangs on another question of this round waits for a later round.
- Show each one in full, in this form:

  ```
  ❓ **Q<n> - <title>** (blocking | not blocking): <the question in plain words>
  - <option>
  - <option>

  💥 <the impact: what goes wrong in the app, who notices, how often, cost to change later>

  ➡️ <the recommended option and why>
  ```

- Word each one so "yes" takes the recommendation, and so the user can answer it without reading other files.
- Label it by the rule in `.claude/skills/factory/formats/questions.md`. Don't ask the user to confirm a label.
- Before the first non-blocking question, write one line: the user can answer any of them, move one to blocking, or take the recommendations.
- After the answers, settle what they decide, work out the new frontier, and ask it as the next round.
