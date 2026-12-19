import type { APIRequestContext, Locator, Page } from "@playwright/test";
import { accentRing, button, chooseView, expect, onTheFill, test, toast } from "../test";
import { ccv4File } from "../card";
import { startFakeProvider } from "../fake-provider";

// A card's page is where it is written: a text, the title, the tags and the creator are edited
// where they stand and saved on leaving, each text a new draft, a prompt the card has no block for too; a text's
// clock lists its drafts, one gone back to being the text again as "Restored", a greeting deleted
// too; a text's AI tools open beside it, under its tools where the Fields panel leaves no room, and show the pretend
// model's change inside it, kept as a draft or undone, and Stop leaves it as it was; a character's talkativeness is a whole percentage, which keeps the card's own more exact value while it
// is not changed; at 600 px the side column is one grey line; the Details view (the view menu's) shows the texts on soft fills,
// each cut to three lines, and is remembered. What the page sends is tested here, as no module
// test reaches web/src/views/character.ts.
//
// One database for the file. Every test makes its own card and looks at that one only. `leave` takes the focus
// out of what is written, as a click elsewhere does, and `saved` waits for what the server then holds.
test.describe.configure({ mode: "serial" });

const DESCRIPTION = "Guinivere is the queen's sworn sword. {{char}} keeps her own counsel.";
const SCENARIO = "The court is at feast. {{user}} has just arrived.";
const EXAMPLE = "<START>\n{{user}}: Is the queen safe?\n{{char}}: While I stand.";
/** The second block of Guinivere's description, under an ID too long for one line of a narrow window. */
const MAIL = "wardrobe.a_coat_of_dark_mail_worn_under_a_grey_cloak_in_every_weather_and_every_season_of_the_year";

/**
 * The card "The Royal Protector": Guinivere, whose description is two blocks
 * and who has three greetings, and who has no system prompt.
 */
function file(title: string, description = DESCRIPTION): Buffer {
  const text = (words: string) => JSON.stringify(words);
  return ccv4File(`
spec = "ccv4:1.0.0"

[meta-info]
title = ${text(title)}
tags = ["knight", "court intrigue"]
creator = "Erin"

[name.guin]
text = "Guinivere"

[description.guin]
text = ${text(description)}

[${MAIL}]
text = "A coat of dark mail."

[personality.guin]
text = "Dry, watchful."

[scenario.court]
text = ${text(SCENARIO)}

[dialogue-example.guin]
text = ${text(EXAMPLE)}

[greeting.one]
text = "You are late, {{user}}."

[greeting.two]
text = "The hall is empty."

[greeting.three]
text = "Draw, then."

[creator-note.guin]
text = "Works best with long replies."

[character.guin]
name-card = "Guinivere"
name-char = "name.guin"
greetings = ["greeting.one", "greeting.two", "greeting.three"]
creator-note = "creator-note.guin"
prompt = ["name.guin", "description.guin", "${MAIL}", "personality.guin", "scenario.court", "dialogue-example.guin", "CHAT-HISTORY"]
`);
}

/** Makes the card, past the page. Returns its id. */
async function make(request: APIRequestContext, title: string, description?: string): Promise<number> {
  const response = await request.post("/api/cards", { data: file(title, description) });
  expect(response.status(), await response.text()).toBe(201);
  return (await response.json()).card_id;
}

/** A card's texts as written, past the page. */
interface Text {
  reference: string | null;
  text: string;
}
interface Form {
  version: number;
  title: string;
  tags: string[];
  creator: string;
  characters: {
    label: string;
    name: string;
    greetings: Text[];
    personality: Text[];
    scenario: Text[];
    system_prompt: Text[];
    talkativeness: number;
    creator_notes: string;
  }[];
}
const form = async (request: APIRequestContext, card: number): Promise<Form> => (await request.get(`/api/cards/${card}/edit`)).json();

/** Waits until the server holds what `read` reads of the card as `value`. */
const saved = <T>(request: APIRequestContext, card: number, read: (form: Form) => T, value: T) =>
  expect.poll(async () => read(await form(request, card))).toEqual(value);

const field = (page: Page, name: string) => page.getByRole("textbox", { name, exact: true });
/** A text of the card on its page, by its name. */
const part = (page: Page, name: string) => page.locator(".reading section.tb", { has: page.getByRole("heading", { name, exact: true }) });
/** What a text shows while not written in. */
const shows = (page: Page, name: string) => part(page, name).locator(".tb-body");
/** A text's box: its words as written. */
const box = (page: Page, name: string) => part(page, name).locator(".tb-body textarea");
/** The card's tags in the side column, each a box of its own. */
const tags = (page: Page) => page.locator(".side .tag-item textarea").evaluateAll((all) => all.map((one) => (one as HTMLTextAreaElement).value));
/** The line under the title naming the character in the chat, where the name differs from the title. */
const nameLine = (page: Page) => page.locator(".name-line");
/** Where the page's parts stand, to the pixel: the title, the summary, the side column's lines, every text and its words. */
const layout = (page: Page) =>
  page.locator(".hero h1, .hero-sum, .side p, .reading > section, .reading .tb-body > *").evaluateAll((all) =>
    all.map((one) => {
      const at = one.getBoundingClientRect();
      return [at.x, at.y, at.width, at.height].map(Math.round).join(",");
    }),
  );
/** The layout once the boxes have grown to their words: two reads a moment apart agree. */
async function settled(page: Page): Promise<string[]> {
  let was = await layout(page);
  await expect.poll(async () => { await page.waitForTimeout(250); const now = await layout(page); const same = JSON.stringify(was) === JSON.stringify(now); was = now; return same; }).toBe(true);
  return was;
}
/** How many of the page's parts scroll, the window among them. */
const scrolled = (page: Page) =>
  page.evaluate(() => [document.scrollingElement!, ...document.querySelectorAll("body *")].filter((one) => one.scrollHeight > one.clientHeight + 1 && (one === document.scrollingElement || /auto|scroll/.test(getComputedStyle(one).overflowY))).length);
/** Takes the focus out of what is written in place, which saves it. */
const leave = (written: Locator) => written.evaluate((node) => (node as HTMLElement).blur());

/** Opens the card's page and waits for its texts. */
async function open(page: Page, card: number): Promise<void> {
  await page.goto(`/#/library/${card}`);
  await expect(part(page, "Personality")).toBeVisible();
}

