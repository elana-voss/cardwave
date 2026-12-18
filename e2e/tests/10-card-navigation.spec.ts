import type { APIRequestContext, Page } from "@playwright/test";
import { chooseView, expect, test } from "../test";
import { cardFile, ccv4File } from "../card";
import { chatWith, inLanguage } from "../stored";
import { ftl, languageCodes } from "../sweep";

// A card's page, its tags and its quick navigation: the tags are a list edited inside itself (a click on a tag's text
// edits it, a small x on hover removes it, "Add tag" adds one; an emptied tag is removed, a duplicate is not added, a
// comma ends a tag, Backspace in an empty tag removes it, the x is reached by Tab and then shows); the panel "Fields" at
// the right, in both views, lists the card's fields a line each, a click scrolls to one and the one in view is marked,
// it stays in place, its bar button closes and opens it (kept), and at 960 px and less it is a sheet closed at first, which a press on the page beside it closes, and once the page is left a press on it does not;
// no built-in field's name is cut in the list in any language (each page loaded anew in it, the language put back after); the left column is never taller than the window and stays in view; a text's open AI tools and earlier versions stay inside the main column, the panel open or closed, at four widths, and the page never scrolls sideways; "This character's chats" stands above the first message. One database for the file; each test makes its own card.
test.describe.configure({ mode: "serial" });

const long = (word: string) => Array.from({ length: 40 }, () => `${word} words that fill a line of the page.`).join("\n\n");

/** Makes a card with these tags; answers its id. */
async function make(request: APIRequestContext, name: string, tags: string[]): Promise<number> {
  const response = await request.post("/api/cards", { data: cardFile({ name, tags, first_mes: "Hello.", description: long("Description"), personality: long("Personality"), scenario: long("Scenario") }) });
  expect(response.status(), await response.text()).toBe(201);
  return (await response.json()).card_id;
}
const stored = async (request: APIRequestContext, card: number): Promise<string[]> => (await (await request.get(`/api/cards/${card}/edit`)).json()).tags;
const saved = (request: APIRequestContext, card: number, tags: string[]) => expect.poll(() => stored(request, card)).toEqual(tags);
const open = async (page: Page, card: number) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto(`/#/library/${card}`);
  await expect(page.locator(".side .tag-add")).toBeVisible();
};
const tag = (page: Page, at: number) => page.locator(".side .tag-item").nth(at);
const typed = (page: Page, at: number) => tag(page, at).getByRole("textbox", { name: "Tag" });

test("a click on a tag's text edits it where it stands, and a comma ends the tag", async ({ page, request }) => {
  const card = await make(request, "Tagged edit", ["alpha", "beta"]);
  await open(page, card);
  await typed(page, 1).click();
  await typed(page, 1).fill("gamma");
  await typed(page, 1).press(",");
  await expect(typed(page, 1)).not.toBeFocused();
  await saved(request, card, ["alpha", "gamma"]);
});

test("a small x without an outline shows on hover and removes the tag", async ({ page, request }) => {
  const card = await make(request, "Tagged remove", ["alpha", "beta"]);
  await open(page, card);
  const x = tag(page, 0).getByRole("button", { name: "Remove tag alpha" });
  await expect(x).toHaveCSS("opacity", "0");
  await tag(page, 0).hover();
  await expect(x).toHaveCSS("opacity", "1");
  expect(await x.evaluate((node) => getComputedStyle(node).borderTopWidth)).toBe("0px");
  await x.click();
  await saved(request, card, ["beta"]);
  await expect(page.locator(".side .tag-item")).toHaveCount(1);
});

test("Add tag adds one at the list's end, and a duplicate is not added", async ({ page, request }) => {
  const card = await make(request, "Tagged add", ["alpha"]);
  await open(page, card);
  await page.locator(".side .tag-add").click();
  await expect(page.getByRole("textbox", { name: "Tag" }).nth(1)).toBeFocused();
  await page.keyboard.type("Delta");
  await page.keyboard.press("Enter");
  await saved(request, card, ["alpha", "Delta"]);
  await page.locator(".side .tag-add").click();
  await page.keyboard.type("delta");
  await page.keyboard.press("Enter");
  await expect(page.locator(".side .tag-item")).toHaveCount(2);
  expect(await stored(request, card)).toEqual(["alpha", "Delta"]);
});

