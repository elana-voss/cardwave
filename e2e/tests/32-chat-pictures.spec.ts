import type { APIRequestContext, Page } from "@playwright/test";
import { button, expect, goHeard, test, viewLine } from "../test";
import { ccv4File, pictureFile } from "../card";
import { startFakeProvider, type FakeProvider } from "../fake-provider";
import { picture, railChats, SIZES, stopClock, THEMES } from "../pictures";
import { setProvider, setImages } from "../stored";

// Pictures of the chat's screens, each compared with its stored picture, pixel by pixel, at 1440 px in the
// light theme (CLAUDE.md, "Pictures of the screens"): a chat as bubbles with a message's menu open, and with
// the menu of the message field's "+" open, a chat of
// several characters with the menu of who replies open, the window "Add a character", the list of chats
// with a row pointed at, and that list while three are picked. The database is this spec's own: five cards, a persona, a lorebook and four chats.
//
// The pictures are `chat`, `tools`, `plain` (the same chat in Plain), `colours` (with the light set of message
// colours), `view-colours` (the view menu's side menu Chat message colours), `painted`, `group`, `adding`, `chats` and `picking`; one
// test without pictures switches "Pictures beside names" off and measures both layouts. `painted` is a chat with Guinivere whose
// second message is a picture the image model made, a portrait of 832 by 1216 pixels, as SDXL makes one. `solo` is the chat with Guinivere: her greeting, a
// message of the user's and a reply in three versions, the second in view, with a lorebook of the library
// whose entry the reply was given; the replies are written by the stand-in of ../fake-provider.ts. `group` is
// the chat of Isolde, Captain Vale and Odalys.
// `pair` is the chat of Guinivere and Lancelot, in which a character is added. A chat whose screen was made
// before the server's first word came is read and drawn anew at it, with its round pictures: `open` waits for
// that word and what it has read (`goHeard`), as a picture drawn anew while it is taken comes out in two ways
// (../pictures.ts). A character whose card has no art has its round without a picture,
// for which `open` would wait in vain: the chats it opens are of cards with art.

interface One {
  id: string;
  name: string;
  greeting?: string;
}

/** A card file of the title with the characters, each with its name and, where it has one, its greeting. */
function file(title: string, ones: One[], size: [number, number] = [300, 450]): Buffer {
  const text = (words: string) => JSON.stringify(words);
  const blocks = ones.map(
    ({ id, name, greeting }) => `
[name.${id}]
text = ${text(name)}
${greeting ? `\n[greeting.${id}]\ntext = ${text(greeting)}\n` : ""}
[character.${id}]
name-card = ${text(name)}
name-char = "name.${id}"
greetings = [${greeting ? `"greeting.${id}"` : ""}]
prompt = ["name.${id}", "LOREBOOK", "CHAT-HISTORY"]
`,
  );
  return ccv4File(`spec = "ccv4:1.0.0"\n\n[meta-info]\ntitle = ${text(title)}\n${blocks.join("")}`, size);
}

const GUIN: One = {
  id: "guin",
  name: "Guinivere",
  greeting:
    '*The morning sun filtered through the heavy velvet curtains of my chambers, casting pale gold light across the polished marble floors.*\n\n"The castle is quiet," *she murmured,* "too quiet for my liking."',
};
const ISOLDE: One = { id: "isolde", name: "Isolde", greeting: '"Mind the reeds, traveller. The water is deeper than it looks."' };
const VALE: One = { id: "vale", name: "Captain Vale", greeting: '"Another body by the docks. Walk with me."' };
const ODALYS: One = { id: "odalys", name: "Odalys", greeting: "Odalys sets down her lantern." };

let provider: FakeProvider;
/** The chats: with Guinivere, of the three, and of Guinivere and Lancelot. */
let solo = 0;
let group = 0;
let pair = 0;
/** The chat with Guinivere whose second message is a picture. */
let painted = 0;