test("a text, the title, the tags and the lines under About are written where they stand and saved on leaving", async ({ page, request }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  const card = await make(request, "Protector: written");
  await open(page, card);
  await expect(field(page, "Title")).toHaveValue("Protector: written");
  expect(await tags(page)).toEqual(["knight", "court intrigue"]);
  await expect(nameLine(page)).toHaveText("Name in the chat: Guinivere");
  await expect(field(page, "Creator")).toHaveValue("Erin");
  await expect(page.locator(".side .facts p").first()).toHaveText(/^[\d,]+ tokens$/);
  // No Edit and no clock in the head: the card menu has the rest.
  await expect(button(page, "Edit")).toHaveCount(0);
  await expect(page.locator(".hero-acts").getByRole("button", { name: "Character menu" })).toBeVisible();

  // A text is its Markdown as written, in a box, without a click.
  await expect(box(page, "Personality")).toHaveValue("Dry, watchful.");
  let saves = 0;
  page.on("request", (sent) => (saves += Number(sent.method() === "PUT" && !sent.url().includes("/api/unsaved/"))));
  const personality = field(page, "Personality");
  await personality.click();
  await expect(personality).toBeFocused();
  // Left as it was, it is saved as nothing.
  await leave(personality);
  await personality.fill("**Dry.**\nWatchful.");
  await leave(personality);
  await expect(personality).toHaveValue("**Dry.**\nWatchful.");
  await saved(request, card, (edit) => edit.characters[0].personality[0].text, "**Dry.**\nWatchful.");
  expect(saves).toBe(1);

  // A text of two blocks is two texts, told apart by their blocks; macros are shown as written.
  await expect(box(page, "Description · description.guin")).toHaveValue(DESCRIPTION);
  await expect(box(page, `Description · ${MAIL}`)).toHaveValue("A coat of dark mail.");

  // The title, the tags, the creator and the character's name, each where it stands.
  await field(page, "Title").fill("Protector, written");
  await field(page, "Title").press("Enter");
  await expect(page.locator(".crumbs")).toHaveText("Characters/Protector, written");
  await expect(field(page, "Tag").nth(1)).toHaveValue("court intrigue");
  await field(page, "Tag").nth(1).fill("feast , ,slow burn");
  await field(page, "Tag").nth(1).press("Enter");
  await field(page, "Creator").fill("");
  await leave(field(page, "Creator"));
  await field(page, "Name in the chat").fill("Guin");
  await field(page, "Name in the chat").press("Enter");
  await saved(request, card, (edit) => [edit.title, edit.tags, edit.creator, edit.characters[0].name], ["Protector, written", ["knight", "feast", "slow burn"], "", "Guin"]);
  // Escape leaves a line, which keeps what was written.
  await field(page, "Title").fill("Something else");
  await field(page, "Title").press("Escape");
  await expect(page.locator(".crumbs")).toHaveText("Characters/Something else");
  // The page shows the card as saved, edited today.
  await expect.poll(() => tags(page)).toEqual(["knight", "feast", "slow burn"]);
  await expect(nameLine(page)).toHaveText("Name in the chat: Guin");
  await expect(field(page, "Creator")).toHaveAttribute("placeholder", "Add creator");
  // Each fact on a line of its own, the day without the dot, neither line broken in the 170 px column.
  await expect(page.locator(".side .facts p")).toHaveText([/^[\d,]+ tokens$/, /^edited .+$/]);
  expect(await page.locator(".side .facts p").evaluateAll((all) => all.map((one) => Math.round(one.getBoundingClientRect().height / parseFloat(getComputedStyle(one).lineHeight))))).toEqual([1, 1]);
  // A fact is `unbroken` (text-fit.ts: nowrap, never cut), so a day 1 px past the column is not cut: nothing up to .cols clips it.
  expect(await page.locator(".side .facts p").evaluateAll((all) => all.map((one) => {
    const clipped: string[] = [];
    for (let up = one.parentElement; up && !up.classList.contains("cols"); up = up.parentElement) if (getComputedStyle(up).overflowX !== "visible") clipped.push(up.className);
    return [getComputedStyle(one).whiteSpace, clipped.length];
  }))).toEqual([["nowrap", 0], ["nowrap", 0]]);

  // The old editor's address opens the page.
  await page.goto(`/#/library/${card}/edit/1`);
  await expect(box(page, "Scenario")).toHaveValue(SCENARIO);
  // A text the character has no block for is empty, and asks for its words; it has nothing for the AI tools.
  await expect(box(page, "Instructions for the AI")).toHaveAttribute("placeholder", "Empty · instructions the AI follows in every chat");
  await expect(button(page, "AI tools for Instructions for the AI")).toBeDisabled();
  // Written, it is a prompt of the card.
  await field(page, "Instructions for the AI").fill("Keep to the court's voice.");
  await leave(field(page, "Instructions for the AI"));
  await saved(request, card, (edit) => edit.characters[0].system_prompt.map((one) => one.text), ["Keep to the court's voice."]);
});

test("a click into a text, the title, the summary, the name or the creator leaves the page where it was", async ({ page, request }) => {
  await page.setViewportSize({ width: 1440, height: 2600 });
  // The summary is the model's, so the card is described by the stand-in: its three calls, classify, write, needs.
  const api = await startFakeProvider();
  try {
    expect((await request.put("/api/provider", { data: { base_url: api.url, model: "small-1" } })).status()).toBe(200);
    expect((await request.patch("/api/settings", { data: { describe_imported: true } })).ok()).toBe(true);
    api.next([JSON.stringify({ verdict: "classified", characters: [{ name: "Guinivere", gender: "female", age: "adult" }], pairing: "unspecified", engine: "comfort", multi_mode: false, per_greeting: [], frame: "court", frame_display: "court", rating: "sfw", content_flags: [], archetype: ["knight"] })]);
    api.next([JSON.stringify({ title: "The Royal Protector", logline: "A knight at court.", summary: "A knight who keeps the queen." })]);
    api.next([JSON.stringify({ verdict: "classified", needs: [] })]);
    await run(request, page);
  } finally {
    // The setting is the file's: left on, every later test's card would be described, its summary arriving late.
    expect((await request.patch("/api/settings", { data: { describe_imported: false } })).ok()).toBe(true);
    await api.close();
  }
});

async function run(request: APIRequestContext, page: Page) {
  const card = await make(request, "Protector: still");
  await expect.poll(async () => JSON.stringify((await (await request.get(`/api/cards/${card}`)).json()).summary ?? null)).toContain("keeps the queen");
  await open(page, card);
  await expect(page.locator(".hero-sum")).toBeVisible();
  // The boxes have grown to their words: two reads a moment apart agree.
  const before = await settled(page);
  const places: [string, Locator][] = [
    ["Personality", shows(page, "Personality")],
    ["First message", shows(page, "First message")],
    ["Title", field(page, "Title")],
    ["One-line summary for the library", field(page, "One-line summary for the library")],
    ["Name in the chat", field(page, "Name in the chat")],
    ["Creator", field(page, "Creator")],
  ];
  for (const [name, at] of places) {
    await at.click();
    await expect(field(page, name)).toBeFocused();
    expect.soft(await layout(page), name).toEqual(before);
    await leave(field(page, name));
  }
}

