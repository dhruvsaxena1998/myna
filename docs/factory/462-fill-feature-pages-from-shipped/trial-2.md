---
tier: low
blocking: []
charges:
  C1: acquitted
  C2: acquitted
---

## Verdict

Tier low. No blocking charges. The retrial of C1 and C2 on build round 2 acquits both, and the acceptance matrix holds 24/24.

## Tier

Low, as trial 1: the round 2 diff (`git diff 55e8e98..HEAD -- docs/wiki`) changes four lines in `docs/wiki/product/stories/04-dictation.md` and `10-ai-providers.md`.

## Charges

The retrial reruns only C1 and C2 from [trial 1](trial-1.md), on the new diff. Evidence rechecked both; no new charge.

- **C1:** no shared run of five words or more on 04:40; the longest shared run is four words on 04:59 ("the first key and") and 10:39 ("the keychain sign in"). Meaning unchanged in all three. 15:22 and 10:42, ruled optional, are as they were.
- **C2:** the item now also links `fnkey.rs` at commit e55013d, lines 1 to 3; line 3 there reads "a listen-only tap would need Input Monitoring", and e55013d is on `origin/main`. The link is a file view inside that commit, beside the commit link the item already had.

## Rebuttal

The builder's round 2 record (`build.md`, *Round 2*): the three lines rewritten in the page's own words; for C2, `git log -S 'Input Monitoring'` finds no other commit and no PR, issue or note records the reason, so the commit's own diff is the record.

## Ruling

Judge's rulings, verbatim:

C1: acquitted (class quality): The three lines no longer copy their sources word for word. 04-dictation.md:40 is now "When a word might have been meant, it stays…" and issue 372 says "a missed filler is acceptable, a deleted meant word is not". 04:59 is now "they still find the first key and simply ignore the second" and commit 8107236 says "reads the first key and loses only the extra one". 10-ai-providers.md:39 is reworded against ADR 0003:5. The meaning is unchanged in all three, so AC10 holds.
C2: acquitted (class correctness): 04-dictation.md:54 now also links fnkey.rs#L1-L3 at e55013d. `git show e55013d:src-tauri/src/fnkey.rs` line 3 reads "a listen-only tap would need Input Monitoring". e55013d is on origin/main. The blob link points into the commit that the item already cites, so AC17 holds.
Remarks: none.

## Retro

None. No guilty `quality` charge in this round.