test("a tag emptied by editing is removed", async ({ page, request }) => {
  const card = await make(request, "Tagged empty", ["alpha", "beta"]);
  await open(page, card);
  await typed(page, 0).fill("");
  await typed(page, 0).press("Enter");
  await saved(request, card, ["beta"]);
});

test("Backspace in an empty tag removes it, and the x is reached by Tab and shows", async ({ page, request }) => {
  const card = await make(request, "Tagged keys", ["alpha", "beta"]);
  await open(page, card);
  await typed(page, 0).focus();
  await page.keyboard.press("Tab");
  const x = tag(page, 0).getByRole("button", { name: "Remove tag alpha" });
  await expect(x).toBeFocused();
  await expect(x).toHaveCSS("opacity", "1");
  await typed(page, 1).focus();
  await page.keyboard.press("Control+a");
  await page.keyboard.press("Backspace");
  await page.keyboard.press("Backspace");
  await saved(request, card, ["alpha"]);
  await expect(page.getByRole("textbox", { name: "Tag" })).toHaveCount(1);
});

test("a new tag left empty is removed, one written stays; the x keeps the focus in the list", async ({ page, request }) => {
  const card = await make(request, "Tagged blur", ["alpha", "beta"]);
  await open(page, card);
  await page.locator(".side .tag-add").click();
  await page.getByRole("textbox", { name: "Tag" }).nth(2).evaluate((node) => (node as HTMLElement).blur());
  await expect(page.locator(".side .tag-item")).toHaveCount(2);
  await page.locator(".side .tag-add").click();
  await page.keyboard.type("Zeta");
  await page.getByRole("textbox", { name: "Tag" }).nth(2).evaluate((node) => (node as HTMLElement).blur());
  await saved(request, card, ["alpha", "beta", "Zeta"]);
  await expect(page.locator(".side .tag-item")).toHaveCount(3);
  // The x of the second: the focus goes to the tag before, and the column is not drawn anew over it.
  await tag(page, 1).hover();
  await tag(page, 1).getByRole("button", { name: "Remove tag beta" }).click();
  await saved(request, card, ["alpha", "Zeta"]);
  await expect(typed(page, 0)).toBeFocused();
});

test.describe("on a touch screen", () => {
  test.use({ hasTouch: true, isMobile: true });
  test("the tag's x is 24 px", async ({ page, request }) => {
    const card = await make(request, "Tagged touch", ["alpha"]);
    await page.goto(`/#/library/${card}`);
    const x = page.locator(".tag-x").first();
    await expect(x).toBeAttached();
    const box = await x.evaluate((node) => ({ w: parseFloat(getComputedStyle(node).width), h: parseFloat(getComputedStyle(node).height) }));
    expect(box).toEqual({ w: 24, h: 24 });
  });
});

const fieldsPanel = (page: Page) => page.getByRole("complementary", { name: "Fields" });

for (const view of ["Showcase", "Details"]) {
  test(`${view}: the Fields panel at the right lists the fields a line each, a click scrolls to one and marks it, and it stays in view`, async ({ page, request }) => {
    const card = await make(request, `Fields in ${view}`, ["alpha"]);
    await open(page, card);
    if (view === "Details") await chooseView(page, "Details");
    const panel = fieldsPanel(page);
    const links = panel.locator(".field-link");
    await expect(links.first()).toHaveText("First message");
    await expect(links.first()).toHaveAttribute("aria-current", "location");
    // It stands right of the texts; each name keeps one line.
    const [box, main] = [(await panel.boundingBox())!, (await page.locator("section.main-card").boundingBox())!];
    expect(box.x).toBeGreaterThanOrEqual(main.x + main.width - 1);
    const talk = links.filter({ hasText: /^Talkativeness$/ });
    expect((await talk.boundingBox())!.height).toBeLessThan(40);
    expect((await talk.boundingBox())!.x + (await talk.boundingBox())!.width).toBeLessThanOrEqual(box.x + box.width);
    const scenario = links.filter({ hasText: /^Scenario/ });
    await scenario.click();
    const block = page.locator("section.tb", { has: page.getByRole("heading", { name: /^Scenario/ }) });
    await expect.poll(async () => Math.abs((await block.boundingBox())!.y - main.y)).toBeLessThan(120);
    await expect(scenario).toHaveAttribute("aria-current", "location");
    await expect(links.first()).not.toHaveAttribute("aria-current", "location");
    expect((await panel.boundingBox())!.y).toBe(box.y);
  });
}