test("a text is a box holding its words as written, growing with them", async ({ page, request }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  const card = await make(request, "Protector: box");
  await open(page, card);
  // Its Markdown and macros as written, without a click.
  await expect(field(page, "Description · description.guin")).toHaveValue(DESCRIPTION);
  const box = field(page, "Personality");
  const one = (await box.boundingBox())!.height;
  await box.fill("**Dry.**\n\nWatchful.\n\nExact.\n\nSlow to trust.\n\nQuick to act.");
  expect((await box.boundingBox())!.height).toBeGreaterThan(one * 4);
  // Nothing of it is scrolled out of sight: the page scrolls as one.
  expect(await box.evaluate((node) => node.scrollHeight - node.clientHeight)).toBeLessThanOrEqual(1);
});

test("a text's AI tools and earlier versions open over the page, moving nothing", async ({ page, request }) => {
  const provider = await request.put("/api/provider", { data: { base_url: "https://pretend.cardwave.invalid/v1", model: "pretend-chat", api_key: "sk-cardwave-fake-0000" } });
  expect(provider.status(), await provider.text()).toBe(200);
  const card = await make(request, "Protector: over");
  const edit = await form(request, card);
  edit.characters[0].creator_notes = "Made for the feast.";
  // Long enough to fill its lines to the edge: a text narrowed by an open menu would wrap anew.
  edit.characters[0].personality[0].text = "Watchful, exact and slow to trust, quick to act once she has chosen, and dry about it. ".repeat(6).trim();
  expect((await request.put(`/api/cards/${card}/edit`, { data: edit })).status()).toBe(200);
  // As tall as the page, so nothing scrolls before; the last text's menu has no room under it. Above 960 px the page
  // scrolls in `.card-screen`, with the Fields panel (app/card.css).
  await page.setViewportSize({ width: 1440, height: 900 });
  await open(page, card);
  await page.setViewportSize({ width: 1440, height: await page.evaluate(() => {
      const screen = document.querySelector(".card-screen")!;
      return innerHeight + screen.scrollHeight - screen.clientHeight + 8;
    }),
  });
  await expect.poll(() => scrolled(page)).toBe(0);
  for (const [text, tool] of [["Personality", "AI tools for Personality"], ["Personality", "Earlier versions of Personality"], ["Creator notes", "AI tools for Creator notes"]]) {
    const before = await settled(page);
    await part(page, text).hover();
    await button(page, tool).click();
    await expect(page.getByRole("menu", { name: tool })).toBeVisible();
    expect(await layout(page), tool).toEqual(before);
    expect(await scrolled(page), tool).toBe(0);
    await page.keyboard.press("Escape");
  }
});

test("a text's AI tools and its earlier versions close each other: one opened by pointer or Enter closes the other", async ({ page, request }) => {
  const provider = await request.put("/api/provider", { data: { base_url: "https://pretend.cardwave.invalid/v1", model: "pretend-chat", api_key: "sk-cardwave-fake-0000" } });
  expect(provider.status(), await provider.text()).toBe(200);
  await page.setViewportSize({ width: 1440, height: 900 });
  const card = await make(request, "Protector: siblings");
  await open(page, card);
  await shows(page, "Personality").click();
  await field(page, "Personality").fill("Dry, watchful, exact.");
  await leave(field(page, "Personality"));
  await saved(request, card, (edit) => edit.characters[0].personality[0].text, "Dry, watchful, exact.");
  const ai = button(page, "AI tools for Personality");
  const clock = button(page, "Earlier versions of Personality");
  const tools = page.getByRole("menu", { name: "AI tools for Personality" });
  const versions = page.getByRole("menu", { name: "Earlier versions of Personality" });
  await part(page, "Personality").hover();
  // The AI menu at its typed line: the clock closes it and opens the versions.
  await ai.click();
  await tools.getByRole("menuitem", { name: "Ask for a change…" }).click();
  await clock.click();
  await expect(tools).toHaveCount(0);
  await expect(versions).toBeVisible();
  // A version shown against the text: AI tools close the list, the text as it is, and open their menu.
  await versions.getByRole("menuitem").nth(1).click();
  await expect(shows(page, "Personality").locator("del")).toHaveText("watchful, exact.");
  await ai.click();
  await expect(versions).toHaveCount(0);
  await expect(tools).toBeVisible();
  await expect(box(page, "Personality")).toHaveValue("Dry, watchful, exact.");
  // By Enter, each way.
  await clock.focus();
  await page.keyboard.press("Enter");
  await expect(tools).toHaveCount(0);
  await expect(versions).toBeVisible();
  await ai.focus();
  await page.keyboard.press("Enter");
  await expect(versions).toHaveCount(0);
  await expect(tools).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(tools).toHaveCount(0);
});

test("a text's two lists close by the app's shared rule: a press on its name, its head's space, the text or a line of the Fields panel closes them, the list, its button and the version's foot do not", async ({ page, request }) => {
  const provider = await request.put("/api/provider", { data: { base_url: "https://pretend.cardwave.invalid/v1", model: "pretend-chat", api_key: "sk-cardwave-fake-0000" } });
  expect(provider.status(), await provider.text()).toBe(200);
  await page.setViewportSize({ width: 1440, height: 900 });
  const card = await make(request, "Protector: pressed beside");
  await open(page, card);
  await shows(page, "Personality").click();
  await field(page, "Personality").fill("Dry, watchful, exact.");
  await leave(field(page, "Personality"));
  await saved(request, card, (edit) => edit.characters[0].personality[0].text, "Dry, watchful, exact.");
  const text = part(page, "Personality");
  const head = text.locator(".tb-head");
  const ai = button(page, "AI tools for Personality");
  const clock = button(page, "Earlier versions of Personality");
  const tools = page.getByRole("menu", { name: "AI tools for Personality" });
  const versions = page.getByRole("menu", { name: "Earlier versions of Personality" });
  // The head's space: just before its tools, right of the name.
  const space = async () => {
    const [whole, rest] = [(await head.boundingBox())!, (await text.locator(".tb-tools").boundingBox())!];
    return { x: rest.x - whole.x - 4, y: whole.height / 2 };
  };
  const presses: [string, () => Promise<void>][] = [
    ["name", () => text.locator(".tb-name").click()],
    ["head's space", async () => head.click({ position: await space() })],
    ["text", () => shows(page, "Personality").click()],
    ["Fields panel", () => page.getByRole("complementary", { name: "Fields" }).getByRole("button", { name: /^Personality/ }).click()],
  ];
  for (const [opener, list] of [[ai, tools], [clock, versions]] as const) {
    for (const [where, press] of presses) {
      await text.hover();
      await opener.click();
      await expect(list, where).toBeVisible();
      await press();
      await expect(list, where).toHaveCount(0);
      await page.keyboard.press("Escape");
    }
  }
  // A press in the typed line keeps the AI menu open.
  await text.hover();
  await ai.click();
  await tools.getByRole("menuitem", { name: "Ask for a change…" }).click();
  await tools.getByRole("textbox").click();
  await expect(tools).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(tools).toHaveCount(0);
  // A version shown: Cancel and "Restore this version" by pointer, the list open, do what they say.
  await text.hover();
  await clock.click();
  await versions.getByRole("menuitem").nth(1).click();
  await text.getByRole("button", { name: "Cancel", exact: true }).click();
  await expect(versions).toHaveCount(0);
  await expect(box(page, "Personality")).toHaveValue("Dry, watchful, exact.");
  // A press on the text with a version shown brings back the text as it is.
  await text.hover();
  await clock.click();
  await versions.getByRole("menuitem").nth(1).click();
  await expect(shows(page, "Personality").locator("del")).toHaveText("watchful, exact.");
  await shows(page, "Personality").click();
  await expect(versions).toHaveCount(0);
  await expect(box(page, "Personality")).toHaveValue("Dry, watchful, exact.");
  await page.keyboard.press("Escape");
  await text.hover();
  await clock.click();
  await versions.getByRole("menuitem").nth(1).click();
  await text.getByRole("button", { name: "Restore this version" }).click();
  await expect(versions).toHaveCount(0);
  await expect(box(page, "Personality")).toHaveValue("Dry, watchful.");
  await saved(request, card, (edit) => edit.characters[0].personality[0].text, "Dry, watchful.");
});

