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
- `Q1` is `### Q1: The goal, in my words`: the foreman's restatement of the goal and the problem, as the owner corrected it. A later entry titled `The goal, in my words` supersedes it when the goal is narrowed to one slice (step 2, *Size*). The confirmed goal is the newest such entry that is not superseded.
- An answer the owner gave by taking the recommendation reads `**Answer:** <the recommended option>. Recommendation taken. (user)`.
- An open entry has no answer paragraph: the question, the options and the recommendation.
- When a later answer replaces an entry, the entry gets ` [superseded by Q<n>]` at the end of its heading, naming the entry that replaces it: `### Q1: Keep the old list view? [superseded by Q3]`. Its own text stays as it was.

**The blocking label.** An open entry has `**Blocking:** yes — <reason>` or `**Blocking:** no — <reason>` as the first line under its heading. The reason is one line. A label the owner set ends with `(user)`: `**Blocking:** yes — moved by the owner (user)`.

**The impact line.** Every open entry has `**Impact:** <what goes wrong> — <who notices> — <how often> — <cost to change later>` as its second line, in plain words about the app, not the code: what the user sees or loses, or what breaks for the developer, if the recommended option is wrong. *Who notices* is `the user`, `the owner`, `the builder` or `nobody`. *How often* is `normal use`, `after one fault` or `rare` (two faults together; `factory-enrich`, *A gap is likely*). A review finding has the same line as `- impact:`.

The labelling rule, kept only here: a question is **blocking** when its answer changes scope, behaviour, stored data or risk, so that a build without the answer could build the wrong thing. A question is **non-blocking** when it is about wording, defaults or small UI details, the builder can take the recommended option, and a later change is cheap. A question whose impact is `rare`, or that nobody but the builder notices, is non-blocking.

- An open entry with no `**Blocking:**` line counts as blocking.
- A non-blocking entry names one recommended option.
- Each of these lines is a paragraph of its own, with an empty line after it, as `**Answer:**` is. Without the empty line, GitHub joins the lines into one.

```markdown
### Q7: Call the button "Retry" or "Try again"?

**Blocking:** no — wording only, and a later change is one string.

**Impact:** the retry button reads a little differently — the user — normal use — one string.

- (a) "Retry".
- (b) "Try again".

Recommendation: (a), it fits the narrow pill.
```