test("a click on a field marks it, the last ones too, through an edit; a scroll after it moves the mark", async ({ page, request }) => {
  const card = await make(request, "Fields marked", ["alpha"]);
  await open(page, card);
  const links = fieldsPanel(page).locator(".field-link");
  const [last, before] = [links.last(), links.nth((await links.count()) - 2)];
  await expect(last).toHaveText("Talkativeness");
  // The page cannot scroll the last fields to its top: the click marks them all the same.
  await before.click();
  await expect(before).toHaveAttribute("aria-current", "location");
  await last.click();
  await expect(last).toHaveAttribute("aria-current", "location");
  await expect(fieldsPanel(page).locator("[aria-current]")).toHaveCount(1);
  // An edit draws the page anew: the mark stays.
  const talk = page.getByRole("textbox", { name: "Talkativeness, in percent, from 0 to 100" });
  await talk.fill("40");
  await talk.press("Enter");
  await expect.poll(async () => (await (await request.get(`/api/cards/${card}/edit`)).json()).characters[0].talkativeness).toBe(0.4);
  await expect(last).toHaveAttribute("aria-current", "location");
  // The user's scroll moves the mark by where the fields stand.
  await page.mouse.move(600, 450);
  await page.mouse.wheel(0, -100000);
  await expect(links.first()).toHaveAttribute("aria-current", "location");
  await expect(last).not.toHaveAttribute("aria-current", "location");
});

test("a clicked field stays marked through the page's own scrolls, a text shortened under it and a field chosen by Enter; the user's wheel moves the mark", async ({ page, request }) => {
  const made = await request.post("/api/cards", {
    data: cardFile({ name: "Fields held", first_mes: "Hello.", description: long("Description"), scenario: long("Scenario"), post_history_instructions: long("Closing").split("\n\n").slice(0, 4).join("\n\n") }),
  });
  expect(made.status(), await made.text()).toBe(201);
  await open(page, (await made.json()).card_id);
  const links = fieldsPanel(page).locator(".field-link");
  const [closing, last] = [links.filter({ hasText: /^Closing instructions$/ }), links.last()];
  await closing.click();
  await expect(closing).toHaveAttribute("aria-current", "location");
  // At the page's bottom, too short to reach the top: by the scroll alone Scenario would be marked. Its last lines
  // deleted by keyboard, the page grows shorter and pulls its scroll back itself.
  const block = page.locator(".reading section.tb", { has: page.getByRole("heading", { name: "Closing instructions", exact: true }) });
  await block.locator(".tb-body").click();
  const text = block.locator(".tb-body textarea");
  await expect(text).toBeFocused();
  await text.press("Control+End");
  const before = (await block.boundingBox())!.y;
  for (let line = 0; line < 4; line++) await text.press("Shift+ArrowUp");
  await text.press("Delete");
  await expect.poll(async () => (await block.boundingBox())!.y).toBeGreaterThan(before);
  await expect(closing).toHaveAttribute("aria-current", "location");
  // A field chosen by Enter is marked.
  await last.focus();
  await page.keyboard.press("Enter");
  await expect(last).toHaveAttribute("aria-current", "location");
  await expect(fieldsPanel(page).locator("[aria-current]")).toHaveCount(1);
  // The user's wheel moves the mark by where the fields stand.
  await page.mouse.move(600, 450);
  await page.mouse.wheel(0, -100000);
  await expect(links.first()).toHaveAttribute("aria-current", "location");
});

/** The card's own texts the Fields list names besides its group chat greetings and notes: from First message to Talkativeness. */
const FIELDS = 10;

/**
 * A card with every built-in name the Fields list can show: each text, 99 group chat greetings, and a note at each
 * depth that is the largest up to 999 of a plural form of a language (the widest number of each form).
 */
