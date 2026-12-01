# Oath

A witness answers all seven questions about the change on trial. Each answer is concrete: name files, functions, commands. Where you don't know, write "don't know". A guess presented as fact is worse than a gap you admit.

1. **Architecture:** which components changed, and how does data flow through them, before and after? Name the entry points (commands, events, threads) and where state lives.
2. **Why this approach:** which alternatives existed, and why weren't they chosen?
3. **Assumptions:** which ones could be wrong (about the OS, a CLI, timing, input, existing data)? For each, what breaks if it is wrong?
4. **Races & failure:** where can two things interleave? What happens on a crash, an app quit or an error partway through? What happens when an older Myna build reads data this one wrote?
5. **Proof:** the exact commands, tests or app steps that show it works. Give each one's expected output.
6. **Blast radius:** what else calls, reads or depends on the changed code? Which side effects are intended?
7. **Not tested:** what's left unverified, and why?
