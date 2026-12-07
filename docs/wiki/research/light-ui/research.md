# Why Granola and Wispr Flow feel light

Date: 2026-12-07. Sources are the apps' own help centers, changelogs, design posts and founder interviews, plus Apple's HIG. Help-center pages change often (several said "Last updated 11 hours ago"), so counts are as of this date. "Unverified" means I could not confirm the claim from a page I fetched.

Note: both apps now do both jobs. Granola has Voice Typing (beta, free) and Wispr Flow has Notetaker (beta). So each one is a direct reference for Myna's two features.

## Granola

### Main window
- Sidebar, top to bottom (from the help-center screenshot): **Search** (with `⌘K`), **Home**, **Shared with me**, **Chat**; then a **Spaces** group with **My notes** and the team space, each holding folders; then a row of four small icons; the workspace switcher at the bottom. That is 4 fixed items plus the user's own folders. https://docs.granola.ai/help-center/getting-started/granola-101.md (screenshot "Overview of the Granola home screen")
- Home shows two things only: **Coming up** (calendar meetings for the next days; the current one has a single black **Start now** button) and the past notes list grouped by **Today** / **Yesterday**. A **Continue chat** bar sits at the bottom with one suggested recipe chip ("List recent todos"). Top right: **Invite** and **+ Quick note**. Same source.
- "By default, the sidebar has two spaces": My notes and the team space. Same source.
- First run ends on a 2-minute demo meeting by a co-founder, "ready in the app", then the home screen with upcoming meetings and the demo note. https://docs.granola.ai/help-center/getting-started/setting-up-granola-for-the-first-time.md
- The note itself: "It's a blank canvas." Markdown shortcuts, no toolbar is described. https://docs.granola.ai/help-center/taking-notes/taking-notes-in-granola.md
- Empty states: not documented. Unverified.

### Settings
- Opened from the workspace name, bottom left, then **Settings**. It is not a separate window: the sidebar is replaced by the settings list, with a back-to-home button. https://docs.granola.ai/help-center/customising-granola/profile-and-preferences.md (screenshot)
- Panes in that screenshot (11): **Preferences, Profile, Calendar, Notifications, Connectors, Get help**; group **Workspace**: **General, Team, Spaces, Billing, Referrals**. Same source.
- Panes the help text names today and the screenshot does not show: **Voice typing** (with sub-pages **Personalization > Styles**, **Replacements**, **History**), **Privacy**, **Troubleshooting**. Counted by grepping every help page listed in https://docs.granola.ai/llms.txt. The exact current list and order are unverified.
- Pane layout (Profile screenshot): a serif page title, one line of help under it, then white rounded cards under small grey group labels (Account, Your company, Account management). Each row: label left, control right, dashed divider. A row gets one line of grey help only when it needs it. Same source.
- Advanced options go into **Preferences > Labs** ("Join our beta"). https://docs.granola.ai/help-center/customising-granola/profile-and-preferences.md
- Voice typing settings: one toggle turns it on, then a short setup asks for Accessibility, the mic and a test. The shortcut defaults to **fn**; **Reset** on the row goes back to the default. Languages: "Until you choose, Granola uses up to three of your computer's languages." **Mute other audio** is on by default. https://docs.granola.ai/help-center/voice-typing/intro.md
- Dictation styles: "Each row starts with no style selected. Until you pick one, Granola chooses punctuation to suit what you said." A preview "updates when you hover over or select a style". When smart context is off, rows are greyed out with a message and a toggle to turn it on, in place. https://docs.granola.ai/help-center/voice-typing/dictation-styles.md
- Settings in context: you pick a template in the note ("Type `/` in your notes to open the command menu and pick a template"), or change it after the meeting from the **Enhanced** dropdown. "Granola's default summarization adapts to most meetings." https://docs.granola.ai/help-center/taking-notes/customise-notes-with-templates.md

### Visual language (from the two help-center screenshots, not a design spec)
- Warm off-white canvas, white cards with large radius, almost no hard borders (dashed dividers inside cards). Monochrome line icons in the sidebar; colour only on folder icons, avatars and one black primary button. Serif for page titles (Quadrant), a quiet sans for UI (Melange): "Quadrant, a slightly mechanical slab serif for display ... Melange, a neutral but subtly characterful UI font." https://www.granola.ai/blog/a-new-look-for-granola
- Note rows are two lines (title, attendees) with the time and a lock icon at the right. No badges or counts in the sidebar. Screenshot above.
- Exact type sizes and spacing: unverified (third-party token sites exist but describe the website, not the app).

