# Coverage

Read for a feature or a change to one, before the interview ends. Ask about each topic that applies, or record in one line why it doesn't. The factory's spec review asks the same list, so a topic you skip comes back one stage later.

- **New states:** each state or moment the change creates (a time window, a mode, something in progress). Ask every topic below inside each one, and what the user sees there. "As today" can't answer a state that doesn't exist today.
- **States:** empty, loading, error, and first run.
- **Partial failure:** one part fails and the rest goes on.
- **Crash:** a crash or a quit partway through.
- **Older data:** what happens to data an older Myna wrote, and what an older Myna does with the data this one writes (`AGENTS.md`, *Compatibility*).
- **Second press:** a second press or a second run while the first is busy.
- **Failure model:** when a guarantee is about security or data loss (audio sent to the cloud, a file lost), settle which failures the feature must survive and which may fail loudly and do nothing (a full disk, a refused write, a crash partway).
- **Size:** whether the work is one cycle of spec, build and review, or slices: more than one outcome that ships on its own, more than one feature, about 10 or more criteria, groundwork first, or mixed risk. In the factory the foreman checks this (`factory/stages/2-spec.md`, *Size*); by hand, split it with `factory-plan`.
- **Assumptions:** each thing the work relies on that nobody checked (`SKILL.md` step 3).