test("a text's clock lists its drafts, and one gone back to is the text again, a deleted greeting too", async ({ page, request }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  const card = await make(request, "Protector: drafts");
  await open(page, card);
  await shows(page, "Personality").click();
  await field(page, "Personality").fill("Dry, watchful, exact.");
  await leave(field(page, "Personality"));
  await saved(request, card, (edit) => edit.characters[0].personality[0].text, "Dry, watchful, exact.");

  const clock = button(page, "Earlier versions of Personality");
  const list = page.getByRole("menu", { name: "Earlier versions of Personality" });
  await part(page, "Personality").hover();
  await clock.click();
  await expect(list.locator(".l1")).toHaveText(["Now", "Imported"]);
  await expect(list.locator(".sub").first()).toHaveText(/^Edited by you · /);
  // A draft pressed shows against the text: what would come back, and what would go.
  await list.getByRole("menuitem").nth(1).click();
  await expect(shows(page, "Personality").locator("del")).toHaveText("watchful, exact.");
  await expect(shows(page, "Personality").locator("ins")).toHaveText("watchful.");
  await expect(part(page, "Personality").locator(".tb-foot .meta")).toHaveText(/^Version of /);
  // Escape shows the text as it is.
  await page.keyboard.press("Escape");
  await expect(list).toHaveCount(0);
  await expect(box(page, "Personality")).toHaveValue("Dry, watchful, exact.");
  await expect(clock).toBeFocused();

  await clock.click();
  await list.getByRole("menuitem").nth(1).click();
  await button(page, "Restore this version").click();
  await expect(box(page, "Personality")).toHaveValue("Dry, watchful.");
  await saved(request, card, (edit) => edit.characters[0].personality[0].text, "Dry, watchful.");
  await clock.click();
  await expect(list.locator(".l1")).toHaveText(["Now", "Edited by you", "Imported"]);
  await expect(list.locator(".sub").first()).toHaveText(/^Restored · /);
  await page.keyboard.press("Escape");

  // A greeting deleted comes back from any greeting's clock.
  const first = part(page, "First message");
  await expect(first.locator(".count")).toHaveText("1 / 3");
  await button(page, "Next first message").click();
  await expect(first.locator(".count")).toHaveText("2 / 3");
  await first.hover();
  await button(page, "Delete this first message").click();
  await expect(toast(page)).toHaveText(/^First message deleted\./);
  // The greeting after it takes its place.
  await expect(first.locator(".count")).toHaveText("2 / 2");
  await expect(box(page, "First message")).toHaveValue("Draw, then.");
  await saved(request, card, (edit) => edit.characters[0].greetings.map((one) => one.text), ["You are late, {{user}}.", "Draw, then."]);
  await first.hover();
  await button(page, "Earlier versions of First message").click();
  const greetings = page.getByRole("menu", { name: "Earlier versions of First message" });
  await greetings.getByRole("menuitem", { name: /^Deleted first message/ }).click();
  await expect(first.locator("ins")).toHaveText("The hall is empty.");
  await button(page, "Restore this version").click();
  await expect(first.locator(".count")).toHaveText("3 / 3");
  await expect(box(page, "First message")).toHaveValue("The hall is empty.");
  await saved(request, card, (edit) => edit.characters[0].greetings.length, 3);

  // "+" adds a greeting, written at once and saved on leaving.
  await button(page, "Add a first message").click();
  await expect(field(page, "First message")).toBeFocused();
  await field(page, "First message").fill("Hail.");
  await leave(field(page, "First message"));
  await expect(first.locator(".count")).toHaveText("4 / 4");
  await saved(request, card, (edit) => edit.characters[0].greetings.map((one) => one.text).at(-1), "Hail.");
});

test("a character's talkativeness is a whole percentage in a plain box, kept as exact as the card has it until changed", async ({ page, request }) => {
  const card = await make(request, "Protector: talkative");
  await open(page, card);
  const talk = () => field(page, "Talkativeness, in percent, from 0 to 100");
  const said = () => part(page, "Talkativeness");
  // A card that says nothing has 50, as it counts; it is the character's last text, with what it does.
  await expect(talk()).toHaveValue("50");
  // (toHaveText reads textContent: the field's aria-hidden cut copy "50" is in it, unseen by a screen reader.)
  await expect(said()).toHaveText(/^Talkativeness\s*(50)?\s*% · how readily the character replies in a chat of several where a random one replies$/);
  // One more exact than a whole percentage.
  const edit = await form(request, card);
  edit.characters[0].talkativeness = 0.333;
  expect((await request.put(`/api/cards/${card}/edit`, { data: edit })).status()).toBe(200);
  await page.reload();
  await expect(part(page, "Personality")).toBeVisible();
  await expect(talk()).toHaveValue("33");
  let saves = 0;
  page.on("request", (sent) => (saves += Number(sent.method() === "PUT" && !sent.url().includes("/api/unsaved/"))));
  // A number that is no whole one from 0 to 100 is not saved, and the box shows what it was.
  for (const wrong of ["101", "-1", "12.5", ""]) {
    await talk().fill(wrong);
    await talk().press("Enter");
    await expect(talk()).toHaveValue("33");
  }
  // Typed back to what it shows, it is what the card had: no change.
  await talk().fill("33");
  await talk().press("Enter");
  expect(saves).toBe(0);
  await talk().fill("0");
  await talk().press("Enter");
  await saved(request, card, (edit) => edit.characters.map((one) => one.talkativeness), [0]);
});