function everyName(depths: number[]): Buffer {
  const greetings = Array.from({ length: 99 }, (_, at) => `[greeting.g${at}]\ntext = "Hello, ${at}."`);
  const notes = depths.map((depth) => `[prompt.n${depth}]\ndepth = ${depth}\ntext = "Note ${depth}."`);
  return ccv4File(`spec = "ccv4:1.0.0"

[meta-info]
title = "Fields named"

[name.n]
text = "Nell"

[description.n]
text = "Tall."

[personality.n]
text = "Calm."

[scenario.n]
text = "A harbour."

[dialogue-example.n]
text = "<START>"

[greeting.first]
text = "Hello."

${greetings.join("\n\n")}

[prompt.main]
text = "Write tersely."

[prompt.after]
text = "Stay in the scene."

${notes.join("\n\n")}

[creator-note.n]
text = "For readers."

[character.n]
name-card = "Fields named"
name-char = "name.n"
greetings = ["greeting.first"]
group-greetings = [${greetings.map((_, at) => `"greeting.g${at}"`).join(", ")}]
creator-note = "creator-note.n"
prompt = ["prompt.main", "name.n", "description.n", "personality.n", "scenario.n", "dialogue-example.n", ${depths.map((depth) => `"prompt.n${depth}"`).join(", ")}, "CHAT-HISTORY", "prompt.after"]
`);
}

test("no built-in field's name is cut in the Fields list, in any language, group chat greetings to 99 and notes to 999 messages back", async ({ page, request }) => {
  const languages = languageCodes();
  // Per language and plural form, the largest depth up to 999 of that form.
  const widest = new Map<string, number>();
  for (const code of languages) {
    const rules = new Intl.PluralRules(code);
    for (let depth = 0; depth <= 999; depth++) widest.set(`${code} ${rules.select(depth)}`, depth);
  }
  const depths = [...new Set(widest.values())].sort((a, b) => a - b);
  const made = await request.post("/api/cards", { data: everyName(depths) });
  expect(made.status(), await made.text()).toBe(201);
  const card = (await made.json()).card_id;
  await page.setViewportSize({ width: 1440, height: 900 });
  for (const code of languages) {
    await inLanguage(request, code, async () => {
      // A page loaded anew in the language, measured once its names are drawn in it.
      await page.goto("about:blank");
      await page.goto(`/#/library/${card}`);
      await expect(page.locator("html")).toHaveAttribute("lang", code);
      const links = page.locator(".fields-panel .field-link");
      await expect(links.filter({ hasText: ftl(code).get("card-texts-first-message")! }).first()).toBeVisible();
      // Every text, each group chat greeting and each note has its line.
      await expect(links).toHaveCount(FIELDS + 99 + depths.length);
      expect(await links.first().evaluate((node) => getComputedStyle(node).fontSize), code).toBe("13px");
      // Soft: one run names the cut names of every language.
      const cut = await links.evaluateAll((nodes) => nodes.filter((node) => node.scrollWidth > node.clientWidth).map((node) => node.textContent));
      expect.soft(cut, code).toEqual([]);
    });
  }
});

test("the Fields panel closes and opens by its button in the bar, and stays as it was left", async ({ page, request }) => {
  const card = await make(request, "Fields toggled", ["alpha"]);
  await open(page, card);
  await expect(fieldsPanel(page)).toBeVisible();
  await page.getByRole("button", { name: "Hide fields" }).click();
  await expect(fieldsPanel(page)).toBeHidden();
  await expect(page.getByRole("button", { name: "Show fields" })).toHaveAttribute("aria-pressed", "false");
  await page.reload();
  await expect(page.locator(".side .tag-add")).toBeVisible();
  await expect(fieldsPanel(page)).toBeHidden();
  await page.getByRole("button", { name: "Show fields" }).click();
  await expect(fieldsPanel(page)).toBeVisible();
  await expect(page.getByRole("button", { name: "Hide fields" })).toHaveAttribute("aria-pressed", "true");
});

