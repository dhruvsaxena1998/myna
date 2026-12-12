# `questions.md`

Part of the job files format, [format.md](../format.md). Its *Writing rules* apply.

`## Open`, then `## Answered`. Each entry is `### Q<n>: <title>`, numbered after the highest `Q<n>` already in the file.

An answered entry's first paragraph is its answer, and who gave it:

```markdown
### Q3: Keep the old list view?

**Answer:** No. The new list replaces it. (user)

The reasoning, the options and the recommendation come after the answer.
```

- Who answered is `(user)` or `(enrich)`, at the end of the answer paragraph.
- From #521 on, `Q1` is `### Q1: The goal, in my words`: the foreman's restatement of the goal and the problem, as the owner corrected it.
- An answer the owner gave by taking the recommendation reads `**Answer:** <the recommended option>. Recommendation taken. (user)`.
- An open entry has no answer paragraph: the question, the options and the recommendation.
- When a later answer replaces an entry, the entry gets ` [superseded by Q<n>]` at the end of its heading, naming the entry that replaces it: `### Q1: Keep the old list view? [superseded by Q3]`. Its own text stays as it was.

**The blocking label.** From #455 on, an open entry has `**Blocking:** yes — <reason>` or `**Blocking:** no — <reason>` as the first line under its heading. The reason is one line. A label the owner set ends with `(user)`: `**Blocking:** yes — moved by the owner (user)`.

The labelling rule, kept only here: a question is **blocking** when its answer changes scope, behaviour, stored data or risk, so that a build without the answer could build the wrong thing. A question is **non-blocking** when it is about wording, defaults or small UI details, the builder can take the recommended option, and a later change is cheap.

- An open entry with no `**Blocking:**` line counts as blocking.
- A non-blocking entry names one recommended option.
- Before #521, the builder took the recommended option of a non-blocking entry and added `**Taken for the build:** <the option taken>` under its `**Blocking:**` line. From #521 on, every entry is answered before the build, so new packs have no such line.
- Each of the two lines is a paragraph of its own, with an empty line after it, as `**Answer:**` is. Without the empty line, GitHub and the dashboard join the lines into one.

```markdown
### Q7: Call the button "Retry" or "Try again"?

**Blocking:** no — wording only, and a later change is one string.

- (a) "Retry".
- (b) "Try again".

Recommendation: (a), it fits the narrow pill.
```

A pack from before #455 has no `**Blocking:**` lines and no `### Defaults taken` entry.
