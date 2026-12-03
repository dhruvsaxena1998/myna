// PROTOTYPE (#396): writes job 258's spec.md in the proposed structure. Original text is kept word for word;
// only the new sections (Summary, What changes, Must never happen) and the check tags are added.
import { readFileSync, writeFileSync } from 'node:fs';
const src = readFileSync('../../../docs/factory/258-move-scratch-tracker-to-github/spec.md', 'utf8').split('\n');
const lines = (a, b) => src.slice(a - 1, b).join('\n');
const ac = Object.fromEntries(src.filter(l => /^- \*\*AC\d+\*\*/.test(l)).map(l => [+l.match(/AC(\d+)/)[1], l]));
const check = n => [5, 13, 15, 18].includes(n) ? 'reading' : [36, 37].includes(n) ? 'after apply' : 'test';
const text = n => ac[n].replace(/^- \*\*AC\d+\*\*( \*\(after apply\)\*)? /, '');
const group = (title, ns) => `### ${title}\n\n| AC | Check | Criterion |\n|---|---|---|\n${ns.map(n => `| AC${n} | \`[${check(n)}]\` | ${text(n)} |`).join('\n')}\n`;
const out = `${lines(1, 6)}

## Summary

- Every tracker file under \`.scratch/\` becomes a GitHub issue, a comment on the issue that already tracks it, or a closed issue with proof. Product docs, decisions and research notes move to \`docs/wiki/\`.
- No GitHub write, no PR and no deletion happens before the owner approves the migration table.
- No app code changes. Tier low; the irreversible steps wait for approval anyway.
- 40 acceptance criteria: 34 checked by test, 4 by reading, 2 after apply.

${lines(8, 10)}

## What changes

${lines(14, 14)}

- Each scratch ticket, spec, map or idea becomes a new issue (open, or closed with proof), or one comment on its existing twin with only what is newer.
- Open GitHub issues whose work is done are closed with evidence.
- Product docs, decisions and research notes move to \`docs/wiki/\`, with an index.
- Repo docs point at GitHub Issues and \`docs/wiki/\`.
- The migrated local files are deleted, as the last step.

How the builder does this is in [design.md](design.md).

## Must never happen

- A GitHub write or a PR before the owner's approval line, whatever the tier (AC21, [Q11](questions.md)).
- An edit to an existing issue's title or body. The only edits allowed are three milestone moves (AC35, [Q7](questions.md), [Q21](questions.md)).
- A leak in any public text (AC16 to AC22, [Q2](questions.md)).
- A deletion before every GitHub call succeeded, of a file edited since it was read, or of a file git tracks (AC32, AC34).
- A duplicate issue or comment on a re-run (AC31, AC32).
- A change to app behaviour (AC28).

## Acceptance criteria

${lines(135, 135)} The *Check* column says how each is checked: \`[test]\` by a script or command, \`[reading]\` by a person or agent reading, \`[after apply]\` once apply has run.

${group('Migration table', [1,2,3,4,5,6,7,8,9,10])}
${group('Done-ness', [11,12,13,14])}
${group('Public text and leaks', [15,16,17,18,19,20,21,22])}
${group('Wiki and docs', [23,24,25,26,27,28,29,38])}
${group('Apply script', [30,31,32,33,34,35,39,40])}
${group('After apply', [36,37])}
${lines(193, 203)}

## Risk

${lines(207, 209)}
`;
writeFileSync('packs/258-move-scratch-tracker-to-github/spec.md', out);
console.log(Object.keys(ac).length, 'ACs');