### How features stay out of the way
- Keyboard: `⌘K` search (screenshot), `⌘J` chat, `/` command menu in the note. https://docs.granola.ai/help-center/taking-notes/ai-enhanced-notes.md
- Hover: "Hover over a line and click the magnifying glass to see its source." Same source.
- Automatic: notes are written "once Granola detects that your call has ended". Same source.
- Chat lives "at the bottom of your screen"; on Android "the Ask anything bar appears on the home screen once you have at least three notes." https://docs.granola.ai/help-center/getting-more-from-your-notes/chatting-with-your-meetings.md

### Stated principles
- "We had to build many features and cut them out to determine what was truly core to the product." / "just an app on your computer that looks like a notepad, like Apple Notes." / "we're a text editor first" / "To have a soul, products need cohesion and a consistent worldview." (Chris Pedregal) https://creatoreconomy.so/p/the-hidden-rules-behind-successful-ai-products-chris-pedregal
- The same interview admits a cost: templates are hard to find, "We're working on making this more discoverable." Same source.
- "I think it's worth it in the bigger picture to have a very calm, nice-feeling app." / "it's way too hidden, but it's hidden because Most users shouldn't have to think about it" / "we're paying a price in making them small and tucked away, but I think it's worth it in the bigger picture" / "Granola defaults to private for everything." (Sam Stephenson, design co-founder) https://www.cognitiverevolution.ai/calm-ai-for-crazy-days-inside-granola-s-design-philosophy-with-co-founder-sam-stephenson/
- "Calm, but with energy underneath." https://www.granola.ai/blog/a-new-look-for-granola
- The "If you add 50 buttons ... you kind of kill the golden goose" quote is attributed to Pedregal in search results (Fast Company). The page returned 403. Unverified.

## Wispr Flow

### Main window (the Hub)
- "The main desktop window is the Hub, with Settings and Help at the bottom of the sidebar." https://docs.wisprflow.ai/articles/5096240724-navigating-the-wispr-flow-app-desktop-ios-and-android
- Sidebar items named across the docs: **Home**, **Notetaker**, **Dictionary**, **Snippets**, **Style**, **Scratchpad**, **Insights**, **Transforms**; then **Settings** and **Help** at the bottom. Sources: the page above, https://docs.wisprflow.ai/articles/9247277218-the-notetaker-hub-your-meetings-in-one-place-beta, https://wisprflow.ai/whats-new (Apr 24 and May 1, 2026 entries). The full current list, order and count are unverified (no screenshot found).
- Items you can't use are removed, not shown disabled: when an admin turns Snippets off, "Snippets disappears from the desktop app — sidebar and menu bar". https://docs.wisprflow.ai/articles/5784437944-create-and-use-snippets (search-result snippet)
- Home: "search transcript history grouped by date, hover an entry to copy or flag it, and view your word count, shortcut and statistics." Navigating page above.
- Notetaker's **Upcoming** shows "Three meetings ... at first, and Show more opens the rest". Join and record buttons "appear on the row when the meeting starts within 10 minutes or is already in progress." Notetaker hub page above.
- Onboarding asks first: "How can Flow help you?" Dictation, Notetaker or both. "Your selection tailors the questions and setup steps; connecting a calendar is optional." It ends with a practice dictation, then the Hub opens. https://docs.wisprflow.ai/articles/5926242953-product-aware-onboarding-choosing-dictation-notetaker-or-both-macos, https://docs.wisprflow.ai/articles/3152211871-setup-guide

### Settings
- Panes on desktop (5 in the overview): **General** (Shortcuts, Microphone, My languages), **System** (launch at login, Flow Bar visibility, notifications, Show app in dock), **Account**, **Plans and Billing**, **Data & Privacy**. So 2 to 4 controls per pane. Navigating page above.
- Other panes the docs name: **Notetaker**, **Connectors**, **Experimental**. Settings has "Settings and Account groups". https://docs.wisprflow.ai/articles/9319084321-notetaker-settings-explained-beta, https://docs.wisprflow.ai/articles/4816967992-how-to-use-command-mode, https://docs.wisprflow.ai/articles/3941699399-keyboard-and-screen-reader-accessibility-in-wispr-flow
- Personalization is not in Settings. Dictionary, Snippets and Style are sidebar pages. "Auto Cleanup now lives under the Style tab (not Settings)." https://wisprflow.ai/whats-new
- Style is a guided setup, then cards: "Card selections save immediately ... with no Save step." Defaults: every category is **Formal** on Mac. https://docs.wisprflow.ai/articles/2368263928-how-to-setup-flow-styles
- Advanced features are off and in one place: "Command Mode is off by default." Turn it on in **Settings → Experimental**. Command Mode page above.
- Notetaker settings: 6 detection rows, each with a stated default (for example **Automatically detect any call** On, **Start Notetaker automatically** Off, **Maximum recording length** 2 hours). A dependent row stays visible but disabled with its reason: "Turn on “Automatically detect any call” to use this". Notetaker settings page above.
- Settings in context: the same auto-start switch is "in the meeting notification's caret menu", and **Notification settings** opens from a reminder's caret. Same page.
- Defaults that make setup unneeded: shortcut is **Fn** on Mac. https://docs.wisprflow.ai/articles/2772472373-what-is-flow

