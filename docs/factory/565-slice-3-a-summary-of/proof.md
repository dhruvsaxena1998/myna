3 probes, all 3 hold, none wrong or unproven. No entry needs the owner. The settled items A1, A2, A3, A4 and A6 read as the spec says at their `file:line`, so they got no probe.

## Run 1

### A5: The one real ledger today, `docs/factory/547-slice-2-the-ledger/ledger.md`, reads with no error

**Result:** holds

- Probe: the script isn't built yet, so a scratch script ran every check of design.md *Reading a ledger* on the 547 ledger. It used `frontmatter`, `field`, `NAME` and `STAGES` from `scripts/factory-state.mjs`, and collected the name of each check that failed. `ls docs/factory/*/ledger.md` confirmed that 547 is the only ledger.
- Command: `node .scratch/probes/A5/probe.mjs docs/factory/547-slice-2-the-ledger/ledger.md; ls docs/factory/*/ledger.md`
- Output: `{"v":"1","started":"2026-12-13T10:43:31.000Z","partial":["stage_minutes","owner_wait","machine_minutes","tokens","cost"],"total":1295.6,"cost":56.1645,"counts":[20,1,29],"size":[2639,6],"fails":[]}` and `docs/factory/547-slice-2-the-ledger/ledger.md`. No check failed, and all five partial keys match `NAME`. Step 3 of design.md *Order of steps* still runs the built command on it.

### A7: The tests don't run as root, so `chmod 000` on a ledger and a read-only folder refuse the read and the write

**Result:** holds

- Probe: a scratch script printed `process.getuid()`. It set a file to `chmod 000` and read it, then set a folder holding `out.csv` to `chmod 555`, wrote a `out.csv.tmp-1` beside it (what `writeAtomic` does first) and read the old `out.csv` back. Run twice.
- Command: `node .scratch/probes/A7/probe.mjs; node .scratch/probes/A7/probe.mjs; id -u` (run from `.scratch/probes/A7/`)
- Output, the same both runs: `uid 502`, `read: EACCES`, `tmp write: EACCES`, `old bytes: old`, and `id -u` gives `502`.

### A8: `pnpm` runs a script with its current folder at the package root and puts the folder the command was typed in into `INIT_CWD`

**Result:** holds

- Probe: a scratch package `.scratch/probes/A8/package.json` with a script `where` that prints `process.cwd()` and `process.env.INIT_CWD`, run with pnpm 12.6.0 (the repo's pin) from its subfolder `sub/`, then from the package root. The repo has no `pnpm-workspace.yaml` or `.npmrc` that would change this.
- Command: `cd .scratch/probes/A8/sub && pnpm where`, then `cd .. && pnpm where`
- Output from `sub/`: cwd `…/.scratch/probes/A8`, INIT_CWD `…/.scratch/probes/A8/sub`. From the root, INIT_CWD is `…/.scratch/probes/A8`. The design's resolve against `INIT_CWD` puts `--csv out.csv` typed in `docs/` at `docs/out.csv`. Side note: `pnpm exec` does not set `INIT_CWD` (cwd `…/docs`, `INIT_CWD` undefined). It keeps the folder it was typed in as cwd, so the current-folder fallback in design step 1 resolves the path the same way.
