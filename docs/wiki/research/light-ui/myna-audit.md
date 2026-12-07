# Why Myna feels heavy: an audit of three screens (2026-12-07)

Taken from screenshots of the installed app (the meeting list, one meeting and Settings › Meeting notes) and from the Svelte code. Compare with [research.md](research.md), which covers Granola and Wispr Flow.

## The meeting list: mostly fine

- Clean: date groups, two-line rows, one primary button. This screen is not the problem.
- **Clear all** sits in the toolbar next to **Start notes**. A rare, destructive action gets the same weight as the main action.
- The sidebar mixes two products: *All meetings* and folders (meetings) next to *Voice typing history*, *Your dictation* and *Stats for nerds* (dictation). Three of the four top items are about dictation, but the window opens on meetings.

## One meeting: the heaviest screen

- **Too many buttons at once.** The toolbar has a folder picker, Ask, Transcript and Delete. The notes have Copy, Edit and Regenerate. The transcript has Copy, Show original, Transcribe again and Include. That's 11 controls before you've read anything. Granola shows the note and puts actions in a menu or on hover.
- **The app explains itself on the page.** "Your speakers played the call into the mic: 65 lines that repeated it are left out" sits under the title, and again in the transcript as "65 lines heard from your speakers left out [Include]". "Cleaned up by sonnet · Cost unknown. Point at an underlined word to see what Myna heard." "Cost unknown · Recap · opus · Summarized in 2 parts" under the notes. These are diagnostics. They belong in an info popover or in Stats for nerds.
- **Timestamps everywhere, in blue.** Every bullet and table row ends in a blue `00:03:45` link, sometimes two or a range. For a 7-minute meeting, `HH:MM:SS` adds digits that carry nothing. The blue competes with the text. Show them on hover, or as a small grey marker.
- **Dotted underlines across the transcript.** Every word that cleanup changed is underlined, so most lines have 2 to 5 underlines. Show them only with *Show original* on.
- **Two reading panes at once.** The transcript opens beside the notes, each with its own heading, buttons and scroll. Granola keeps one pane and opens the transcript only on request.
- **"Not specified", repeated.** The action-item table fills empty Owner and Due cells with "Not specified" or "Not assigned". An empty cell reads lighter.
- **Weak heading scale.** "Meeting Recap", "Summary" and "Decisions" are small and bold, at nearly the size of the body text, so the page reads as one block.
- The audio player is always shown under the title, even though most people never replay a call.

## Settings: long pages, abstract names, a sentence on every row

- **Page names you have to learn.** Voice typing is split into *Listen*, *Understand* and *Write*. Someone looking for "the shortcut", "the model" or "my words" can't guess which one holds it. Wispr Flow and Granola name pages after the thing you change.
- **Meeting notes is one long page.** It stacks about 25 rows in 8 sections: notes, summary, transcript cleanup, speech-to-text models, names, chat, folders, browser add-on and the markdown folder. NN/g and Android's guidance point to subpages beyond about 15 settings ([meeting-settings-ux](../meeting-settings-ux/research.md)).
- **A sentence under every row, often cut off.** All 29 rows with a description show it all the time. The longest is 280 characters, and in the window they end in "…" ("Slack clips and Teams voice mess…", "10 minu…"). A label that needs two sentences is a sign that the option is too fiddly or the label is unclear. Keep one short line, or show the detail on hover or in an (i) popover.
- **Descriptions that describe the Off state.** "Show the recording pill: Off, nothing floats on screen while recording; the menu bar still shows…". The switch already says on or off.
- **Warning badges on normal choices.** The orange "Sends text off this Mac" badge sits on the default summary model. Saying it once, where the provider is chosen, is enough.
- Each row is a title plus a description inside a bordered group, so it's tall: about 5 rows fit in a window of normal height.

## In the code

- 73 of the 126 `font-size` rules use `--fs-footnote`, so most of the UI is small secondary text, and there's lots of it.
- Settings rows always render `.desc`. There's no short or long variant, and nothing that hides it.
