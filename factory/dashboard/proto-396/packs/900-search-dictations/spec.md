---
id: 900
title: Search past dictations from the menu bar (EXAMPLE, invented)
---

## Summary

- The menu bar panel gets a search field over past dictations.
- No stored data changes. Risk medium (UI, search index).
- 3 acceptance criteria: 2 by test, 1 by screenshot.

## Problem

Finding an old dictation means scrolling the history list.

## What changes

- A search field at the top of the menu bar panel. Matches highlight the words found.

## Acceptance criteria

| AC | Check | Criterion |
|---|---|---|
| AC1 | `[test]` | Typing two letters shows matches within 100 ms on 10,000 dictations. |
| AC2 | `[test]` | Pressing Return opens the top match in the main window. |
| AC3 | `[screenshot]` | The panel looks right in light and dark. |

## Out of scope

- Search in meetings.

## Risk

Medium: *UI* and *search index* rows of `risk.md`.
