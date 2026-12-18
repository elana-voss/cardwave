import type { APIRequestContext, BrowserContext, Locator, Page } from "@playwright/test";
import { chooseView, composer, expect, test } from "../test";
import { cardFile } from "../card";
import { chatWith } from "../stored";

// The card page's texts placed by text-fit.ts (milestone 248): the title held to three lines and "…" until written in,
// and every growing box as high as its words need, whatever changed them. A box's need is measured at height 0
// (`mismatches`); the title and the creator, which are cut while not written in, are measured by their own steps.
// The one-line names (a tag, an entry name) are the title's field at one line; the composer grows to eight lines.
// Read-only texts (`fitText`): one site of each kind, C (one line), D (two lines), E (wrapped whole), with the tooltip.
// The card's page scrolls in one box whose bar is at the window's right edge, the side column never scrolling itself.
// Each step of heights (`heights`) runs twice: on the browser's `field-sizing`, and on the module's measured heights,
// as a browser without it gets.

/** A step of heights, run on `field-sizing` and again on measured heights (text-fit.ts's fallback, by its flag). */
function heights(name: string, body: (fixtures: { page: Page; request: APIRequestContext; context: BrowserContext }) => Promise<void>): void {
  test(name, async ({ page, request, context }) => body({ page, request, context }));
  test(`${name}, on measured heights`, async ({ page, request, context }) => {
    await page.addInitScript(() => localStorage.setItem("text-fit-fallback", "1"));
    await body({ page, request, context });
  });
}

const long = (word: string) => Array.from({ length: 30 }, () => `${word} words that fill a line of the page.`).join("\n\n");
const longTitle = Array.from({ length: 16 }, (_, n) => `Endless${n} title`).join(" ");

/** Each shown growing box, but the cut ones (the title, the creator, a one-line name), whose shown height differs from the one its words need. */
const mismatches = (page: Page) =>
  page.evaluate(() =>
    [...document.querySelectorAll("textarea")]
      .filter((one) => one.getBoundingClientRect().height > 0 && !one.closest(".fit-box[style*='--fit-lines']") && one.ariaLabel !== "Message")
      .flatMap((one) => {
        const shown = Math.round(one.getBoundingClientRect().height);
        const [height, min, max] = [one.style.height, one.style.minHeight, one.style.maxHeight];
        Object.assign(one.style, { height: "0px", minHeight: "0px", maxHeight: "none" });
        const needs = one.scrollHeight + (one.offsetHeight - one.clientHeight);
        Object.assign(one.style, { height, minHeight: min, maxHeight: max });
        return Math.abs(shown - needs) > 1 ? [`${one.ariaLabel}: ${shown} shown, ${needs} needed`] : [];
      }),
  );

const fits = async (page: Page, step: string) => expect.poll(() => mismatches(page), { message: step, timeout: 3000 }).toEqual([]);

/** Adds a card of `data`, its file marked with the test's title: the two runs of a step of heights add the same
 *  card, and the same file twice is refused as already in the library. */
async function addCard(request: APIRequestContext, data: Record<string, unknown>): Promise<number> {
  const file = cardFile({ first_mes: "Hello.", extensions: { e2e: test.info().title }, ...data });
  const response = await request.post("/api/cards", { data: file });
  expect(response.status(), await response.text()).toBe(201);
  return (await response.json()).card_id;
}

/** Saves the card's text holding `from` as `to`, as another window would; the page reads it back through the events. */
async function setElsewhere(request: APIRequestContext, card: number, from: string, to: string): Promise<void> {
  const edit = await (await request.get(`/api/cards/${card}/edit`)).json();
  const swap = (one: any): void => {
    if (one && typeof one === "object") for (const key of Object.keys(one)) one[key] === from && key === "text" ? (one[key] = to) : swap(one[key]);
  };
  swap(edit);
  expect((await request.put(`/api/cards/${card}/edit`, { data: edit })).status()).toBe(200);
}

/** Opens a card named `name` (a test's own: the same card file twice is one card) with a long description at 1440 px in Details; returns the card and its Scenario box. */
async function openDetails(page: Page, request: APIRequestContext, name: string): Promise<{ card: number; scenario: Locator }> {
  const card = await addCard(request, { name, description: long("Description"), personality: "calm", scenario: "glass body" });
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto(`/#/library/${card}`);
  await page.locator(".tag-add").first().waitFor();
  await chooseView(page, "Details");
  await expect(page.locator(".cdv-info")).toBeVisible();
  return { card, scenario: page.getByRole("textbox", { name: "Scenario" }).first() };
}