### Visual language
- Not verified. The help center has no app screenshots, and I found none from a high-trust source. Known facts only: three themes, "Light mode (the current default)" (https://wisprflow.ai/whats-new), and row controls that show on hover: "Hidden controls are neither announced nor Tab-reachable", plus a search that stays collapsed until toggled (accessibility page above).

### How features stay out of the way
- The product is mostly outside the window: a "small, persistent bar on the dock that signals availability without noise." https://wisprflow.ai/research/designing-a-natural-and-useful-voice-interface
- Offers come after use, not before: "After you've kept 3 meetings, Flow offers to turn auto-start on for you." Notetaker settings page above.
- Keyboard: `Option+↑/↓` moves through sidebar and Settings pages; `/` focuses search; `⌘N` adds a word or snippet, or starts a recording. Accessibility page above.

### Stated principles (Aditya Mankare, product designer, 2025-07-18)
- "Voice is invisible, and that's its superpower." / "We also didn't want to constantly flash an obstructive UI just to remind you it exists." / "Designing invisible interfaces is not about being minimal." / "Flow should disappear into your muscle memory." / "Flow doesn't fight the platform. It flows with it." It criticises AI products with "Sidebars full of toggles." https://wisprflow.ai/research/designing-a-natural-and-useful-voice-interface

## Apple HIG
- "Minimize the number of settings you offer. Although people appreciate having control over an app or game, too many settings can make the experience feel less approachable, while also making it hard to find a particular setting." https://developer.apple.com/design/human-interface-guidelines/settings
- "If you need to offer settings that affect only a specific task, you can provide these options within the task itself, so people don't have to leave the experience to customize it." / "Avoid using settings to ask for setup information you can get in other ways." Same page.
- "In general, show no more than two levels of hierarchy in a sidebar." / "Group hierarchy with disclosure controls if your app has a lot of content." https://developer.apple.com/design/human-interface-guidelines/sidebars

## Patterns that make them feel light (strongest evidence first)
1. **Defaults so most people never open Settings.** Shortcut `fn`, languages taken from the OS, mute-while-dictating on, style "none selected" means the app decides, default summary "adapts to most meetings". Both apps' docs, plus HIG. Strong.
2. **Settings for a task live on the task.** Template from `/` in the note or the Enhanced dropdown; auto-start from the meeting card's caret; notification settings from the reminder. HIG says the same. Strong.
3. **Personalization is a page, not a setting.** Wispr moved Dictionary, Snippets and Style (and Auto Cleanup) to the sidebar; Settings keeps only rare things (account, billing, system, privacy), 2 to 4 controls a pane. Strong for Wispr; Granola keeps Voice typing in Settings.
4. **Small sidebar of nouns, Settings and Help pushed down.** Granola: 4 items plus the user's folders, Settings behind the workspace menu. Wispr: Settings and Help at the bottom. HIG: two levels at most. Strong.
5. **Controls show only when they are useful.** Join/record buttons within 10 minutes of a meeting; three meetings then Show more; row actions on hover; collapsed search; features the user can't use are removed, not disabled. Strong (Wispr docs), medium (Granola: hover source check).
6. **Offer a feature after use, not up front.** Auto-start offered after 3 kept meetings; Android chat bar after 3 notes; onboarding asks "Dictation, Notetaker, or both" and skips the rest. Medium.
7. **Advanced and beta in one fenced place, off by default.** Granola Preferences > Labs; Wispr Settings → Experimental. Medium.
8. **Explain a blocked control in place.** Greyed row plus one line saying why plus the toggle to fix it (Granola styles, Wispr auto-start). Medium.
9. **Calm visual system.** Off-white canvas, white rounded cards, dashed dividers instead of borders, monochrome icons, one dark primary button, serif page titles, one line of help per page. Granola only, from two screenshots. Medium; Wispr unverified.
10. **Keyboard instead of buttons.** `⌘K` search, `⌘J` chat, `/` command menu, `Option+↑/↓` page stepping. Medium.
11. **A stated rule against adding.** "build many features and cut them out", "Sidebars full of toggles" as the thing to avoid. Granola also says the cost out loud: templates need to be "more discoverable", and a feature is "way too hidden". Strong as intent; it shows that light costs some discoverability.
