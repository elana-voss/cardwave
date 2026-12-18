import { join } from "node:path";
import { fileURLToPath } from "node:url";
import type { Locator, Page } from "@playwright/test";
import { expect, test } from "../test";
import { still } from "../pictures";
import { CARDS } from "../screenshot-cards";
import { chatBehind, makeLibrary, openChat, openCompanion, shotPage, type Library } from "../screenshot-library";

// The readme's and the landing site's screenshots, written to docs/screenshots/ (chat, library, card, lorebook,
// companion, and chat-dark and chat-<look> for three looks for the landing alone), not compared: run only when asked, `SCREENSHOTS=1 npx playwright
// test screenshots` in e2e (playwright.config.ts leaves it out otherwise). The database is this spec's own, made
// by ../screenshot-library.ts: the twelve cards of ../screenshot-cards.ts, each given its portrait from
// e2e/portraits/ and described by the fake provider's answers so the library shows their pitches and tags, a persona with her picture, a lorebook, and a chat
// whose replies the fake provider writes. The chat shows the character's picture beside it (`chat-portrait`), the
// library is Gallery with the pointer on one tile. The companion's figure (WebGL) stands on the chat's picture, as
// it stands over the app on a desktop. 1440 by 900 px. After a run each picture is looked at, scaled to 720 px,
// before it is committed.

const OUT = fileURLToPath(new URL("../../docs/screenshots/", import.meta.url));

test.describe.configure({ mode: "serial" });

let made: Library;

test.beforeAll(async ({ request }) => {
  made = await makeLibrary(request);
});
test.afterAll(() => made.provider.close());
test.use({ viewport: { width: 1440, height: 900 }, colorScheme: "light" });
test.beforeEach(({ page }) => shotPage(page));

/** Writes the window, once it lies still, to docs/screenshots/<name>.png, the pointer in the window's corner or on `on`. */
async function shoot(page: Page, name: string, on?: Locator): Promise<void> {
  await page.mouse.move(1438, 898);
  await still(page);
  if (on) {
    await on.hover();
    await page.waitForTimeout(400);
  }
  await page.screenshot({ path: join(OUT, `${name}.png`) });
}

test("chat", async ({ page }) => {
  await openChat(page, made.chat);
  await shoot(page, "chat");
});

test("chat-dark", async ({ page }) => {
  await page.emulateMedia({ colorScheme: "dark" });
  await openChat(page, made.chat);
  await shoot(page, "chat-dark");
});

// The chat in the three looks the owner picked for the landing site's slides (chat-<look>).
for (const look of ["outrun", "retrowave", "neonwave-light"]) {
  test(`chat-${look}`, async ({ page }) => {
    await page.addInitScript((theme) => localStorage.setItem("theme", theme), look);
    await openChat(page, made.chat);
    await shoot(page, `chat-${look}`);
  });
}

test("library", async ({ page }) => {
  await page.goto("/#/library");
  await expect(page.locator(".tile")).toHaveCount(CARDS.length);
  await expect.poll(() => page.locator(".tile img").evaluateAll((all: HTMLImageElement[]) => all.every((one) => one.complete && one.naturalWidth > 0))).toBe(true);
  await shoot(page, "library", page.locator(".tile").nth(1));
});

test("card", async ({ page }) => {
  await page.goto(`/#/library/${made.nyra}`);
  await expect(page.locator(".part").last()).toBeVisible();
  await expect.poll(() => page.locator(".hero-picture img").evaluate((image: HTMLImageElement) => image.complete && image.naturalWidth > 0)).toBe(true);
  await shoot(page, "card");
});

test("lorebook", async ({ page }) => {
  await page.goto(`/#/library/lorebooks/${made.lorebook}`);
  await expect(page.locator(".entry-form .edit-head h2 textarea")).toHaveValue("The Frost Court");
  await shoot(page, "lorebook");
});

test("companion", async ({ page, request }) => {
  // The window is see-through on a desktop: here the chat, its side panel closed, stands behind it.
  await openCompanion(page, request, made.nyra, await chatBehind(page, made.chat));
  await page.locator("canvas.companion-figure").dblclick();
  await expect(page.getByRole("dialog", { name: "Chat with your companion" }).locator(".bubble").first()).toBeVisible();
  await page.mouse.move(1438, 898);
  // The figure moves by itself (WebGL), so the window is taken once its chat has settled, not once it lies still.
  await page.waitForTimeout(1500);
  await page.screenshot({ path: join(OUT, "companion.png") });
});