test("an emptied title shows the kept text again", async ({ page, request }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  const card = await make(request, "Protector: emptied");
  await open(page, card);
  const title = field(page, "Title");
  await title.fill("");
  await leave(title);
  await expect(title).toHaveValue("Protector: emptied");
  // A box's height as it grows and shrinks: 10-text-fit.spec.ts.
});

test("at 400 px a plain box keeps its larger size, its copy has the same font and a fitted one never passes its line", async ({ page, request }) => {
  await page.setViewportSize({ width: 400, height: 900 });
  const card = await make(request, "Protector: phone " + "long ".repeat(30));
  await open(page, card);
  const title = field(page, "Title");
  await expect(title).toBeVisible();
  const measure = () => title.evaluate((node) => {
    const fit = node.parentElement!;
    return { input: parseFloat(getComputedStyle(node).fontSize), copy: parseFloat(getComputedStyle(fit, "::after").fontSize), wide: fit.getBoundingClientRect().right, line: fit.parentElement!.getBoundingClientRect().right };
  });
  await expect.poll(async () => (await measure()).input).toBeGreaterThan(16);
  const sizes = await measure();
  expect(sizes.copy).toBe(sizes.input);
  expect(sizes.wide).toBeLessThanOrEqual(sizes.line + 1);
});

test("the name in the chat shows under the title only where it differs from the title, in both views", async ({ page, request }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  const card = await make(request, "Guinivere");
  await open(page, card);
  await expect(nameLine(page)).toHaveCount(0);
  // The name is written among the texts.
  await field(page, "Name in the chat").fill("Guin");
  await field(page, "Name in the chat").press("Enter");
  await expect(nameLine(page)).toHaveText("Name in the chat: Guin");
  await chooseView(page, "Details");
  await expect(nameLine(page)).toHaveText("Name in the chat: Guin");
  await field(page, "Name in the chat").fill("Guinivere");
  await field(page, "Name in the chat").press("Enter");
  await expect(nameLine(page)).toHaveCount(0);
  await chooseView(page, "Showcase");
});

test("a long creator without spaces stays in its column, cut after two lines until clicked, in both views", async ({ page, request }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  const card = await make(request, "Protector: long creator");
  const edit = await form(request, card);
  edit.creator = `https://example.invalid/${"a-very-long-path-without-any-space".repeat(12)}`;
  expect((await request.put(`/api/cards/${card}/edit`, { data: edit })).status()).toBe(200);
  for (const [view, column] of [["Showcase", ".side"], ["Details", ".cdv-info"]] as const) {
    await page.goto(`/#/library/${card}`);
    await chooseView(page, view);
    // The view's pick draws the page a moment later (character.ts `choose`, through `after`): the box is the one in the chosen view's column, which is not there before.
    const creator = page.locator(column).getByRole("textbox", { name: "Creator", exact: true });
    await expect(creator, view).toHaveValue(edit.creator);
    const within = () => page.evaluate(([box, col]) => {
      const a = document.querySelector(`${col} ${box}`)?.getBoundingClientRect();
      const b = document.querySelector(col)?.getBoundingClientRect();
      return !!a && !!b && a.left >= b.left - 1 && a.right <= b.right + 1;
    }, [".creator", column]);
    await expect.poll(within, view).toBe(true);
    // Two lines and "…" until clicked (its copy shown, clamped to two lines, text-fit.ts); clicked, it shows whole, to read and edit.
    const copy = page.locator(column).locator(".creator .fit-copy");
    await expect(copy, view).toBeVisible();
    expect(await copy.evaluate((node) => [getComputedStyle(node).webkitLineClamp, node.scrollHeight > node.clientHeight + 1]), view).toEqual(["2", true]);
    const lines = await creator.evaluate((node) => node.clientHeight / parseFloat(getComputedStyle(node).lineHeight));
    expect(Math.round(lines), view).toBe(2);
    await creator.click();
    await expect(copy, view).toBeHidden();
    await expect.poll(() => creator.evaluate((node) => node.scrollHeight - node.clientHeight), view).toBeLessThanOrEqual(1);
    await expect.poll(within, view).toBe(true);
    await leave(creator);
  }
  await chooseView(page, "Showcase");
});

test("at 600 px the side column is one grey line under the buttons, and a text's drafts open inside the window", async ({ page, request }) => {
  await page.setViewportSize({ width: 600, height: 900 });
  const card = await make(request, "Protector: narrow");
  await open(page, card);
  await expect(page.locator(".fold-line")).toHaveText(/^by Erin · knight, court intrigue · (edited [^·]+ · )?[\d,]+ tokens$/);
  await expect(page.locator(".side")).toBeHidden();
  await button(page, "Earlier versions of Personality").click();
  const list = page.getByRole("menu", { name: "Earlier versions of Personality" });
  const box = await list.boundingBox();
  expect(box!.x + box!.width).toBeLessThanOrEqual(600);
});

test("a card read anew shows its new values in the elements there, and one in use keeps its own until it is left", async ({ page, request }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  const provider = await request.put("/api/provider", { data: { base_url: "https://pretend.cardwave.invalid/v1", model: "pretend-chat", api_key: "sk-cardwave-fake-0000" } });
  expect(provider.status(), await provider.text()).toBe(200);
  const card = await make(request, "Protector: reread");
  await open(page, card);
  const title = field(page, "Title");
  await title.focus();
  // What the user may click or is in: each stays the same element while the card is read anew.
  const handles = await Promise.all([title, field(page, "Creator"), box(page, "Personality"), page.locator(".hero-acts > button").first(), button(page, "Favourite"), page.locator(".side .tag-item textarea").first()].map((one) => one.elementHandle()));
  // Another window changes two texts, the title and the creator: the page reads it anew (a card event).
  const edit = await form(request, card);
  edit.title = "Protector: renamed elsewhere";
  edit.creator = "Morgan";
  edit.characters[0].personality[0].text = "Changed in another window.";
  edit.characters[0].scenario[0].text = "Changed there too.";
  expect((await request.put(`/api/cards/${card}/edit`, { data: edit })).status()).toBe(200);
  await expect(box(page, "Personality")).toHaveValue("Changed in another window.");
  await expect(box(page, "Scenario")).toHaveValue("Changed there too.");
  await expect(field(page, "Creator")).toHaveValue("Morgan");
  // The title, in use, keeps what it showed; left untouched, it saves nothing and shows the other window's.
  await expect(title).toBeFocused();
  await expect(title).toHaveValue("Protector: reread");
  expect(await Promise.all(handles.map((one) => one!.evaluate((node) => node.isConnected)))).toEqual([true, true, true, true, true, true]);
  await leave(title);
  await expect(title).toHaveValue("Protector: renamed elsewhere");
  await page.waitForTimeout(500);
  expect((await form(request, card)).title).toBe("Protector: renamed elsewhere");
  // An open menu (a text's AI tools, the whole card's, the card menu) stays open, its items the same, when the card is read anew.
  await part(page, "Personality").hover();
  for (const [label, menu] of [["AI tools for Personality", page.getByRole("menu", { name: "AI tools for Personality" })], ["AI tools for the character", page.locator(".hero-acts [role=menu]").first()], ["Character menu", page.locator(".hero-acts [role=menu]").last()]] as const) {
    await button(page, label).click();
    const items = menu.getByRole("menuitem");
    await expect(items.first()).toBeVisible();
    const same = await items.first().elementHandle();
    const changed = await form(request, card);
    changed.characters[0].creator_notes = `Changed under ${label}.`;
    expect((await request.put(`/api/cards/${card}/edit`, { data: changed })).status()).toBe(200);
    await page.waitForTimeout(700);
    expect(await same!.evaluate((node) => node.isConnected), label).toBe(true);
    await expect(items.first(), label).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(items.first()).toBeHidden();
  }
  // Closed, the text shows what was read meanwhile.
  await expect(box(page, "Creator notes")).toHaveValue("Changed under Character menu.");
});

