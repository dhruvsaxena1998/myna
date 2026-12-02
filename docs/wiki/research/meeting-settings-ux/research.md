# Research: how comparable apps organize meeting settings (web, 2026-12-02)

## Products

Bot-free desktop recorders (Superwhisper, MacWhisper, Jamie, Granola, Notion) are the closest match to Myna.

- **Superwhisper.** A gear on the Meetings tab opens settings that apply only to meetings: language, voice model, LLM, and one **Recording suggestion: Off / Notify / Auto** control. There's no speaker-separation setting; its model downloads before the first meeting. https://superwhisper.com/docs/modes/meeting
- **MacWhisper.** A Settings › Record Meetings pane with one toggle ("Automatic Meeting Notifications") and the apps to watch. Needs Screen Recording and Microphone permission. https://docs.macwhisper.com/article/30-record-meetings
- **Jamie.** Settings › Recording › Meeting start puts the related controls in one group:
  - the detect toggle
  - a countdown
  - "Needs a calendar meeting"
  - "Needs a meeting app on your mic"
  - excluded apps

  Templates can apply automatically, matched after the meeting. https://docs.meetjamie.ai/getting-started/auto-start-recording · https://docs.meetjamie.ai/getting-started/templates
- **Granola.** You pick the template in the note, during or after the call, and manage templates from the note's menu. Detection prompts are set under Settings › Notifications. https://docs.granola.ai/help-center/taking-notes/customise-notes-with-templates
- **Notion AI Meeting Notes.** Settings › Meeting notes, plus a sliders icon on each meeting block. The summary format comes from an Instructions dropdown on the block, and you make one the default in place ("Set as default"). https://www.notion.com/help/ai-meeting-notes
- **Krisp.** "Settings 2.0" merged settings that had been split across views into one place. https://krisp.launchnotes.io/announcements/ann_OuDHrBhrAXTsg
- **Fathom** (records with a bot). A single page with sections, including "Fathom Apps", which shows the install status of the desktop app, Zoom app and Chrome extension. https://help.fathom.video/en/articles/3239617
- **tl;dv** (bot). Three groups: Automations, Recording & Transcript, Language. The template can be switched on the meeting page.
- **Fireflies** (bot). Personal and Team tabs with about 10 sections each.

## Platform guidance

- **Apple HIG, Settings:**
  - "Minimize the number of settings."
  - Settings are for "general, infrequently changed" options.
  - "Prefer letting people modify task-specific options without going to your settings area."
  - "Avoid using settings to ask for setup information you can get in other ways."

  https://developer.apple.com/design/human-interface-guidelines/settings
- **Apple HIG, Onboarding:**
  - Ask for permissions at first use unless the app can't work without them.
  - Don't let large downloads hold up onboarding.

  https://developer.apple.com/design/human-interface-guidelines/onboarding
- **NN/g, progressive disclosure:**
  - At most two levels; more "typically have low usability".
  - Give "Advanced" a descriptive label, not a vague one.
  - Split settings by how often they're used.

  https://www.nngroup.com/articles/progressive-disclosure/
- **Android settings guide:**
  - With 15 or more settings, group them under subscreens.
  - Use the secondary text to show the setting's status.
  - Show a dependent setting under its parent, with the reason it's unavailable.
  - Add search only for complex, deep settings.

  https://developer.android.com/design/ui/mobile/guides/patterns/settings
- **Six Colors on macOS System Settings:** it is "very hierarchical", and its vague "Advanced" buttons are a known pain. https://sixcolors.com/post/2022/08/ways-to-make-macos-ventura-system-settings-better/

## Patterns, best fit for Myna first

1. **Pick the template on the meeting**, with "Set as default" in place; Settings keeps only template management. Granola, Notion and tl;dv do this, and the HIG supports it.
2. **One control for auto-record** (Off / Ask / Auto), with auto-stop and conditions under it. Superwhisper and Jamie do this.
3. **A "Ready to record" status block** with a fix-it button per missing item, which shrinks once everything is ready. Fathom Apps works like this; Android's status-text guidance supports it.
4. **3–4 subpages, one level deep.** Android's 15+ rule and NN/g's two-level limit support this.
5. **Open meeting settings from the meeting UI** (a gear that opens the right subpage). Superwhisper and Notion do this.
6. **Ask for permissions and download models at first use**, in the background (HIG Onboarding).
7. **Dependent settings inline**, with the reason and a fix link (Android).
8. **At most one "advanced" area, with a descriptive label** (NN/g, Six Colors).
9. **Search only well past 20 settings** (Android).

Couldn't verify: Otter, Zoom and Read.ai (only third-party pages or search snippets), and Apple's sidebar style for third-party apps. No user research specific to meeting-app settings turned up; the ranking above is judgment.