heights("a card page's growing boxes are as high as their words when drawn, in each view, width, text size and spacing", async ({ page, request }) => {
  await openDetails(page, request, "Drawn boxes");
  await fits(page, "Details, first drawn");
  await chooseView(page, "Showcase");
  await expect(page.locator(".cdv-info")).toHaveCount(0);
  await expect(page.getByRole("textbox", { name: "Description" }).first()).toBeVisible();
  // Drawn, the empty boxes (Example dialogue and the rest) included.
  await fits(page, "Showcase");
  await chooseView(page, "Details");
  await expect(page.locator(".cdv-info")).toBeVisible();
  await fits(page, "Details again");
  await page.setViewportSize({ width: 1100, height: 900 });
  await fits(page, "1100 wide");
  await page.setViewportSize({ width: 1440, height: 900 });
  await fits(page, "1440 wide again");
  await page.evaluate(() => (document.documentElement.style.fontSize = "20px"));
  await fits(page, "text size");
  await chooseView(page, "Compact spacing");
  await page.keyboard.press("Escape"); // Compact spacing leaves the menu open
  await fits(page, "Compact spacing");
});

heights("a card page's growing box is as high as its words while typed in and deleted from", async ({ page, request }) => {
  const { scenario } = await openDetails(page, request, "Typed boxes");
  await scenario.click();
  await scenario.press("End");
  await page.keyboard.type(" " + "more words ".repeat(40));
  await fits(page, "typed");
  for (let n = 0; n < 441; n++) await page.keyboard.press("Backspace");
  await expect(scenario).toHaveValue("glass body");
  await fits(page, "typed and deleted");
});

heights("a card page's growing box is as high as its words when its text is set from elsewhere", async ({ page, request }) => {
  const { card, scenario } = await openDetails(page, request, "Boxes set elsewhere");
  await setElsewhere(request, card, "glass body", long("Elsewhere"));
  await expect(scenario).toHaveValue(long("Elsewhere"));
  await fits(page, "set from elsewhere, long");
  await setElsewhere(request, card, long("Elsewhere"), "glass");
  await expect(scenario).toHaveValue("glass");
  await fits(page, "set from elsewhere, short");
});

heights("a card page's growing boxes are as high as their words when the Fields panel closes and opens", async ({ page, request }) => {
  await openDetails(page, request, "Boxes beside the panel");
  await page.getByRole("button", { name: "Hide fields" }).click();
  await fits(page, "panel closed");
  await page.getByRole("button", { name: "Show fields" }).click();
  await fits(page, "panel open again");
});

/** The boxes scrolling around the card's page, its right edge each, and whether the side column scrolls by itself. */
const scrolling = (page: Page) =>
  page.evaluate(() => {
    const main = document.querySelector(".main-card")!;
    const boxes = [main, ...(function* up(one: Element | null): Generator<Element> { for (; one; one = one.parentElement) yield one; })(main.parentElement)]
      .filter((one) => /auto|scroll/.test(getComputedStyle(one).overflowY) && one.scrollHeight > one.clientHeight + 1)
      .map((one) => `${one.className.split(" ")[0]} right ${Math.round(one.getBoundingClientRect().right)}`);
    const side = document.querySelector(".cols > .side");
    return [...boxes, ...(side && getComputedStyle(side).overflowY !== "visible" ? [".side scrolls itself"] : [])].join("; ");
  });

test("a card's page scrolls in one box whose bar is at the window's right edge, the Fields panel open or closed", async ({ page, request }) => {
  const card = await addCard(request, { name: "Scrolled page", description: long("Description"), personality: long("Personality") });
  await page.goto(`/#/library/${card}`);
  await page.locator(".tag-add").first().waitFor();
  for (const view of ["Showcase", "Details"]) {
    await chooseView(page, view);
    for (const width of [1440, 1100]) {
      await page.setViewportSize({ width, height: 900 });
      for (const open of [true, false]) {
        const toggle = page.getByRole("button", { name: open ? "Show fields" : "Hide fields" });
        if (await toggle.isVisible()) await toggle.click();
        await expect(page.locator(".fields-panel")).toBeVisible({ visible: open });
        const box = (await scrolling(page)).replace(/^\S+/, "box");
        expect(box, `${view} at ${width}, Fields ${open ? "open" : "closed"}`).toBe(`box right ${width}`);
      }
    }
  }
});