async function make(request: APIRequestContext): Promise<void> {
  provider = await startFakeProvider();
  const set = await setProvider(request, { base_url: provider.url, model: "picture-model", api_key: "sk-test", sampling: {} });
  expect(set.status(), await set.text()).toBe(200);
  const posted = async (path: string, data: unknown) => {
    const made = await request.post(path, { data });
    expect(made.status(), await made.text()).toBe(201);
    return made.json();
  };
  /** Imports a card and answers its newest version. */
  const card = async (made: Buffer): Promise<{ id: number; version: number }> => {
    const { card_id } = await posted("/api/cards", made);
    const { card } = await (await request.get(`/api/cards/${card_id}`)).json();
    return { id: card_id, version: card.version_id };
  };
  const chat = async (characters: { version_id: number; character: string }[]): Promise<number> => (await posted("/api/chats", { characters })).chat.id;
  /** Has a character write the chat's next reply as told, or its newest again, and waits for its end. */
  const reply = async (to: number, said: string, data: object): Promise<number> => {
    provider.next([said]);
    const made = await request.post(`/api/chats/${to}/generate`, { data });
    expect(made.status(), await made.text()).toBe(202);
    const { id } = await made.json();
    await expect
      .poll(async () => {
        const { messages } = await (await request.get(`/api/chats/${to}`)).json();
        return messages.find((message: { id: number }) => message.id === id)?.complete;
      })
      .toBe(true);
    return id;
  };

  // The user is Wanderer in every chat started from here on.
  const wanderer = await posted("/api/personas", { name: "Wanderer", description: "A traveller." });
  expect((await request.patch(`/api/personas/${wanderer.id}`, { data: { is_default: true } })).status()).toBe(200);

  const protector = await card(file("The Royal Protector", [GUIN]));
  const vale = await card(file("Captain Vale", [VALE]));
  const odalys = await card(file("Odalys", [ODALYS]));
  const isolde = await card(file("Isolde", [{ ...ISOLDE, greeting: '"Mind the reeds, traveller."' }]));
  const court = await card(file("Camlann Court", [{ id: "lancelot", name: "Lancelot" }]));
  const rock = await card(file("Tern Rock", [{ id: "keeper", name: "Tern Rock", greeting: "The lamp is lit on Tern Rock." }], [1, 1]));

  const world = JSON.stringify({ description: "Kingdom of Camlann", entries: { 0: { uid: 0, key: [], comment: "The Council of Twelve", content: "Twelve sit in council.", constant: true } } });
  const { lorebook } = await posted("/api/lorebooks?name=Kingdom%20of%20Camlann.json", Buffer.from(world));

  // The list of chats has the chat written in last first: the two that are pictured come last.
  await chat([{ version_id: rock.version, character: "keeper" }]);
  pair = await chat([
    { version_id: protector.version, character: "guin" },
    { version_id: court.version, character: "lancelot" },
  ]);

  group = await chat([
    { version_id: isolde.version, character: "isolde" },
    { version_id: vale.version, character: "vale" },
    { version_id: odalys.version, character: "odalys" },
  ]);
  const cast: { id: number; name: string }[] = (await (await request.get(`/api/chats/${group}`)).json()).characters;
  const who = (name: string) => cast.find((one) => one.name === name)!.id;
  await posted(`/api/chats/${group}/messages`, { content: "Captain, what do you make of the body by the docks?" });
  const first = await reply(group, '*He crouches by the water’s edge.* "Another one. Same knot on the wrists."', { speaker_id: who("Captain Vale") });
  await reply(group, '"Same knot. Same tide."', { regenerate: true });
  expect((await request.put(`/api/chats/${group}/head`, { data: { message_id: first, follow: true } })).status()).toBe(200);

  // A picture of a portrait's size, made at the chat provider's image API.
  expect((await setImages(request, { model: "picture-image" })).status()).toBe(200);
  provider.paints(pictureFile([832, 1216]));
  painted = await chat([{ version_id: protector.version, character: "guin" }]);
  provider.next(["throne room, morning light, 1 woman"]);
  await posted(`/api/chats/${painted}/picture`, {});
  // Archived, it stays out of the list of chats, whose picture is of four.
  expect((await request.patch(`/api/chats/${painted}`, { data: { archived: true } })).status()).toBe(200);

  solo = await chat([{ version_id: protector.version, character: "guin" }]);
  expect((await request.post(`/api/chats/${solo}/lorebooks`, { data: { lorebook_id: lorebook.id } })).status()).toBe(200);
  await posted(`/api/chats/${solo}/messages`, { content: "*knocks twice* Your Highness, the council has moved the hearing to noon." });
  await reply(solo, '"Noon." *She sets the letter down.*', {});
  const shown = await reply(solo, '*She does not look up from her letters.* "Then we have until noon. Sit."', { regenerate: true });
  await reply(solo, '"Then we ride at noon."', { regenerate: true });
  expect((await request.put(`/api/chats/${solo}/head`, { data: { message_id: shown, follow: true } })).status()).toBe(200);
  expect((await request.patch(`/api/chats/${solo}`, { data: { favorite: true } })).status()).toBe(200);
}

