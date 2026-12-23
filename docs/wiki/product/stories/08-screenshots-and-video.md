# 08: Screenshots and window video

Tracked in GitHub: no milestone yet; see the [milestones](https://github.com/dhruvsaxena1998/myna/milestones).
**Spec stories:** 25–28, 37
**Depends on:** 05

Screenshots of the meeting window every 15 s with duplicates dropped, or window video, shown as a filmstrip.

> Amended by [Screenshots in AI](../../local-ai/issues/32-screenshots-in-ai.md): capture modes Off / When someone shares (default) / Every 15 s / Only when I capture; a Capture button on the recording pill; automatic capture pauses when the meeting tab isn't showing.

**Code:** Rust `window_video.rs`, the watcher and the `video_pick`, `video_change`, `video_later` commands in `lib.rs`, the picker window in `pill.rs`; Swift `swift/Sources/MynaSwift/WindowVideo.swift`; UI `src/routes/picker/`, the video player in `src/lib/Meeting.svelte`, the switch in `src/lib/MeetingNotes.svelte`; tests `tests/window-video.spec.ts`, Rust tests in `window_video.rs`.

## How it works today

- Settings › Meeting notes › Record the call’s window, off by default, records a video of the call app's window with each meeting: any app in the call list of `calls.rs`. Turning it on asks for Screen Recording, and Settings › Permissions shows it. ([PR #600](https://github.com/dhruvsaxena1998/myna/pull/600))
- The video is one window only, never the whole screen. Switching tabs in that window keeps recording, and the browser's own tabs and sidebar are in the picture. ([PR #600](https://github.com/dhruvsaxena1998/myna/pull/600))
- When the call app has more than one window on screen, a small card beside the pill shows a preview of each to pick from. It is hidden from screen shares, goes after 30 s with no pick, and the pill's window button brings it back. It steps aside while the pill asks about a call that ended, or while a dictation runs, and comes back after the dictation. ([PR #600](https://github.com/dhruvsaxena1998/myna/pull/600))
- The video is 1920×1080 at 30 frames a second, at most 1 Mbps (about 450 MB an hour or less), with the window scaled to fit and centred on black, never cropped. It is `window.mp4` in the meeting's folder. ([PR #600](https://github.com/dhruvsaxena1998/myna/pull/600))
- While the window is minimised, hidden or covered, the picture stops or goes black and the pill says "Video paused: window hidden". ([PR #600](https://github.com/dhruvsaxena1998/myna/pull/600))
- The video stops when the call ends, when the switch is turned off, when the disk has under 2 GB free, or when the window closes; the audio keeps recording in every case. ([PR #600](https://github.com/dhruvsaxena1998/myna/pull/600))
- The meeting page plays the video in place of the audio-only player, in step with the audio, with a full-screen button. Deleting the meeting deletes its video. ([PR #600](https://github.com/dhruvsaxena1998/myna/pull/600))

### Requirements

- The audio recording must never wait on or stop for the video. ([PR #600](https://github.com/dhruvsaxena1998/myna/pull/600))
- The video must never show anything but the picked window, and the picker must not show in a screen share. ([PR #600](https://github.com/dhruvsaxena1998/myna/pull/600))

### Decisions

- **Window video, not screenshots.** Why: the owner wants to watch the call back; screenshots alone add little. Why not a filmstrip of screenshots: turned down for this version. ([PR #600](https://github.com/dhruvsaxena1998/myna/pull/600))
- **Accept a paused or black picture when the window is covered or minimised.** Why: recording the whole screen to get around it was ruled out, and screen sharing apps behave the same. ([PR #600](https://github.com/dhruvsaxena1998/myna/pull/600))
- **Never guess the window from the call's mic button; ask when there are several.** Why: windows of the same browser look alike by name, so the user picks from previews. ([PR #600](https://github.com/dhruvsaxena1998/myna/pull/600))
- **No database change: the video is a file beside the recording.** Why: an older Myna then ignores it safely. ([PR #600](https://github.com/dhruvsaxena1998/myna/pull/600))

## Plan (history)

### Stories
- As a user, I want the meeting window auto-picked from the app holding the mic, with an override.
- As a user, I want screenshots every 15 s, near-duplicates dropped, shown as a filmstrip with click-to-seek.
- As a user, I want to choose off, screenshots or window video, with a size estimate for video.

### Done when
- [ ] Screen Recording permission flow handled
- [ ] Filmstrip with click-to-seek
- [ ] Video plays in sync with audio
- [ ] Checked on a real call

### Open questions for you
- Is window video needed in the first version?
