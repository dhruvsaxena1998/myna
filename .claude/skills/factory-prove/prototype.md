# A prototype

Read when the claim is about how something should look ("what should this screen be?") or behave ("does this state model hold?"). A prototype is throwaway code that answers one question. The question picks its shape:

- **Behaviour** (logic, state, the shape of data): *Logic* below.
- **Look** (layout, hierarchy, what the user sees): *UI* below.

The two give very different files. When the question allows both and the user is away, pick by the code it is for (a Rust module or store: logic; a page or component: UI), and state that choice at the top of the prototype.

## Rules for both

1. Write the question in one line at the top of the prototype, where the user sees it.
2. Mark it throwaway: put it next to the code it is for, with `prototype` in its name. A UI route follows SvelteKit's routes (`src/routes/prototype-<name>/`); invent no new top-level folder.
3. Start it with one command or one double-click.
4. Keep state in memory. When the question is about storage, use a scratch database or file named `PROTOTYPE-wipe-me`, never the user's data.
5. Write no tests, no abstractions, no error handling beyond what lets it run. Use no real writes: point a variant that must change data at a stub.
6. Show the whole relevant state after every action or variant switch.
7. Hand it over and wait. The useful answer is a surprise ("that shouldn't be possible", "the header from B with the list from C"). Add the actions or variants the user asks for.
8. When it has answered: record the question and the verdict on the issue or in a commit. Fold the decision into the real code, rewritten to the code standards. Commit the prototype to a throwaway branch kept off `main`, link that branch from the issue, then delete the prototype files from the working tree: an untracked copy looks like live code. The factory instead keeps only the screenshots (`exhibits/`) and `prototype.md` in the pack, and deletes the code before the build.

## Logic

One self-contained HTML file, plain HTML, CSS and JavaScript inline: no framework, bundler or server. A person who isn't a developer opens it by double-click.

- Put the logic in one pure module in its own `<script>`: a reducer `(state, action) => state`, a state machine when which actions are legal is part of the question, pure functions over plain data, or a class when the logic owns its state. The page calls the module; the module never touches the DOM. That module is the part that moves into the real code.
- Label everything in the domain's words (`GLOSSARY.md`), not the code's.
- From top to bottom: the title and the question; the current state as a panel of labelled fields, redrawn after each click, with what just changed marked; one free-play button per action; then one tab per scenario. A scenario resets to a known start, says what to watch for, and gives its steps as buttons in order. Cover the happy path, a hard edge case, and an attempt at something that must be refused.
- Clean type, space, one accent colour, no animation.

## UI

Three variants by default, five at most, switched on one route by a `?variant=` URL parameter.

- Put the variants on the existing page they belong to, with its real data and layout; a new section of a page still goes inside that page. Make a throwaway route only when no page could host it: an empty page hides the problems a full one shows.
- Make the variants differ in structure: layout, information order, the main control. Colour or copy alone is not a variant. Share small parts (a header), not the layout. Use the project's components and styles, and name each one (`VariantA`, …).
- A switcher picks the variant from the parameter, below the page's own data loading.
- A floating bar at the bottom centre, styled apart from the design: a left arrow, the variant key and its name (`B (Sidebar)`), a right arrow. The arrows wrap and update the URL through the router, so a reload keeps the variant. The `←` and `→` keys do the same, except while an input, a text area or an editable element has focus. The bar renders only in dev builds (`dev` from `$app/environment`).
- Hand over the URL and the variant keys. Fold the winner into the page and drop the rest and the bar from `main`.