test("in a window of 960 px or less the Fields panel is a sheet, closed at first, which its x and a field's click close", async ({ page, request }) => {
  const card = await make(request, "Fields narrow", ["alpha"]);
  await open(page, card);
  await page.setViewportSize({ width: 800, height: 700 });
  await expect(fieldsPanel(page)).toBeHidden();
  await page.getByRole("button", { name: "Show fields" }).click();
  const panel = fieldsPanel(page);
  await expect(panel).toBeVisible();
  await panel.getByRole("button", { name: "Close" }).click();
  await expect(panel).toBeHidden();
  await page.getByRole("button", { name: "Show fields" }).click();
  await panel.getByRole("button", { name: /^Scenario/ }).click();
  await expect(panel).toBeHidden();
  // Opened for the moment: a wide window shows it again as it was left there, open.
  await page.setViewportSize({ width: 1440, height: 900 });
  await expect(panel).toBeVisible();
});

test("in a window of 960 px or less a press on the page beside the sheet closes it, one on the sheet or the left navigation does not; wide, none does", async ({ page, request }) => {
  const card = await make(request, "Fields beside", ["alpha"]);
  await open(page, card);
  await page.setViewportSize({ width: 800, height: 700 });
  const panel = fieldsPanel(page);
  const press = (target: string) => page.locator(target).first().dispatchEvent("pointerdown");
  await page.getByRole("button", { name: "Show fields" }).click();
  await expect(panel).toBeVisible();
  await panel.locator(".panel-label").dispatchEvent("pointerdown");
  await press("#rail");
  await expect(panel).toBeVisible();
  await press(".main-card .side");
  await expect(panel).toBeHidden();
  // Wide, the panel is no sheet: a press on the page leaves it open.
  await page.setViewportSize({ width: 1440, height: 900 });
  await expect(panel).toBeVisible();
  await press(".main-card .side");
  await expect(panel).toBeVisible();
  // The page left with the sheet open, a press on the old page changes nothing: handles, as a locator cannot see a
  // node no longer in the page.
  await page.setViewportSize({ width: 800, height: 700 });
  await expect(panel).toBeHidden();
  await page.getByRole("button", { name: "Show fields" }).click();
  await expect(panel).toBeVisible();
  const [old, sheet, toggle] = await Promise.all([page.locator(".main-card"), panel, page.getByRole("button", { name: "Hide fields" })].map((one) => one.elementHandle()));
  const errors: string[] = [];
  page.on("pageerror", (error) => errors.push(error.message));
  await page.goto("/#/library");
  await expect.poll(() => old!.evaluate((node) => node.isConnected)).toBe(false);
  await old!.evaluate((node) => node.dispatchEvent(new PointerEvent("pointerdown", { bubbles: true })));
  expect(await sheet!.evaluate((node) => (node as HTMLElement).hidden)).toBe(false);
  expect(await toggle!.getAttribute("aria-pressed")).toBe("true");
  expect(errors).toEqual([]);
});

test("in a window of 960 px or less the sheet takes the focus when it opens, and Escape closes it from anywhere on the page", async ({ page, request }) => {
  const card = await make(request, "Fields escape", ["alpha"]);
  await open(page, card);
  await page.setViewportSize({ width: 800, height: 700 });
  const toggle = page.getByRole("button", { name: "Show fields" });
  await toggle.focus();
  await page.keyboard.press("Enter");
  const panel = fieldsPanel(page);
  await expect(panel).toBeVisible();
  await expect(panel.locator(":focus")).toHaveCount(1);
  // Focus on the page itself, outside the sheet: Escape still closes it, and the focus goes back to the bar's button.
  await page.locator(".side .tag-add").focus();
  await page.keyboard.press("Escape");
  await expect(panel).toBeHidden();
  await expect(page.getByRole("button", { name: "Show fields" })).toBeFocused();
});

test("the focus ring of what stands in the left column is not cut off by the column", async ({ page, request }) => {
  const card = await make(request, "Rings", ["alpha", "beta", "gamma", "delta", "epsilon", "zeta", "eta"]);
  await open(page, card);
  // A ring is 2 px wide, 2 px off its box (app.css `.plain`, cardwave.css `.textbtn`).
  const RING = 4;
  const room = (target: ReturnType<Page["locator"]>) =>
    target.evaluate((node) => {
      const [side, box] = [document.querySelector(".cols > .side")!.getBoundingClientRect(), node.getBoundingClientRect()];
      return Math.min(box.left - side.left, side.right - box.right);
    });
  for (const target of [page.locator(".side .tag-add"), page.locator(".side .tag-more"), typed(page, 0), page.locator(".side .creator textarea")]) {
    await target.focus();
    expect(await room(target), String(target)).toBeGreaterThanOrEqual(RING);
  }
});

