import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join } from "node:path";
import type { Locator, Page } from "@playwright/test";
import { cardFile } from "../card";
import { expect, test } from "../test";

// Settings › Data's folder of cards (milestone 90c): "Cards folder" picked in a browser through the dialog
// "Cards folder" ("Use this folder"), shown whole or, in a window too narrow for it, cut in the middle with the whole path as its tooltip (text-fit.ts `middle`), stored and its cards imported with the import panel; then its switches. The folder is the spec's own
// in the system's temporary folder (`cards`, two cards the spec writes), never another (the owner: his own cards
// could be deleted). The Recycle Bin switch is only looked at, never switched on, so no file is ever moved.

let cards: string;

test.beforeAll(() => {
  // A folder within the spec's own, so its path is long enough to be cut at 320 px wherever the system's folder is.
  cards = join(mkdtempSync(join(tmpdir(), "cardwave-card-folder-")), "cards-of-the-folder-spec");
  mkdirSync(cards);
  writeFileSync(join(cards, "wren.png"), cardFile({ name: "Wren Hollow", first_mes: "The kettle sings." }));
  writeFileSync(join(cards, "moss.png"), cardFile({ name: "Moss Ferrow", first_mes: "Mind the step." }));
});
test.afterAll(() => rmSync(dirname(cards), { recursive: true, force: true }));

/** A line of the group Data, by its name. */
const line = (page: Page, name: string) => page.locator(".item:visible", { has: page.locator(".item-label", { hasText: new RegExp(`^${name}$`) }) });
const says = (page: Page, name: string) => line(page, name).locator(".item-text > .meta");
/** Whether `node` is cut at its end ("…" of text-fit.css), which a path cut in its middle never is. */
const endCut = (node: Locator) => node.evaluate((n) => n.scrollWidth > n.clientWidth + 1);
/** The folder as a path whole or cut in its middle, its own name kept. */
const pathShown = () => new RegExp(`^${cards.slice(0, 2).replace(/\\/g, "\\\\")}[^…]*([\\\\/]…[\\\\/])?${basename(cards)}$`);
const settings = async (page: Page) => (await (await page.request.get("/api/settings")).json()).card_folder;

test("Settings › Data's cards folder is picked, stored and imported; its switches show once it is set", async ({ page }) => {
  await page.goto("/#/settings");
  // Without a folder: what it is for, and no switches.
  await expect(says(page, "Cards folder")).toHaveText("Card files in a folder and its subfolders, imported into your library");
  await expect(page.getByRole("switch", { name: "Import new cards automatically" })).toBeHidden();
  await expect(page.getByRole("switch", { name: "Move imported files to the Recycle Bin" })).toBeHidden();

  await line(page, "Cards folder").getByRole("button", { name: "Choose folder" }).click();
  const dialog = page.getByRole("dialog", { name: "Folder" });
  await dialog.getByLabel("Folder on this computer").fill(cards);
  await dialog.getByRole("button", { name: "Use this folder" }).click();
  // Stored at once, its cards imported with the panel; shown whole or, where its line cannot hold it, cut in its middle.
  const shown = says(page, "Cards folder");
  await expect(shown).toHaveText(pathShown());
  expect(await endCut(shown)).toBe(false);
  const wide = await shown.textContent();
  await expect(page.getByRole("status", { name: "Import" }).getByRole("heading")).toHaveText("2 cards imported");
  expect((await settings(page)).folder).toBe(cards);
  expect((await (await page.request.get("/api/cards")).json()).length).toBe(2);

  // The watch, on at first, is switched off and on; the Recycle Bin's switch is off.
  const watch = page.getByRole("switch", { name: "Import new cards automatically" });
  await expect(watch).toBeChecked();
  await watch.click();
  await expect(watch).not.toBeChecked();
  await expect(watch).toBeEnabled();
  expect((await settings(page)).watch).toBe(false);
  await watch.click();
  await expect(watch).toBeChecked();
  await expect(watch).toBeEnabled();
  expect((await settings(page)).watch).toBe(true);
  const recycle = page.getByRole("switch", { name: "Move imported files to the Recycle Bin" });
  await expect(recycle).not.toBeChecked();
  expect((await settings(page)).recycle).toBe(false);

  // Changed: "Change" opens the dialog with the folder in it.
  await line(page, "Cards folder").getByRole("button", { name: "Change the cards folder" }).click();
  await expect(dialog.getByLabel("Folder on this computer")).toHaveValue(cards);
  await page.keyboard.press("Escape");

  // A window too narrow for the folder: cut in its middle to its line, its own name kept, whole as its tooltip.
  await page.setViewportSize({ width: 320, height: 720 });
  await expect(shown).toHaveText(new RegExp(`^[^…]+[\\\\/]…[\\\\/]${basename(cards)}$`));
  await expect(shown).not.toHaveText(wide!);
  expect(await endCut(shown)).toBe(false);
  const box = (await shown.boundingBox())!;
  await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2, { steps: 2 });
  await expect(page.locator("#off-tip")).toHaveText(cards);
  // Wide again: cut anew, as wide as before.
  await page.setViewportSize({ width: 1280, height: 720 });
  await expect(shown).toHaveText(wide!);
  expect(await endCut(shown)).toBe(false);
});
