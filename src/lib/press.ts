/** A dropdown's button opens on press, like a macOS menu, not on release; a "click" from the keyboard still runs it.
 *  Spread onto the button: `<button {...press(open)}>`. The press doesn't take focus, so the menu can. */
export const press = (run: () => void) => ({
  onmousedown: (e: MouseEvent) => {
    if (e.button !== 0) return;
    e.preventDefault();
    run();
  },
  onclick: (e: MouseEvent) => {
    if (e.detail === 0) run(); // Enter or Space: a real click was already handled on its press
  },
});
