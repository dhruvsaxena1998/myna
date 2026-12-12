# A map

Read when the decisions are still open and the way to the end can't be seen yet. A map plans: each ticket settles a decision, and the map is done when nothing is left to decide before someone does the work. When you feel the pull to do the work itself, you have reached the edge of the map: hand off. The map's *Notes* may allow work in the map; without that, produce decisions, not deliverables. The `gh` commands for each operation are in `docs/agents/issue-tracker.md`, *Wayfinding operations*.

## The map issue

One issue labelled `wayfinder:map`, in the effort's milestone. It is an index: one line per decision with a link to the ticket that holds it, never the decision's detail. Open tickets aren't listed: they are found by query. Its body:

```markdown
## Destination
<what the end of the map is: a spec, a decision, or a change. One or two lines.>

## Notes
<the domain, the skills each session reads, standing preferences>

## Decisions so far
- [<closed ticket title>](link): <one-line gist of the answer>

## Not yet specified
<the fog: questions in scope you can't state precisely yet>

## Out of scope
- [<closed ticket title>](link): <gist>, and why it is out
```

## Tickets

A ticket is a child issue of the map, in its milestone. Its body is `Part of #<map>`, its blockers, and `## Question`: the decision it settles, sized to one session. Its only label is one `wayfinder:` type, never a triage label: a ticket is a decision, not build work.

| Type | Who | Settled by |
|---|---|---|
| `wayfinder:research` | the agent alone | a subagent with [`factory-prove`](../factory-prove/SKILL.md) `research.md` |
| `wayfinder:prototype` | with the user | [`factory-prove`](../factory-prove/SKILL.md) `prototype.md`, linked from the ticket |
| `wayfinder:grilling` | with the user | [`factory-understand`](../factory-understand/SKILL.md), the default |
| `wayfinder:task` | the agent, or the user from your exact checklist | doing work a decision waits on (an account, access, data moved); its answer records the facts later tickets need |

A ticket worked with the user settles only through the user's own answers: never answer for them. The frontier is the open tickets whose blockers are all closed and that nobody is assigned to. Link an asset from the ticket; don't paste it in.

**Fog or ticket?** When you can state the question precisely now, even if it is blocked, make a ticket. When you can't, write it under *Not yet specified*, as loosely as you see it; don't cut it into ticket-sized pieces. A ticket that turns out to sit past the destination is closed, with one line under *Out of scope*, and stays out of *Decisions so far*. Out of scope never comes back into this map.

## Chart a map

1. Settle the destination with the user ([`factory-understand`](../factory-understand/SKILL.md)). It fixes the scope.
2. Ask again, breadth first, across the whole space: the open decisions and the first steps you can take now. When this finds no fog and the whole way fits one session, no map is needed: stop and ask the user how to go on.
3. Create the map: *Destination* and *Notes* filled in, *Decisions so far* empty, the fog under *Not yet specified*.
4. Create each ticket you can state now. Then, in a second pass, add the blocker lines and cross-references with the real issue numbers: a placeholder `#<n>` links to an unrelated issue.
5. For each research ticket, start a subagent at once. It writes its findings on a `research/<name>` branch that is pushed but never merged and has no PR, and links the branch from the ticket.
6. Stop. Charting settles no ticket.

## Work a map

Settle one ticket per session; research tickets are the exception. Other sessions may edit the map and its tickets at the same time.

1. Read the map issue, not every ticket body.
2. Take the ticket the user named, or else the first one on the frontier. Assign it to yourself before any other work: that is the claim.
3. Settle it by the type its label names; the body never states it. Read a related or closed ticket in full when you need it, and the skills *Notes* names.
4. Post the answer as a comment under `## Answer`, close the ticket, and add its line to the map's *Decisions so far*, as the tracker doc's *Resolve* says.
5. Create the tickets the answer made clear (create, then wire), and delete each from *Not yet specified*. Close a ticket that now sits past the destination, as *Out of scope*. Update or close tickets the decision made wrong.
