// What the screenshot spec (tests/99-screenshots.spec.ts) and the companion's video (tests/99-companion-video.spec.ts)
// share: the made-up library of ./screenshot-cards.ts built on the spec file's empty server (`makeLibrary`), the
// page as the pictures want it (`shotPage`), the chat with Nyra (`openChat`) and the companion window's page with
// that chat behind its figure (`chatBehind`, `openCompanion`), as it stands over the app on a desktop.
//
// Traps: the library's cards are described by the fake provider's answers, queued before the describing starts,
// so the fake provider stays the chat model until `makeLibrary` has answered; a spec that wants another model
// stores it after. The chat behind the figure is a picture of the page (`chatBehind`), set as the companion page's
// ground: the companion page is see-through and shows nothing of its own behind the figure.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import type { APIRequestContext, Page } from "@playwright/test";
import { expect, goHeard, messages } from "./test";
import { cardFile } from "./card";
import { startFakeProvider, type FakeProvider } from "./fake-provider";
import { still, stopClock } from "./pictures";
import { ASHWOOD, CARDS, PERSONA, TURNS } from "./screenshot-cards";
import { setProvider, setSettings } from "./stored";

const PORTRAITS = fileURLToPath(new URL("./portraits/", import.meta.url));
const portrait = (name: string) => readFileSync(join(PORTRAITS, `${name}.jpg`));

/** What `makeLibrary` made: the fake provider (closed by the spec after all), Nyra's card, her chat and the lorebook. */
export interface Library {
  provider: FakeProvider;
  nyra: number;
  chat: number;
  lorebook: number;
}

/** What the describing's first call answers of a card, beside its characters and terms. */
const CLASSIFIED = {
  verdict: "classified",
  pairing: "for-any-user",
  multi_mode: false,
  per_greeting: [],
  rating: "sfw",
  content_flags: [],
  mechanism: "asks for help",
};

/**
 * The twelve cards, each with its portrait and described by the fake provider so the library shows their pitches
 * and tags, three of them favourites; the persona Rowan with her picture, the default; the lorebook; a chat with
 * another card, then the chat with Nyra and its turns, the replies the fake provider's.
 */