test("the side column goes along with the page once the window is made lower than it, and stays in view once higher", async ({ page, request }) => {
  const card = await addCard(request, { name: "Side column", description: long("Description") });
  await page.setViewportSize({ width: 1440, height: 1400 });
  await page.goto(`/#/library/${card}`);
  await page.locator(".tag-add").first().waitFor();
  await chooseView(page, "Showcase");
  const long_ = () => page.locator(".cols > .side").evaluate((node) => node.classList.contains("long"));
  await expect.poll(long_, { message: "1400 high" }).toBe(false);
  // Only the height changes: neither the page's nor the column's own size does. The column is about 200 px high.
  await page.setViewportSize({ width: 1440, height: 240 });
  await expect.poll(long_, { message: "240 high" }).toBe(true);
  await page.setViewportSize({ width: 1440, height: 1400 });
  await expect.poll(long_, { message: "1400 high again" }).toBe(false);
});

heights("a long title shows three lines and … until clicked, whole while written in, one line of words whatever is pasted", async ({ page, request, context }) => {
  const card = await addCard(request, { name: longTitle, description: "glass body" });
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto(`/#/library/${card}`);
  await page.locator(".tag-add").first().waitFor();
  await chooseView(page, "Showcase");
  const title = page.getByRole("textbox", { name: "Title", exact: true });
  await expect(title).toHaveValue(longTitle);
  const lines = () => title.evaluate((node) => Math.round(node.getBoundingClientRect().height / parseFloat(getComputedStyle(node).lineHeight)));
  const heading = page.locator("h1.hero-title");
  // Not written in: three lines, the rest cut by "…" (the copy shown in its place, clamped to three lines).
  await expect.poll(lines).toBe(3);
  const copy = heading.locator(".fit-copy");
  await expect(copy).toBeVisible();
  expect(await copy.evaluate((node) => [getComputedStyle(node).webkitLineClamp, node.scrollHeight > node.clientHeight + 1])).toEqual(["3", true]);
  // Written in: whole.
  await title.click();
  await expect.poll(lines).toBeGreaterThan(3);
  // No line hidden. The heading's line height (1.15) is below its font's, so `scrollHeight` also counts the last
  // line's glyph area under its line (about 3 px here), which `field-sizing` rightly leaves out: less than half a line.
  expect(await title.evaluate((node) => (node.scrollHeight - node.clientHeight) / parseFloat(getComputedStyle(node).lineHeight))).toBeLessThan(0.5);
  const whole = await heading.evaluate((node) => node.getBoundingClientRect().height);
  // A click under it: the title keeps its height until the click is done, so what was under the pointer is clicked.
  const box = (await heading.boundingBox())!;
  await page.mouse.move(box.x + box.width / 2, box.y + box.height + 6);
  await page.mouse.down();
  await expect(title).not.toBeFocused();
  expect(Math.abs((await heading.evaluate((node) => node.getBoundingClientRect().height)) - whole)).toBeLessThanOrEqual(1);
  await page.mouse.up();
  await expect.poll(lines).toBe(3);
  // Enter leaves it, and adds no line.
  await title.click();
  await title.press("End");
  await title.press("Enter");
  await expect(title).not.toBeFocused();
  await expect(title).toHaveValue(longTitle);
  // A pasted line break is a space.
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  await title.click();
  await title.press("ControlOrMeta+a");
  await page.evaluate(() => navigator.clipboard.writeText("a\nb"));
  await title.press("ControlOrMeta+v");
  await expect(title).toHaveValue("a b");
  await title.press("Enter");
  await expect.poll(async () => (await (await request.get(`/api/cards/${card}/edit`)).json()).title).toBe("a b");
});

/**
 * A one-line name a user writes (milestone 248, the title's field at one line): long, one line and "…" while not
 * written in; whole once clicked; Enter leaves it; a pasted line break is a space. Leaves it written in.
 */
async function oneLineName(page: Page, field: Locator, step: string): Promise<void> {
  const lines = () => field.evaluate((node) => Math.round(node.getBoundingClientRect().height / parseFloat(getComputedStyle(node).lineHeight)));
  await expect.poll(lines, { message: `${step}: one line` }).toBe(1);
  const copy = field.locator("xpath=following-sibling::*[contains(@class,'fit-copy')]");
  await expect(copy, `${step}: its "…"`).toBeVisible();
  expect(await copy.evaluate((node) => [getComputedStyle(node).webkitLineClamp, node.scrollHeight > node.clientHeight + 1]), `${step}: cut`).toEqual(["1", true]);
  const was = await field.inputValue();
  await field.click();
  await expect.poll(lines, { message: `${step}: whole` }).toBeGreaterThan(1);
  await field.press("End");
  await field.press("Enter");
  await expect(field, `${step}: Enter leaves`).not.toBeFocused();
  await expect(field).toHaveValue(was);
  await expect.poll(lines).toBe(1);
  await field.click();
  await field.press("ControlOrMeta+a");
  await page.evaluate(() => navigator.clipboard.writeText("a\nb"));
  await field.press("ControlOrMeta+v");
  await expect(field, `${step}: pasted`).toHaveValue("a b");
}

