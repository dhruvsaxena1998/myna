import { expect, test } from "./coverage";
import { eachRow, fresh, openPill, rows, settle, STYLES } from "./pill-fixture";

// #581 round 3: F6 of review-2, a new test of the pill's buttons (F7 moves to the icon change, Q29).
test.setTimeout(120_000);

// F6: Stop?, the second press that stops the recording, keeps its red while the pointer is over it.
for (const style of STYLES) {
  test(`${style}: Stop? keeps a red background while hovered`, async ({ page }) => {
    await openPill(page, { style });
    await fresh(page, style);
    await rows().find((r) => r.name === "Stop?")!.play(page);
    await settle(page);
    const stop = page.getByRole("button", { name: "Stop recording now", exact: true });
    await page.mouse.move(0, 0); // the row's last click left the pointer on the button
    await page.waitForTimeout(300);
    const bg = () => stop.evaluate((b) => getComputedStyle(b).backgroundColor);
    const [r0, g0, b0] = (await bg()).match(/\d+/g)!.map(Number);
    expect(r0 > g0 + 100 && r0 > b0 + 100, `red at rest, got ${await bg()}`).toBe(true);
    await stop.hover();
    await page.waitForTimeout(300); // the 0.12 s background transition
    const [r, g, b] = (await bg()).match(/\d+/g)!.map(Number);
    expect(r > g + 100 && r > b + 100, `red while hovered, got rgb(${r}, ${g}, ${b})`).toBe(true);
  });
}

// F7 and Q29 (AC19): in both Transcribe rows the words of every button sit on one baseline, within 1 point, and the
// off-device icon is centred in its button, both ways.
for (const style of STYLES) {
  test(`${style}: the Transcribe question's buttons share one text baseline and the icon is centred`, async ({ page }) => {
    await openPill(page, { style });
    await eachRow(page, style, {}, async (r) => {
      if (!r.name.startsWith("Transcribe, ")) return;
      const read = await page.locator('.spot.on .hud [data-slot="buttons"] button').evaluateAll((bs) =>
        bs.map((b) => {
          // The first text node with the button's own words.
          const w = document.createTreeWalker(b, NodeFilter.SHOW_TEXT);
          let n: Node | null;
          while ((n = w.nextNode())) if (n.textContent?.trim()) break;
          const range = document.createRange();
          range.selectNodeContents(n!);
          const text = range.getBoundingClientRect();
          const box = b.getBoundingClientRect();
          const icon = b.querySelector('[role="img"]')?.getBoundingClientRect();
          return {
            text: n!.textContent!.trim(),
            top: text.top,
            mid: text.top + text.height / 2 - (box.top + box.height / 2),
            icon: icon ? { x: icon.left + icon.width / 2 - (box.left + box.width / 2), y: icon.top + icon.height / 2 - (box.top + box.height / 2), w: icon.width, h: icon.height } : null,
          };
        }),
      );
      expect(read.length).toBe(3);
      const spread = Math.max(...read.map((t) => t.top)) - Math.min(...read.map((t) => t.top));
      expect(spread, `text tops ${JSON.stringify(read)}`).toBeLessThanOrEqual(1);
      for (const t of read) expect(Math.abs(t.mid), `${t.text} centred in its button`).toBeLessThanOrEqual(1);
      const icons = read.filter((t) => t.icon);
      expect(icons.length, "one icon, on the provider's button").toBe(1);
      expect(Math.abs(icons[0].icon!.y), `the icon is centred vertically ${JSON.stringify(icons[0])}`).toBeLessThanOrEqual(1);
      expect(icons[0].icon!.w, "the icon has a size").toBeGreaterThan(8);
    });
  });
}