export async function makeLibrary(request: APIRequestContext): Promise<Library> {
  const provider = await startFakeProvider();
  const posted = async (path: string, data: unknown) => {
    const made = await request.post(path, { data });
    expect(made.status(), await made.text()).toBe(201);
    return made.json();
  };
  const ids: number[] = [];
  for (const card of CARDS) {
    const { name, creator, tags, description, personality, scenario, first_mes, mes_example, creator_notes } = card;
    const data = { name, creator, tags, description, personality, scenario, first_mes, mes_example, creator_notes, character_version: "1.0" };
    const id = (await posted("/api/cards", cardFile(data))).card_id;
    const pictured = await request.post(`/api/cards/${id}/pictures`, { data: portrait(card.portrait), headers: { "content-type": "image/jpeg" } });
    expect(pictured.ok(), await pictured.text()).toBe(true);
    ids.push(id);
  }
  const nyra = ids[0];

  // Each card described in turn: its characters, then its title, logline and summary, then its check.
  const said = (content: unknown) => [JSON.stringify(content)];
  for (const { name, logline, summary, gender, terms } of CARDS) {
    const [frame, engine, archetype] = terms;
    provider.next(said({ ...CLASSIFIED, characters: [{ name, gender, age: "adult" }], frame, frame_display: frame, engine, archetype: [archetype] }));
    provider.next(said({ title: name, logline, summary }));
  }
  for (let at = 0; at < CARDS.length; at++) provider.next(said({ verdict: "classified", reject_reason: "", needs: [] }));
  const set = await setProvider(request, { base_url: provider.url, model: "story-model", api_key: "sk-local", sampling: {} });
  expect(set.status(), await set.text()).toBe(200);
  expect((await request.post("/api/describe", { data: {} })).status()).toBe(200);
  await expect
    .poll(async () => (await (await request.get("/api/cards")).json()).filter((card: { excerpt: string }) => CARDS.some((one) => one.logline === card.excerpt)).length, { timeout: 60_000 })
    .toBe(CARDS.length);
  for (const at of [0, 3, 11]) expect((await request.patch(`/api/cards/${ids[at]}`, { data: { favorite: true } })).status()).toBe(200);

  const rowan = await posted("/api/personas", { name: PERSONA.name, description: PERSONA.description });
  expect((await request.patch(`/api/personas/${rowan.id}`, { data: { is_default: true } })).status()).toBe(200);
  const face = await request.put(`/api/personas/${rowan.id}/picture`, { data: portrait(PERSONA.portrait), headers: { "content-type": "image/jpeg" } });
  expect(face.ok(), await face.text()).toBe(true);
  const lorebook = (await posted("/api/lorebooks?name=The%20Ashwood.json", Buffer.from(JSON.stringify(ASHWOOD)))).lorebook.id;

  const started = async (id: number) => {
    const { card, characters } = await (await request.get(`/api/cards/${id}`)).json();
    return (await posted("/api/chats", { characters: [{ version_id: card.version_id, character: characters[0].id }] })).chat.id;
  };
  await started(ids[1]);
  const chat = await started(nyra);
  expect((await request.post(`/api/chats/${chat}/lorebooks`, { data: { lorebook_id: lorebook } })).status()).toBe(200);
  for (let at = 0; at < TURNS.length; at += 2) {
    await posted(`/api/chats/${chat}/messages`, { content: TURNS[at] });
    provider.next([TURNS[at + 1]]);
    const made = await request.post(`/api/chats/${chat}/generate`, { data: {} });
    expect(made.status(), await made.text()).toBe(202);
    const { id } = await made.json();
    await expect
      .poll(async () => (await (await request.get(`/api/chats/${chat}`)).json()).messages.find((message: { id: number }) => message.id === id)?.complete)
      .toBe(true);
  }
  return { provider, nyra, chat, lorebook };
}

/** The page as the pictures want it, before it is opened: the clock stopped, the chat's portrait beside it, the library as Gallery. */
export async function shotPage(page: Page): Promise<void> {
  await stopClock(page);
  await page.addInitScript(() => {
    localStorage.setItem("chat-portrait", "on");
    localStorage.setItem("library-view", "gallery");
  });
}

/** The chat with Nyra, once the server's first word and all it read are in and every picture has come. */
export async function openChat(page: Page, chat: number): Promise<void> {
  await goHeard(page, `/#/chats/${chat}`);
  await expect(messages(page)).toHaveCount(TURNS.length + 1);
  await expect.poll(() => page.locator("img").evaluateAll((all: HTMLImageElement[]) => all.filter((one) => one.getBoundingClientRect().width > 0).every((one) => one.complete && one.naturalWidth > 0))).toBe(true);
}

/** A picture of the chat with Nyra, its side panel closed and the pointer in the corner, as a PNG in base64: what stands behind the figure. */
export async function chatBehind(page: Page, chat: number): Promise<string> {
  await page.addInitScript(() => localStorage.setItem("chat-panel", "closed"));
  await openChat(page, chat);
  await page.mouse.move(1438, 898);
  await still(page);
  return (await page.screenshot()).toString("base64");
}

/** Makes Nyra the companion and opens the companion window's page on `page`, `behind` its ground, once its figure shows. */
export async function openCompanion(page: Page, request: APIRequestContext, nyra: number, behind: string): Promise<void> {
  await setSettings(request, { companion: { card_id: nyra, starts: true, hidden_until: null, size: 40 } });
  await page.goto("/companion.html");
  await expect(page.locator("canvas.companion-figure")).toBeVisible();
  await page.addStyleTag({ content: `html, body { background: url("data:image/png;base64,${behind}") top left / 1440px 900px no-repeat !important; }` });
}