heights("a long tag and a long entry name show one line and … until clicked, whole while written in", async ({ page, request, context }) => {
  await context.grantPermissions(["clipboard-read", "clipboard-write"]);
  const card = await addCard(request, { name: "Long names", description: "glass body", tags: [longTitle] });
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto(`/#/library/${card}`);
  await page.locator(".tag-add").first().waitFor();
  await oneLineName(page, page.getByRole("textbox", { name: "Tag", exact: true }).first(), "tag");
  const world = { entries: { 0: { key: ["glass"], comment: longTitle, content: "Glass." } } };
  const made = await request.post(`/api/lorebooks?name=Long.json`, { data: Buffer.from(JSON.stringify(world)) });
  expect(made.status(), await made.text()).toBe(201);
  await page.goto(`/#/library/lorebooks/${(await made.json()).lorebook.id}`);
  await page.locator(".entry-line").first().getByRole("link").click();
  await oneLineName(page, page.locator(".entry-form .edit-head h2").getByRole("textbox", { name: "Entry name" }), "entry name");
});

heights("a short tag sized to its words stays one line while written in", async ({ page, request }) => {
  const card = await addCard(request, { name: "Short tag", description: "glass body", tags: ["30"] });
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto(`/#/library/${card}`);
  await page.locator(".tag-add").first().waitFor();
  const field = page.getByRole("textbox", { name: "Tag", exact: true }).first();
  const high = async () => Math.round((await field.boundingBox())!.height);
  const one = await high();
  await field.focus();
  await field.press("End");
  for (const key of ["5", "x", "y", "Backspace", "7", "8"]) {
    await field.press(key);
    expect(await high(), `after ${key}: the same one line`).toBe(one);
  }
  await expect(field).toHaveValue("305x78");
});

test("a cut field's shown copy has the field's own font, at the desktop's width, in Compact and on a phone", async ({ page, request }) => {
  const card = await addCard(request, { name: "Copy font", description: "glass body" });
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto(`/#/library/${card}`);
  await page.locator(".tag-add").first().waitFor();
  const field = page.getByRole("textbox", { name: "Name in the chat", exact: true });
  const fonts = () =>
    field.evaluate((node) => {
      const of = (one: Element) => ["fontFamily", "fontSize", "fontWeight", "lineHeight", "letterSpacing"].map((key) => getComputedStyle(one).getPropertyValue(key.replace(/[A-Z]/g, (c) => "-" + c.toLowerCase())));
      const copy = node.parentElement!.querySelector(".fit-copy")!;
      return JSON.stringify(of(copy)) === JSON.stringify(of(node)) ? "same" : `copy ${of(copy).join(" ")}, field ${of(node).join(" ")}`;
    });
  await expect.poll(fonts, { message: "1440 wide" }).toBe("same");
  await chooseView(page, "Compact spacing");
  await page.keyboard.press("Escape");
  await expect.poll(fonts, { message: "Compact spacing" }).toBe("same");
  await page.setViewportSize({ width: 390, height: 800 });
  await expect.poll(fonts, { message: "390 wide" }).toBe("same");
});

heights("the composer grows with its words to eight lines, then scrolls, and shrinks again", async ({ page, request }) => {
  const card = await addCard(request, { name: "Composer", description: "glass body" });
  const chat = await chatWith(request, card);
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto(`/#/chats/${chat}`);
  const field = composer(page);
  const lines = () =>
    field.evaluate((node) => {
      const style = getComputedStyle(node);
      return Math.round((node.clientHeight - parseFloat(style.paddingTop) - parseFloat(style.paddingBottom)) / parseFloat(style.lineHeight));
    });
  const scrolls = () => field.evaluate((node) => node.scrollHeight > node.clientHeight + 1);
  await field.fill("One line.");
  await expect.poll(lines, { message: "one line" }).toBe(1);
  await field.fill("One.\nTwo.\nThree.");
  await expect.poll(lines, { message: "three lines" }).toBe(3);
  await field.fill(Array.from({ length: 20 }, (_, n) => `Line ${n}.`).join("\n"));
  // Held at the composer's own height of eight lines (its `max-height`), then it scrolls.
  await expect.poll(() => field.evaluate((node) => Math.abs(parseFloat(getComputedStyle(node).height) - parseFloat(getComputedStyle(node).maxHeight)) <= 1), { message: "held at eight" }).toBe(true);
  expect(await scrolls()).toBe(true);
  await field.fill("Short.");
  await expect.poll(lines, { message: "shrunk" }).toBe(1);
  expect(await scrolls()).toBe(false);
});