test("a card whose shape changed elsewhere is drawn anew once the field in use is left, the focus where it went", async ({ page, request }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  const card = await make(request, "Protector: new shape");
  await open(page, card);
  const title = field(page, "Title");
  await title.focus();
  // Another window adds a greeting, and a creator, which shows as the card is read anew.
  const edit = await form(request, card);
  edit.characters[0].greetings.push({ reference: null, text: "A fourth greeting." });
  edit.creator = "Morgan";
  expect((await request.put(`/api/cards/${card}/edit`, { data: edit })).status()).toBe(200);
  await expect(field(page, "Creator")).toHaveValue("Morgan");
  // The page is not drawn anew while the title is in use.
  await expect(page.locator(".count")).toHaveText("1 / 3");
  await expect(title).toBeFocused();
  // Tab to the star: the page is drawn anew with the new greeting, the star keeping the focus.
  await page.keyboard.press("Tab");
  await expect(page.locator(".count")).toHaveText("1 / 4");
  await expect(button(page, "Favourite")).toBeFocused();
});

test("a text the background model works on is not drawn away, nor its Stop button, when the card is read anew meanwhile", async ({ page, request }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  const provider = await request.put("/api/provider", { data: { base_url: "https://pretend.cardwave.invalid/v1", model: "pretend-chat", api_key: "sk-cardwave-fake-0000" } });
  expect(provider.status(), await provider.text()).toBe(200);
  const card = await make(request, "Protector: reread while working");
  await open(page, card);
  let release = () => {};
  const held = new Promise<void>((done) => (release = done));
  await page.route("**/api/rewrite", async (route) => {
    await held;
    await route.fallback();
  });
  await part(page, "Personality").hover();
  await button(page, "AI tools for Personality").click();
  await page.getByRole("menu", { name: "AI tools for Personality" }).getByRole("menuitem", { name: "Improve the writing" }).click();
  const foot = part(page, "Personality").locator(".tb-foot");
  await expect(foot.locator(".meta")).toHaveText("Improving the writing…");
  const stop = button(page, "Stop");
  const same = await stop.elementHandle();
  // Another window changes the card: the page reads it anew (a card event) and leaves the working text as it is.
  const edit = await form(request, card);
  edit.characters[0].talkativeness = 0.4;
  expect((await request.put(`/api/cards/${card}/edit`, { data: edit })).status()).toBe(200);
  await page.waitForTimeout(700);
  expect(await same!.evaluate((node) => node.isConnected)).toBe(true);
  await stop.click();
  await expect(foot).toBeHidden();
  release();
  await page.unroute("**/api/rewrite");
});

