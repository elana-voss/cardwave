import type { Page } from "@playwright/test";
import { expect, test } from "../test";

// The title bar's back and forward arrows (milestone 246, fix 6b): they go through the tab's own pages, as do Alt+Left
// and Alt+Right; an arrow with nothing to go to is disabled; a new tab has its own pages. The history cap and the
// skipping of a page in the Trash are tabs.test.ts's.

const bar = (page: Page) => page.locator("#titlebar");
const railLink = (page: Page, name: string) => page.locator("#rail").getByRole("link", { name, exact: true });
const arrow = (page: Page, name: string) => bar(page).getByRole("button", { name: new RegExp(`^${name}`) });

test("the arrows and Alt+Left/Right go through the tab's pages; a new tab starts with nothing behind it", async ({ page }) => {
  await page.goto("/#/chats");
  await expect(arrow(page, "Back")).toBeDisabled();
  await expect(arrow(page, "Forward")).toBeDisabled();

  await railLink(page, "Personas").click();
  await expect(page).toHaveURL(/#\/library\/personas$/);
  await railLink(page, "Lorebooks").click();
  await expect(page).toHaveURL(/#\/library\/lorebooks$/);
  await expect(arrow(page, "Back")).toBeEnabled();
  await expect(arrow(page, "Forward")).toBeDisabled();

  await arrow(page, "Back").click();
  await expect(page).toHaveURL(/#\/library\/personas$/);
  await expect(arrow(page, "Forward")).toBeEnabled();
  await page.keyboard.press("Alt+ArrowLeft");
  await expect(page).toHaveURL(/#\/chats$/);
  await expect(arrow(page, "Back")).toBeDisabled();
  await page.keyboard.press("Alt+ArrowRight");
  await expect(page).toHaveURL(/#\/library\/personas$/);
  await arrow(page, "Forward").click();
  await expect(page).toHaveURL(/#\/library\/lorebooks$/);

  // Another tab has its own pages.
  await railLink(page, "Settings").click({ modifiers: ["Control"] });
  await expect(page).toHaveURL(/#\/settings$/);
  await expect(arrow(page, "Back")).toBeDisabled();
});
