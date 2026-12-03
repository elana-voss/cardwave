import type { APIRequestContext, Page } from "@playwright/test";
import { expect, test } from "../test";
import { pictureFile } from "../card";
import { startFakeProvider, type FakeProvider } from "../fake-provider";
import { picture, railChats, SIZES, stopClock, THEMES } from "../pictures";
import { chatWith, setImages, setProvider } from "../stored";

// The pictures of a character's chats on its page: the part "Pictures from chats", the dialog of all with its filter,
// a picture with its arrows, its chat opened at it; and the two stored pictures (boards "Card page · pictures of its
// chats", "Card page · a picture full screen"). The pictures are made through the stand-in `api`.

let api: FakeProvider;
let card = 0;
/** The chats: "Storm night" has eight pictures of two shapes, "The harbour", made after it, two. */
let storm = 0;
let harbour = 0;

test.beforeAll(async ({ request }) => {
  api = await startFakeProvider();
  expect((await setProvider(request, { base_url: api.url, model: "tide-1" })).status()).toBe(200);
  expect((await setImages(request, { model: "gpt-image-1" })).status()).toBe(200);
  const data = { title: "North Light", tags: [], creator: "", name: "Mira", greetings: ["You came in the storm."], description: "A lighthouse keeper.", personality: "", scenario: "", example_dialogue: "", creator_notes: "" };
  const made = await request.post("/api/cards/new", { data });
  expect(made.status(), await made.text()).toBe(201);
  card = (await made.json()).card_id;
  storm = await drawn(request, "Storm night", 8);
  harbour = await drawn(request, "The harbour", 2);
});
test.afterAll(() => api.close());

/** A chat called `title`, with `count` pictures. */
async function drawn(request: APIRequestContext, title: string, count: number): Promise<number> {
  const chat = await chatWith(request, card);
  expect((await request.put(`/api/chats/${chat}/title`, { data: { title } })).status()).toBe(200);
  for (let at = 0; at < count; at++) {
    api.paints(pictureFile(at % 2 ? [832, 1216] : [1216, 832]));
    api.next(["a lighthouse, storm"]);
    const made = await request.post(`/api/chats/${chat}/picture`, { data: {} });
    expect(made.status(), await made.text()).toBe(201);
  }
  return chat;
}

const part = (page: Page) => page.locator(".part", { has: page.getByRole("heading", { name: "Pictures from chats" }) });
const list = (page: Page) => page.getByRole("dialog", { name: "Pictures from chats" });
const whole = (page: Page) => page.getByRole("dialog", { name: "Picture", exact: true });
/** Where the arrows and Save stand to where the picture is from. */
const standing = (page: Page) =>
  whole(page).locator(".pic-foot").evaluate((foot) => {
    const [from, step, save] = [".pic-from a", ".pic-step button", ".btn-primary"].map((one) => foot.querySelector(one)!.getBoundingClientRect());
    return [step, save].map((one) => (one.top >= from.bottom ? "below" : one.bottom > from.top && one.left > from.right ? "beside" : "over"));
  });
/** Until every picture in `within` has come. */
const come = (page: Page, within: string) =>
  expect.poll(() => page.locator(`${within} img`).evaluateAll((all: HTMLImageElement[]) => all.length > 0 && all.every((one) => one.complete && one.naturalWidth > 0))).toBe(true);

test("the card's page shows its chats' pictures; filtered by chat, opened with the arrows, and the chat opened at one", async ({ page }) => {
  await page.goto(`/#/library/${card}`);
  const row = part(page).locator(".box-pic");
  await expect(row.first()).toBeVisible();
  expect(await row.count()).toBeLessThan(10);
  // From the row the arrows go through all, the newest first.
  await row.first().click();
  await expect(whole(page).locator(".pic-foot")).toContainText("From The harbour · Today");
  await expect(whole(page)).toContainText("1 of 10");
  // An upright picture's foot is too narrow for one line; a wide one's is not.
  await expect.poll(() => standing(page)).toEqual(["below", "below"]);
  await expect(whole(page).getByRole("button", { name: "Save" })).toBeInViewport({ ratio: 1 });
  await page.keyboard.press("ArrowRight");
  await expect(whole(page)).toContainText("2 of 10");
  await expect.poll(() => standing(page)).toEqual(["beside", "beside"]);
  await page.keyboard.press("Escape");
  await expect(whole(page)).toHaveCount(0);

  await part(page).getByRole("button", { name: "Show all pictures" }).click();
  await expect(list(page).locator(".thumb")).toHaveCount(10);
  await list(page).getByRole("button", { name: "Chat", exact: true }).click();
  await page.getByRole("menuitemradio", { name: /^Storm night/ }).click();
  const thumbs = list(page).locator(".thumb");
  await expect(thumbs).toHaveCount(8);
  await thumbs.nth(1).click();
  await expect(list(page)).toBeHidden();
  await page.keyboard.press("ArrowRight");
  await expect(whole(page)).toContainText("3 of 8");
  // A click beside it closes it, back to the dialog at the picture last shown, its filter kept.
  await page.mouse.click(5, 5);
  await expect(whole(page)).toHaveCount(0);
  await expect(thumbs).toHaveCount(8);
  await expect(thumbs.nth(2)).toBeFocused();

  await thumbs.nth(7).click();
  const src = await whole(page).locator(".picture-whole img").getAttribute("src");
  await whole(page).getByRole("link", { name: "Storm night" }).click();
  await expect(page).toHaveURL(new RegExp(`#/chats/${storm}$`));
  await expect(page.locator("dialog[open]")).toHaveCount(0);
  await expect(page.locator(".msg.found", { has: page.locator(`img.picture[src="${src}"]`) })).toBeInViewport();
  expect(harbour).toBeGreaterThan(storm);
});

for (const [width, height] of SIZES) {
  for (const theme of THEMES) {
    test.describe(`${width} px ${theme}`, () => {
      test.use({ viewport: { width, height }, colorScheme: theme });
      test.beforeEach(({ page }) => stopClock(page));
      const named = (name: string) => `${name}-${width}-${theme}.png`;

      test("the dialog Pictures from chats over the card's page", async ({ page }) => {
        await page.goto(`/#/library/${card}`);
        await part(page).getByRole("button", { name: "Show all pictures" }).click();
        await come(page, ".box-pics");
        await come(page, ".chat-pics");
        await picture(page, named("chat-pictures"), railChats(page, "Mira"));
      });

      test("a picture whole, with its foot", async ({ page }) => {
        await page.goto(`/#/library/${card}`);
        await part(page).locator(".box-pic").nth(2).click();
        await come(page, ".picture-whole");
        await picture(page, named("chat-picture"), railChats(page, "Mira"));
      });
    });
  }
}