test("a text's AI tools show the background model's change inside it, kept or undone, and a kept one is a draft", async ({ page, request }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  const provider = await request.put("/api/provider", { data: { base_url: "https://pretend.cardwave.invalid/v1", model: "pretend-chat", api_key: "sk-cardwave-fake-0000" } });
  expect(provider.status(), await provider.text()).toBe(200);
  const card = await make(request, "Protector: AI tools");
  await open(page, card);
  const personality = part(page, "Personality");
  const tools = button(page, "AI tools for Personality");
  const menu = page.getByRole("menu", { name: "AI tools for Personality" });
  const foot = personality.locator(".tb-foot");
  // With the Fields panel open no room is left beside the text: the menu opens under its tools from its right edge.
  await personality.hover();
  await tools.click();
  await expect(menu.getByRole("menuitem")).toHaveText(["Improve the writing", "Fix grammar and spelling", "Make it shorter", "Make it longer", "Translate…", "Ask for a change…"]);
  const [under, block, toolsBox] = [await menu.boundingBox(), await personality.boundingBox(), await tools.boundingBox()];
  expect(under!.x + under!.width).toBeCloseTo(block!.x + block!.width, 0);
  expect(under!.y).toBeGreaterThanOrEqual(toolsBox!.y + toolsBox!.height);
  await page.keyboard.press("Escape");
  await expect(menu).toHaveCount(0);
  await button(page, "Hide fields").click();
  await personality.hover();
  await tools.click();
  // The panel closed, the menu stands beside the text, covering none of it, and ends at the page's right margin, where its rule ends.
  const [menuBox, textBox, rule] = [await menu.boundingBox(), await shows(page, "Personality").boundingBox(), await page.locator("header.pbar").boundingBox()];
  expect(menuBox!.x).toBeGreaterThanOrEqual(textBox!.x + textBox!.width);
  expect(menuBox!.x + menuBox!.width).toBeCloseTo(rule!.x + rule!.width, 0);

  // While the model writes, the text is grey and Stop leaves it as it was.
  let release = () => {};
  const held = new Promise<void>((done) => (release = done));
  await page.route("**/api/rewrite", async (route) => {
    await held;
    await route.fallback();
  });
  await menu.getByRole("menuitem", { name: "Improve the writing" }).click();
  await expect(menu).toHaveCount(0);
  await expect(foot.locator(".meta")).toHaveText("Improving the writing…");
  await expect(personality.locator(".working")).toBeVisible();
  await button(page, "Stop").click();
  await expect(foot).toBeHidden();
  await expect(box(page, "Personality")).toHaveValue("Dry, watchful.");
  release();
  await page.unroute("**/api/rewrite");

  // The change shows inside the text: words taken out struck through, new ones marked. Undo leaves the text.
  await personality.hover();
  await tools.click();
  await menu.getByRole("menuitem", { name: "Make it longer" }).click();
  await expect(shows(page, "Personality").locator("del")).toHaveText("Dry, watchful.");
  await expect(shows(page, "Personality").locator("ins")).toHaveText(/^This is Cardwave's pretend model\./);
  await expect(foot.locator(".meta")).toHaveText("Make it longer · 1 change");
  await button(page, "Undo").click();
  await expect(box(page, "Personality")).toHaveValue("Dry, watchful.");

  // Translate… asks for the language in the menu, sent with Enter; Keep saves the change as a draft.
  await personality.hover();
  await tools.click();
  await menu.getByRole("menuitem", { name: "Translate…" }).click();
  const asked = page.waitForRequest("**/api/rewrite");
  await field(page, "Into which language?").fill("German");
  await field(page, "Into which language?").press("Enter");
  expect((await asked).postDataJSON()).toMatchObject({ tool: "translate", given: "German", what: "Personality", text: "Dry, watchful." });
  await expect(foot.locator(".meta")).toHaveText("Translated into German · 1 change");
  // The kept change shows while it is being saved.
  let saving = () => {};
  const unsaved = new Promise<void>((done) => (saving = done));
  await page.route("**/api/cards/*/edit*", async (route) => {
    if (route.request().method() === "PUT") await unsaved;
    await route.fallback();
  });
  await button(page, "Keep").click();
  await expect(box(page, "Personality")).toHaveValue(/^This is Cardwave's pretend model\./);
  saving();
  await page.unroute("**/api/cards/*/edit*");
  await saved(request, card, (edit) => edit.characters[0].personality[0].text.startsWith("This is Cardwave's pretend model."), true);
  await personality.hover();
  await button(page, "Earlier versions of Personality").click();
  await expect(page.getByRole("menu", { name: "Earlier versions of Personality" }).locator(".sub").first()).toHaveText(/^Translated · /);
});

test("the whole card's AI tools change its texts one after the other, each kept or undone inside it, or all at once", async ({ page, request }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  const provider = await request.put("/api/provider", { data: { base_url: "https://pretend.cardwave.invalid/v1", model: "pretend-chat", api_key: "sk-cardwave-fake-0000" } });
  expect(provider.status(), await provider.text()).toBe(200);
  const card = await make(request, "Protector: the whole card");
  await open(page, card);
  const sparkle = button(page, "AI tools for the character");
  const menu = page.locator(".hero-acts");
  const line = page.locator(".card-ai");
  await sparkle.click();
  await expect(menu.getByRole("menuitem")).toHaveText(["Improve the writing", "Fix grammar and spelling", "Make it shorter", "Make it longer", "Translate…", "Ask for a change…"]);

  // The texts with words are asked of one after the other; those still to come are grey meanwhile.
  const asked: Record<string, unknown>[] = [];
  let release = () => {};
  const held = new Promise<void>((done) => (release = done));
  await page.route("**/api/rewrite", async (route) => {
    asked.push(route.request().postDataJSON());
    if (asked.length === 3) await held;
    await route.fallback();
  });
  await menu.getByRole("menuitem", { name: "Improve the writing" }).click();
  // The pretend model takes about a second a text.
  await expect(line).toHaveText(/^Improving the writing… · 3 of 9 texts\s*Stop$/, { timeout: 10_000 });
  await expect(part(page, "Personality").locator(".working")).toBeVisible();
  await expect(sparkle).toBeDisabled();
  // A change kept while the others are still being made leaves the line as it is, Stop too.
  await part(page, "First message").getByRole("button", { name: "Keep", exact: true }).click();
  await expect(box(page, "First message")).toHaveValue(/^This is Cardwave's pretend model\./);
  await expect(line).toHaveText(/^Improving the writing… · 3 of 9 texts\s*Stop$/);
  release();
  await expect(line).toContainText("8 texts changed by AI", { timeout: 20_000 });
  expect(asked.map((one) => one.what)).toEqual(["First message", "First message", "First message", "Description · description.guin", `Description · ${MAIL}`, "Personality", "Scenario", "Example dialogue", "Creator notes"]);
  expect(asked.every((one) => one.tool === "improve")).toBe(true);
  expect(asked[5].card).toEqual({ name: "Guinivere", description: `${DESCRIPTION}\n\nA coat of dark mail.`, personality: "Dry, watchful.", scenario: SCENARIO });

  // Each change shows inside its text with its own Keep and Undo.
  const personality = part(page, "Personality");
  await expect(shows(page, "Personality").locator("del")).toHaveText("Dry, watchful.");
  await expect(personality.locator(".tb-foot .meta")).toHaveText("Improve the writing · 1 change");
  await personality.getByRole("button", { name: "Undo", exact: true }).click();
  await expect(box(page, "Personality")).toHaveValue("Dry, watchful.");
  await expect(line).toContainText("7 texts changed by AI");

  // The text's own tool asks just as the whole card's did.
  await personality.hover();
  await button(page, "AI tools for Personality").click();
  const alone = page.waitForRequest("**/api/rewrite");
  await page.getByRole("menu", { name: "AI tools for Personality" }).getByRole("menuitem", { name: "Improve the writing" }).click();
  expect((await alone).postDataJSON()).toEqual(asked[5]);
  await personality.getByRole("button", { name: "Undo", exact: true }).click();

  await part(page, "Scenario").getByRole("button", { name: "Keep", exact: true }).click();
  await expect(box(page, "Scenario")).toHaveValue(/^This is Cardwave's pretend model\./);
  await saved(request, card, (edit) => edit.characters[0].scenario[0].text.startsWith("This is Cardwave's pretend model."), true);
  await expect(line).toContainText("6 texts changed by AI");

  // Undo all leaves every other text as it was.
  await button(page, "Undo all").click();
  await expect(line).toBeHidden();
  await expect(box(page, "Creator notes")).toHaveValue("Works best with long replies.");
  await expect(sparkle).toBeEnabled();
  await page.unroute("**/api/rewrite");

  // "Ask for a change…" asks in the line first; Keep all saves every change in one save, the sparkle grey until
  // it is saved, each text's draft named after the tool.
  await sparkle.click();
  await menu.getByRole("menuitem", { name: "Ask for a change…" }).click();
  const kinder = page.waitForRequest("**/api/rewrite");
  await field(page, "What should change?").fill("Make her kinder");
  await field(page, "What should change?").press("Enter");
  expect((await kinder).postDataJSON()).toMatchObject({ tool: "ask", given: "Make her kinder", what: "First message" });
  await expect(line).toContainText("texts changed by AI", { timeout: 20_000 });
  let saving = () => {};
  const unsaved = new Promise<void>((done) => (saving = done));
  await page.route("**/api/cards/*/edit*", async (route) => {
    if (route.request().method() === "PUT") await unsaved;
    await route.fallback();
  });
  await button(page, "Keep all changes").click();
  await expect(line).toBeHidden();
  await expect(sparkle).toBeDisabled();
  saving();
  await expect(sparkle).toBeEnabled();
  await page.unroute("**/api/cards/*/edit*");
  await saved(request, card, (edit) => [edit.characters[0].personality[0].text, edit.characters[0].greetings[2].text].every((text) => text.startsWith("This is Cardwave's pretend model.")), true);
  await expect(box(page, "Personality")).toHaveValue(/^This is Cardwave's pretend model\./);
  await personality.hover();
  await button(page, "Earlier versions of Personality").click();
  await expect(page.getByRole("menu", { name: "Earlier versions of Personality" }).locator(".sub").first()).toHaveText(/^Changed as asked · /);
});

test("the Details view: chosen in the view menu and remembered, its texts are boxes with all their words, written where they stand", async ({ page, request }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  const long = Array.from({ length: 8 }, (_, at) => `Paragraph ${at + 1} of a long description, of the court and the oath she keeps.`).join("\n\n");
  const card = await make(request, "Protector: details", long);
  await open(page, card);
  await chooseView(page, "Details");
  await expect(page.locator(".hero")).toHaveCount(0);
  // The picture and the box at the left (here empty, so hidden); at the right one grey line of facts and the tags as chips.
  await expect(page.locator(".cdv-side .gbox")).toHaveCount(1);
  await expect(field(page, "Name in the chat")).toHaveValue("Guinivere");
  await expect(field(page, "Creator")).toHaveValue("Erin");
  await expect(page.locator(".cdv-facts")).toHaveText(/^(edited [^·]+ · )?[\d,]+ tokens$/);
  await expect(nameLine(page)).toHaveText("Name in the chat: Guinivere");
  await expect(page.locator(".cdv-tags .tag-item textarea")).toHaveCount(2);
  await expect(field(page, "Tag").nth(1)).toHaveValue("court intrigue");
  // Each text a line, its name in the left column; a long one shows three lines until "Show all".
  const line = (name: string) => page.locator(".cdv-texts section.tb", { has: page.getByRole("heading", { name, exact: true }) });
  await expect(line("First message").getByRole("textbox")).toHaveAttribute("placeholder", /^Empty/);
  // No text is cut short: no "Show all", its box as tall as its words.
  const description = line("Description · description.guin");
  await expect(description.getByRole("button", { name: "Show all" })).toHaveCount(0);
  await expect(description.getByRole("textbox")).toHaveValue(long);
  expect(await description.getByRole("textbox").evaluate((node) => node.scrollHeight - node.clientHeight)).toBeLessThanOrEqual(1);
  // A text, the tags and the creator are written where they stand, as in Showcase.
  await field(page, "Personality").fill("Exact.");
  await leave(field(page, "Personality"));
  await saved(request, card, (edit) => edit.characters[0].personality[0].text, "Exact.");
  await field(page, "Tag").nth(1).fill("feast");
  await field(page, "Tag").nth(1).press("Enter");
  await field(page, "Creator").fill("Mara");
  await leave(field(page, "Creator"));
  await saved(request, card, (edit) => [edit.tags, edit.creator], [["knight", "feast"], "Mara"]);
  // Remembered: the page opened again is in Details; Showcase brings the first view back.
  await page.reload();
  await expect(line("Personality")).toBeVisible();
  await chooseView(page, "Showcase");
  await expect(part(page, "Personality")).toBeVisible();
  await expect(page.locator(".cdv")).toHaveCount(0);
});

test("a text stands on the soft fill with no border and no line between the texts, in Showcase and in Details, and one written in has one ring round the fill", async ({ page, request }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  const card = await make(request, "Protector: fill");
  await open(page, card);
  const ring = async (texts: string) => {
    // Texts and the two plain boxes of the character (its name in the chat, its talkativeness) each have the ring once.
    for (const [heading, name] of [["Personality", "Personality"], ["Name in the chat", "Name in the chat"], ["Talkativeness", "Talkativeness, in percent, from 0 to 100"]]) {
      const body = page.locator(`${texts} section.tb`, { has: page.getByRole("heading", { name: heading, exact: true }) }).locator(".tb-body");
      await field(page, name).focus();
      // The ring is the accent, round the fill; the words' own box shows none.
      await expect.poll(() => body.evaluate((node) => getComputedStyle(node).boxShadow), heading).toBe(await accentRing(page));
      expect(await field(page, name).evaluate((node) => getComputedStyle(node).outlineStyle), heading).toBe("none");
      await leave(field(page, name));
      await expect.poll(() => body.evaluate((node) => getComputedStyle(node).boxShadow), heading).toBe("none");
    }
  };
  expect(await onTheFill(page, ".reading")).toEqual({ texts: expect.any(Number), plain: true });
  expect((await onTheFill(page, ".reading")).texts).toBeGreaterThan(4);
  await ring(".reading");
  await chooseView(page, "Details");
  await expect(page.locator(".cdv-texts")).toBeVisible();
  expect(await onTheFill(page, ".cdv-texts")).toEqual({ texts: expect.any(Number), plain: true });
  expect((await onTheFill(page, ".cdv-texts")).texts).toBeGreaterThan(4);
  await ring(".cdv-texts");
});

test("Details' texts keep Showcase's head in a narrow column and the start line 6 px under the fill in a wide one", async ({ page, request }) => {
  const card = await make(request, "Protector: heads");
  await open(page, card);
  await chooseView(page, "Details");
  await expect(page.locator(".cdv-texts")).toBeVisible();
  const seen: string[] = [];
  // 1440 px leaves the column 556 px (stacked texts), 900 px 588 px (a name column of 180 px beside the words).
  for (const width of [1440, 900]) {
    await page.setViewportSize({ width, height: 900 });
    const main = await page.locator(".cdv-main").evaluate((node) => node.getBoundingClientRect().width);
    const boxes = await page.locator(".cdv-texts section.tb").evaluateAll((all) => all.map((tb) => {
      const frame = tb.getBoundingClientRect();
      const body = tb.querySelector(".tb-body")!.getBoundingClientRect();
      const name = tb.querySelector(".tb-name")!.getBoundingClientRect();
      return { body: body.top - frame.top, label: name.top + name.height / 2 - frame.top };
    }));
    expect(boxes.length).toBeGreaterThan(4);
    if (main <= 560) {
      seen.push("narrow");
      for (const one of boxes) {
        expect(Math.abs(one.body - 32), `body ${one.body} under the block's top at ${main} px`).toBeLessThanOrEqual(0.5);
        expect(Math.abs(one.label - 16), `label centre ${one.label} at ${main} px`).toBeLessThanOrEqual(1);
      }
    } else {
      seen.push("wide");
      const start = await page.getByRole("button", { name: "Start a chat with this message" }).locator("..").evaluate((line) => line.getBoundingClientRect().top);
      const fill = await page.locator(".cdv-texts section.tb", { has: page.getByRole("button", { name: "Start a chat with this message" }) }).locator(".tb-body").evaluate((node) => node.getBoundingClientRect().bottom);
      expect(start - fill).toBeCloseTo(6, 0);
    }
  }
  expect(seen).toEqual(["narrow", "wide"]);
});