test.beforeAll(({ request }) => make(request));
test.afterAll(() => provider.close());

const messages = (page: Page) => page.locator(".message");

/**
 * Marks the chats seen, so no activity mark hangs on which tests opened a chat before: after a failed test the next
 * runs in a new worker on a new server, whose chats setup left unread.
 */
async function allSeen(page: Page): Promise<void> {
  for (const chat of [solo, group, pair]) expect((await page.request.post(`/api/chats/${chat}/seen`)).ok()).toBe(true);
}

/** Opens a chat, all of them seen, and waits for the server's first word and its `count` messages, and the round pictures beside their names. */
async function open(page: Page, chat: number, count: number): Promise<void> {
  await allSeen(page);
  await goHeard(page, `/#/chats/${chat}`);
  await expect(messages(page)).toHaveCount(count);
  await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
  await expect.poll(() => page.locator("img.avatar").evaluateAll((all: HTMLImageElement[]) => all.every((one) => one.complete && one.naturalWidth > 0))).toBe(true);
}

/** Opens the list of chats, all of them seen. */
async function openList(page: Page): Promise<void> {
  await allSeen(page);
  await page.goto("/#/chats");
  await expect(page.locator(".card-row")).toHaveCount(4);
}

for (const [width, height] of SIZES) {
  for (const theme of THEMES) {
    const named = (screen: string) => `${screen}-${width}-${theme}`;
    /** The pointer leaves for the window's corner, where it points at nothing. */
    const away = (page: Page) => page.mouse.move(width - 2, height - 2);

    test.describe(`at ${width} px, ${theme}`, () => {
      test.use({ viewport: { width, height }, colorScheme: theme });
      test.beforeEach(async ({ page }) => {
        await stopClock(page);
      });

      test("a chat as bubbles: narration in italics, the user's message at the right, the newest reply's versions and its menu open", async ({ page }) => {
        await open(page, solo, 3);
        await expect(messages(page).last().locator(".count")).toHaveText("2 / 3");
        await messages(page).last().getByRole("button", { name: "Message options" }).click();
        await page.getByRole("menuitem", { name: "Copy" }).hover();
        await picture(page, named("chat"), railChats(page, "Guinivere"));
      });

      // The words typed are kept on the server as the field's unsaved text (web/src/unsaved.ts), which brings them
      // back in the next test of the same chat by timing alone: so the field is emptied and its forgetting awaited.
      test("the menu of the message field's \"+\" open, with words in the field", async ({ page, request }) => {
        await open(page, solo, 3);
        const field = page.getByLabel("Message", { exact: true });
        await field.fill("i want see lamp");
        await button(page, "Attach, or let the AI write").click();
        await page.getByRole("menuitem", { name: "Write for me" }).hover();
        await picture(page, named("tools"), railChats(page, "Guinivere"));
        await page.keyboard.press("Escape");
        await field.fill("");
        await expect.poll(async () => (await (await request.get(`/api/unsaved/chat.${solo}`)).json())?.text ?? "").toBe("");
      });

      test("a picture the image model made, a portrait, in its message's bubble", async ({ page }) => {
        await open(page, painted, 2);
        await expect.poll(() => page.locator("img.picture").evaluate((shown: HTMLImageElement) => shown.complete && shown.naturalWidth)).toBe(832);
        await away(page);
        await picture(page, named("painted"), railChats(page, "Guinivere"));
      });

      test("a chat of several characters: who it is with, Generate reply, the menu of who replies open, and the panel's characters", async ({ page }) => {
        await open(page, group, 3);
        await button(page, /^Who replies/).click();
        await expect(page.getByRole("menuitemradio", { name: "Whoever is named replies" })).toBeFocused();
        await away(page);
        await picture(page, named("group"), railChats(page, "Guinivere"));
      });

      test("a chat as Plain with its pictures: 20 px between turns, the name's line the head's 32 px", async ({ page }) => {
        await page.addInitScript(() => localStorage.setItem("chat-layout", "plain"));
        await open(page, solo, 3);
        await away(page);
        await picture(page, named("plain"), railChats(page, "Guinivere"));
      });

      test("the chat with the light set of message colours: speech and narration in the set's colours", async ({ page }) => {
        await page.addInitScript(() => localStorage.setItem("text-set", "light"));
        await open(page, solo, 3);
        await expect(page.locator("section.chat")).toHaveAttribute("data-text-set", "light");
        await away(page);
        await picture(page, named("colours"), railChats(page, "Guinivere"));
      });

      test("the view menu with its side menu Chat message colours open, Off picked", async ({ page }) => {
        await open(page, solo, 3);
        await (await viewLine(page, "Light", "Chat message colours")).hover();
        await picture(page, named("view-colours"), railChats(page, "Guinivere"));
      });

      test("Add a character: the library's cards, one in the chat already", async ({ page }) => {
        await open(page, pair, 1);
        await button(page, "Attach, or let the AI write").click();
        await page.getByRole("menuitem", { name: "Add a character" }).click();
        const window = page.getByRole("dialog", { name: "Add a character" });
        await expect(window.locator(".card-row")).toHaveCount(6);
        await expect.poll(() => window.locator("img.cover").evaluateAll((all: HTMLImageElement[]) => all.every((one) => one.complete))).toBe(true);
        await away(page);
        await picture(page, named("adding"), railChats(page, "Guinivere"));
      });

      test("the list of chats in another order than its own, which its button says: a favorite, a chat of several pointed at, and one whose card has no art", async ({ page }) => {
        await openList(page);
        await button(page, "Sort").click();
        const panel = page.getByRole("dialog", { name: "Sort" });
        await panel.getByRole("button", { name: "Name" }).click();
        await panel.getByRole("button", { name: "Apply" }).click();
        await expect(page.locator("dialog")).toHaveCount(0);
        await expect(page.locator(".card-row .row-title")).toHaveText(["Guinivere", "Guinivere", "Isolde", "Tern Rock"]);
        // The card without art has the chat's drawing in its picture's place.
        await expect(page.locator(".card-row span.cover")).toHaveCount(1);
        await page.locator(".card-row").nth(2).hover();
        await picture(page, named("chats"), railChats(page, "Guinivere"));
      });

      test("the list of chats while several are picked: three of four", async ({ page }) => {
        await openList(page);
        await button(page, "Select").click();
        for (const at of [0, 1, 2]) await page.locator(".card-row").nth(at).click();
        await expect(page.locator(".pbar h1")).toHaveText("3 selected");
        await away(page);
        await picture(page, named("picking"), railChats(page, "Guinivere"));
      });

    });
  }
}

