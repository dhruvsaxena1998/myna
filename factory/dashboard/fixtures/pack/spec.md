---
id: 9
title: Fixture job
issue: https://github.com/o/r/issues/9
created: 2026-12-01
---

## Summary

The list shows rows, and the sheet is wider. Out: paging.
Risk tier: low. 3 criteria: 2 by `[test]`, 1 by `[reading]`.

## Problem

First para.

Second para.

Third para.

## What changes

The words used here are in [`context.md` › Glossary](context.md#glossary). How it is built is in [`design.md`](design.md).

1. The list shows rows.
2. The sheet is wider.

## Must never happen

1. A row is lost. Check: AC2.

## Acceptance criteria

### The list

| AC | Check | Criterion |
|---|---|---|
| AC1 | [test] | The list shows one row per job. |
| AC2 | [test] | No row is lost on reload. |

### The sheet

| AC | Check | Criterion |
|---|---|---|
| AC3 | [reading] | The sheet is 720 px wide. |

## Out of scope

- Paging.

## Risk

No row of `risk.md` above Low matches. Tier: **low**.