// A read-only text (`fitText`): kind C one line and "…", kind D its lines and "…", kind E wrapped whole; each within
// its box, and a cut one's whole words in the tooltip on hover and on a keyboard focus of its row.
const spaceless = (start: string) => start + "w".repeat(400);

/** Whether `node`'s box lies inside the box found by `selector` from it, across, to a pixel (what it cuts, `ending` says). */
const within = (node: Locator, selector: string) =>
  node.evaluate((one, selector) => {
    const [a, b] = [one.getBoundingClientRect(), one.closest(selector)!.getBoundingClientRect()];
    return a.left >= b.left - 1 && a.right <= b.right + 1 ? "within" : `${a.left}..${a.right} in ${b.left}..${b.right}, ${one.scrollWidth} wide in ${one.clientWidth}`;
  }, selector);

/** How `node` ends: "…" with the lines it shows, or whole. */
const ending = (node: Locator) =>
  node.evaluate((one) => {
    const style = getComputedStyle(one);
    const lines = Math.round(one.clientHeight / parseFloat(style.lineHeight));
    const cut = one.scrollHeight > one.clientHeight + 1 || one.scrollWidth > one.clientWidth + 1;
    return !cut ? "whole" : style.textOverflow === "ellipsis" || style.webkitLineClamp !== "none" ? `… after ${lines}` : "cut without …";
  });

async function tipShows(page: Page, node: Locator, focus: Locator, whole: string, step: string): Promise<void> {
  const tip = page.locator("#off-tip");
  // By the pointer's place: a row's stretched link lies over its texts, as for the user.
  const box = (await node.boundingBox())!;
  await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2, { steps: 2 });
  await expect(tip, `${step}: on hover`).toBeVisible();
  await expect(tip, `${step}: on hover`).toContainText(whole);
  await page.mouse.move(0, 0);
  await page.keyboard.press("Shift");
  await focus.focus();
  await expect(tip, `${step}: on keyboard focus`).toBeVisible();
  await expect(tip, `${step}: on keyboard focus`).toContainText(whole);
}

test("a read-only name in a bar shows one line and …, whole in its tooltip", async ({ page, request }) => {
  const name = spaceless("Name");
  const chat = await chatWith(request, await addCard(request, { name, description: "glass body" }));
  await page.setViewportSize({ width: 800, height: 700 });
  await page.goto(`/#/chats/${chat}`);
  const shown = page.locator(".chat-bar .chat-who > :first-child");
  await expect(shown).toHaveText(name);
  expect(await ending(shown), "the chat bar's name").toBe("… after 1");
  expect(await within(shown, ".chat-bar"), "the chat bar's name").toBe("within");
  await tipShows(page, shown, page.locator(".chat-bar a.chat-link"), name, "the chat bar's name");
});

test("a chat's excerpt in its list shows two lines and …, whole in its tooltip", async ({ page, request }) => {
  const said = spaceless("Said");
  await chatWith(request, await addCard(request, { name: "Excerpt", description: "glass body", first_mes: said }));
  await page.setViewportSize({ width: 800, height: 700 });
  await page.goto("/#/chats");
  const shown = page.locator(".card-row .excerpt").first();
  await expect(shown).toBeVisible();
  expect(await ending(shown), "the excerpt").toBe("… after 2");
  expect(await within(shown, "li"), "the excerpt").toBe("within");
  // The list's excerpt is the server's own cut of the message (cw-ccv4's 300 characters and "…"): the tip shows all of it.
  await tipShows(page, shown, page.locator(".card-row a").first(), `${said.slice(0, 300)}…`, "the excerpt");
});

test("a chat's message is wrapped whole within its bubble", async ({ page, request }) => {
  const said = spaceless("Said");
  const chat = await chatWith(request, await addCard(request, { name: "Bubble", description: "glass body", first_mes: said }));
  await page.setViewportSize({ width: 390, height: 700 });
  await page.goto(`/#/chats/${chat}`);
  const shown = page.locator(".bubble").first();
  await expect(shown).toContainText(said);
  expect(await ending(shown), "the message").toBe("whole");
  expect(await within(shown, ".chat-thread, .chat-scroll"), "the message").toBe("within");
  expect(await shown.evaluate((one) => one.classList.contains("fit")), "the message on the module").toBe(true);
});
