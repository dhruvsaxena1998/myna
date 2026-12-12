# 11: Folders

Tracked in GitHub: no milestone of its own; related: [milestone “Save meetings as Markdown”](https://github.com/dhruvsaxena1998/myna/milestone/22) and [milestone “Meeting notes settings overview”](https://github.com/dhruvsaxena1998/myna/milestone/24).
**Spec stories:** 62–64
**Depends on:** 05 (suggestion needs 10; per-folder template and cleanup prompt need 16)

Flat folders in the Meetings sidebar, an Inbox for unfiled meetings, an optional folder suggestion, and per-folder AI defaults.

**Code:** Rust `folders.rs`; UI the folder sidebar in `src/routes/main/+page.svelte`, `src/lib/FolderSuggest.svelte`; tests the folder tests in `tests/meetings.spec.ts`, Rust tests in `folders.rs`.

## How it works today

- The Meetings sidebar lists your folders and an Inbox for meetings in no folder, each with a count, and New folder adds one. ([commit](https://github.com/dhruvsaxena1998/myna/commit/9d4a879ae6304564a72f2957cde959f0c7b4c498))
- The folder's header has Rename and Delete. Delete asks first, sends the folder's meetings back to the Inbox and shows All meetings. ([commit](https://github.com/dhruvsaxena1998/myna/commit/9d4a879ae6304564a72f2957cde959f0c7b4c498), [commit](https://github.com/dhruvsaxena1998/myna/commit/64106b5fc2bf86b8283d8d86394167555b6bcc13))
- You move a meeting with Move to on its row or on its page, or you drag its row onto a folder in the sidebar. ([commit](https://github.com/dhruvsaxena1998/myna/commit/9d4a879ae6304564a72f2957cde959f0c7b4c498))
- After a meeting is written up, Myna can suggest one of your folders. The model reads the title and how the meeting starts, and the meeting page shows the suggestion with Move and Dismiss. ([commit](https://github.com/dhruvsaxena1998/myna/commit/9d4a879ae6304564a72f2957cde959f0c7b4c498))
- The suggestion goes to the [Decision provider](../../../../GLOSSARY.md#ai)'s model, else the [Fast model](../../../../GLOSSARY.md#ai). Myna asks once per meeting, and a failed ask shows Retry. ([commit](https://github.com/dhruvsaxena1998/myna/commit/9d4a879ae6304564a72f2957cde959f0c7b4c498))
- Settings › Meeting notes › Folders has the switch "Suggest a folder for new meetings", on by default, with a pill that says if the text leaves this Mac. ([commit](https://github.com/dhruvsaxena1998/myna/commit/9d4a879ae6304564a72f2957cde959f0c7b4c498))
- With Save as Markdown on, the file of a meeting in a folder is in a subfolder with the folder's name. The file follows the meeting when you move it, rename the folder or delete the folder, and Myna removes a subfolder that is empty. ([commit](https://github.com/dhruvsaxena1998/myna/commit/9d4a879ae6304564a72f2957cde959f0c7b4c498), [issue #321](https://github.com/dhruvsaxena1998/myna/issues/321))

### Requirements

- Myna never writes over a Markdown file that you edited. The file moves with its meeting to another folder, and its text stays as you left it. ([issue #321](https://github.com/dhruvsaxena1998/myna/issues/321), [commit](https://github.com/dhruvsaxena1998/myna/commit/9d4a879ae6304564a72f2957cde959f0c7b4c498))

### Decisions

- **The folders on disk copy the folders in Myna.** Why: a user who opens the Markdown folder then sees the same folders as in Myna. ([issue #321](https://github.com/dhruvsaxena1998/myna/issues/321), [commit](https://github.com/dhruvsaxena1998/myna/commit/9d4a879ae6304564a72f2957cde959f0c7b4c498))

## Plan (history)

### Stories
- As a user, I want to create, rename and delete folders and move meetings into them.
- As a user, I want unfiled meetings in an Inbox.
- As a user, I want a suggested folder for a new meeting, one click to accept.
- As a user, I want a folder to set its own Summary template and transcript cleanup prompt.

### Decisions (detail in the linked tickets)
- Folder suggestion is a Decision task: meeting title, opening transcript lines and folder names in, one folder or "none" out, shown as a chip until accepted or dismissed; routed to the Decision provider, else the Fast model; its own toggle; off-device pill when routed off this Mac: [Decision provider shape](../../local-ai/issues/08-decision-provider-shape.md).
- Per-folder Summary template and cleanup prompt fall back to the global ones; the folder at processing time decides; moving a meeting later never re-runs anything, a chip offers "Regenerate with <folder> template?": [Summary templates and chat persistence](../../local-ai/issues/33-summary-templates-chat-persistence.md).

### Done when
- [ ] Drag-and-drop and a Move to menu
- [ ] Deleting a folder returns its meetings to Inbox
- [ ] Suggestion only when a Decision provider or Fast model is set and the toggle is on; a failed call shows Retry
- [ ] A folder's template is used for a new meeting in it; moving a meeting shows the regenerate chip
- [ ] Checked on the real app from a fresh install

### Open questions for you
- none
