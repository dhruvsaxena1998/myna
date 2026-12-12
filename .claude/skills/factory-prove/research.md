# Outside sources

Read when the claim is a fact only outside sources hold: a library's API, macOS behaviour, a vendor's terms.

1. Start a background `general-purpose` subagent for the reading, so your work goes on. A subagent can't call the Skill tool, so its brief names this file.
2. It reads primary sources: official docs, source code, specs, first-party APIs. It follows each claim back to the source that owns it, not to a write-up of it.
3. It writes one Markdown file and cites the source of each claim.
4. It saves the file where such notes live: `docs/wiki/research/<topic>/` with a line in `docs/wiki/README.md` *Research*; in a factory job, the pack's `research/<topic>.md`. It says where.
5. Wait for it only when the next step needs the fact.