/** Where a locator's box starts, left and top, and how tall it is, in px. */
const box = async (shown: ReturnType<Page["locator"]>) => {
  const { x, y, height } = (await shown.boundingBox())!;
  return { x: Math.round(x), y: Math.round(y), height: Math.round(height) };
};

/** Opens the chat with Guinivere in a fresh page, as a start does: a change of the address alone reads it once. */
async function reopen(page: Page): Promise<void> {
  await page.goto("about:blank");
  await open(page, solo, 3);
}

test("Pictures beside names: switched off in Settings, both layouts lose the pictures and their indents, kept after a reload", async ({ page }) => {
  await page.goto("/#/settings");
  const on = page.getByRole("switch", { name: "Pictures beside names" });
  await expect(on).toBeChecked();
  await on.click();
  await expect(on).not.toBeChecked();
  await reopen(page);
  const [first, mine] = [messages(page).first(), messages(page).nth(1)];
  // Bubbles: no picture beside a name, the character's name and bubble at the left edge, the user's at the right.
  await expect(page.locator(".msg-head .avatar")).toHaveCount(3);
  for (const round of await page.locator(".msg-head .avatar").all()) await expect(round).toBeHidden();
  await expect(page.locator(".chat-bar .avatar").first()).toBeVisible();
  const edge = (await box(first)).x;
  expect((await box(first.locator(".speaker"))).x).toBe(edge);
  expect((await box(first.locator(".bubble"))).x).toBe(edge);
  const right = async (shown: ReturnType<Page["locator"]>) => Math.round(((await shown.boundingBox())!).x + ((await shown.boundingBox())!).width);
  expect(await right(mine.locator(".bubble"))).toBe(await right(mine));
  expect(await right(mine.locator(".speaker"))).toBe(await right(mine));
  expect((await box(messages(page).last().locator(".acts"))).x).toBe(edge);
  // Plain, after a reload: the choice kept; the name's line only as tall as the name, the text and actions flush under it.
  await page.evaluate(() => localStorage.setItem("chat-layout", "plain"));
  await reopen(page);
  await expect(page.locator("html")).toHaveAttribute("data-msg-pictures", "off");
  for (const round of await page.locator(".msg-head .avatar").all()) await expect(round).toBeHidden();
  const newest = messages(page).last();
  const head = await box(newest.locator(".msg-head"));
  expect(head.height).toBeLessThan(32);
  expect((await box(newest.locator(".bubble"))).x).toBe(head.x);
  expect((await box(newest.locator(".acts"))).x).toBe(head.x);
  // On again: the pictures are back at once.
  await page.goto("/#/settings");
  await page.getByRole("switch", { name: "Pictures beside names" }).click();
  await reopen(page);
  await expect(page.locator(".msg-head .avatar").first()).toBeVisible();
  expect((await box(messages(page).last().locator(".msg-head"))).height).toBe(32);
});

test("a picture opened whole is as wide as it is shown, the whole of it and Save in the window", async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 720 });
  await open(page, painted, 2);
  await page.getByRole("button", { name: "Open the picture" }).click();
  const shown = page.locator("dialog .picture-whole img");
  await expect.poll(() => shown.evaluate((one: HTMLImageElement) => one.complete && one.naturalWidth)).toBe(832);
  const box = (await page.locator("dialog.picture-dialog").boundingBox())!;
  const whole = (await shown.boundingBox())!;
  const save = (await page.getByRole("dialog").getByRole("button", { name: "Save" }).boundingBox())!;
  expect(box.width).toBeLessThanOrEqual(Math.max(whole.width, 420) + 1);
  const foot = (await page.locator("dialog.picture-dialog .dfoot").boundingBox())!;
  expect(whole.y + whole.height).toBeLessThanOrEqual(foot.y);
  expect(save.y + save.height).toBeLessThanOrEqual(Math.min(box.y + box.height, 720));
});