test("the left column is never taller than the window and stays in view while the page scrolls", async ({ page, request }) => {
  const card = await make(request, "Many tags", Array.from({ length: 40 }, (_, at) => `tag ${at}`));
  await open(page, card);
  await page.setViewportSize({ width: 1440, height: 500 });
  const side = page.locator(".cols > .side");
  const main = page.locator("section.main-card");
  await side.getByRole("button", { name: "+35 more" }).click();
  const within = async () => {
    const [column, window] = [(await side.boundingBox())!, (await main.boundingBox())!];
    return column.y >= window.y && column.y + column.height <= window.y + window.height;
  };
  await expect.poll(async () => (await side.boundingBox())!.height <= (await main.boundingBox())!.height).toBe(true);
  await main.evaluate((node) => node.scrollTo(0, node.scrollHeight / 2));
  await expect.poll(within).toBe(true);
  // At the page's end too, where the column stops with the texts' row: its first tag stays in reach.
  await main.evaluate((node) => node.scrollTo(0, node.scrollHeight));
  await expect.poll(within).toBe(true);
});

for (const view of ["Showcase", "Details"]) {
  test(`${view}: a text's open AI tools and earlier versions stay inside the main column, the Fields panel open or closed, at every width`, async ({ page, request }) => {
    const card = await make(request, `Menus in ${view}`, ["alpha"]);
    await open(page, card);
    if (view === "Details") await chooseView(page, "Details");
    const main = page.locator("section.main-card");
    const personality = page.locator("section.tb", { has: page.getByRole("heading", { name: /^Personality/ }) });
    const sideways = () => main.evaluate((node) => node.scrollWidth - node.clientWidth);
    // Every menu of a text (`.tb > .pop.*`, card-block.ts): its button and its class.
    const menus = [
      ["Earlier versions of Personality", "drafts"],
      ["AI tools for Personality", "ai"],
    ];
    for (const width of [1440, 1280, 1100, 961]) {
      await page.setViewportSize({ width, height: 900 });
      for (const shown of [true, false]) {
        const at = `${view} ${width} px, panel ${shown ? "open" : "closed"}`;
        const toggle = page.getByRole("button", { name: shown ? "Show fields" : "Hide fields" });
        if (await toggle.isVisible()) await toggle.click();
        await expect(fieldsPanel(page)).toBeVisible({ visible: shown });
        await expect.poll(sideways, { message: `${at}: sideways scroll before` }).toBeLessThanOrEqual(0);
        for (const [name, kind] of menus) {
          await personality.scrollIntoViewIfNeeded();
          await personality.hover();
          await personality.getByRole("button", { name }).click();
          const menu = personality.locator(`.pop.${kind}`);
          await expect(menu).toBeVisible();
          // The main column is the page bar's width: its right edge is the page's margin.
          const [box, column] = [(await menu.boundingBox())!, (await page.locator("header.pbar").boundingBox())!];
          expect(box.x, `${at}: ${kind}'s left edge`).toBeGreaterThanOrEqual(column.x);
          expect(box.x + box.width, `${at}: ${kind}'s right edge`).toBeLessThanOrEqual(column.x + column.width + 0.5);
          expect(await sideways(), `${at}: ${kind}, sideways scroll`).toBeLessThanOrEqual(0);
          await page.keyboard.press("Escape");
          await expect(menu).toBeHidden();
        }
      }
    }
  });
}

test("This character's chats stands above the first message",async ({ page, request }) => {
  const card = await make(request, "Chats above", ["alpha"]);
  await chatWith(request, card);
  await open(page, card);
  const chats = page.getByText("This character's chats", { exact: true });
  await expect(chats).toBeVisible();
  const first = page.locator(".reading section.tb").first();
  expect((await chats.boundingBox())!.y).toBeLessThan((await first.boundingBox())!.y);
});
