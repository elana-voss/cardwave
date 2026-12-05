import { chatPanelPart, expect, goHeard, test } from "../test";
import { cardFile } from "../card";
import { NOTHING, startFakeProvider, type FakeProvider } from "../fake-provider";
import { picture, railChats, SIZES, stopClock, THEMES } from "../pictures";

// The pictures of a chat's memories, compared with their stored pictures, pixel by pixel, at 1440 px in the light
// theme (CLAUDE.md, "Pictures of the screens"): Knowledge › Memories, four memories of one chat, a row pointed at
// (no board draws the screen; it is made of the library's lists, docs/design.md, "Knowledge"); and the chat, its
// side panel's "Used in last reply" with the memories the newest reply was given and "Memorized from last reply"
// with what it saved (board ChatMemories).
//
// The pictures are `memories` and `chat-memories`. The database is this spec's own: a card, a chat with it of two
// blocks of 20 messages, each ending in a reply, whose memory helper the stand-in of ../fake-provider.ts answers
// with three memories for the first and one for the second.

let provider: FakeProvider;
let id: number;

test.beforeAll(async ({ request }) => {
  provider = await startFakeProvider();
  const set = await request.put("/api/provider", { data: { base_url: provider.url, model: "picture-model", api_key: "sk-picture", sampling: {} } });
  expect(set.status()).toBe(200);
  const card = await request.post("/api/cards", { data: cardFile({ name: "Guinivere", description: "A queen of a quiet castle.", first_mes: "The castle is quiet." }) });
  expect(card.status(), await card.text()).toBe(201);
  const chat = await request.post("/api/chats", { data: { characters: [{ version_id: (await card.json()).version_id, character: "guinivere" }] } });
  expect(chat.status(), await chat.text()).toBe(201);
  id = (await chat.json()).chat.id;
  provider.remembers(
    [
      "PRESENT: Guinivere, User",
      "FACTS:",
      "wanderer | role | Wanderer serves the council as its messenger. | personal | Guinivere | current",
      "guinivere | trust | Guinivere distrusts the council's eldest lord. | personal | Guinivere, User | open",
      "EVENTS:",
      "The council moved the hearing to noon | the eldest lord asked it | the queen waits | Guinivere | world",
    ].join("\n"),
  );
  for (let n = 2; n <= 19; n++) {
    expect((await request.post(`/api/chats/${id}/messages`, { data: { content: `Your Highness, word ${n} of the council.` } })).status()).toBe(201);
  }
  expect((await request.post(`/api/chats/${id}/generate`, { data: {} })).status()).toBe(202);
  await expect.poll(async () => (await (await request.get("/api/memories")).json()).length).toBe(3);
  // The second block's reply is given the three and saves a fourth.
  provider.remembers(["PRESENT: Guinivere, User", "FACTS:", "wanderer | seat | Wanderer was promised a seat at the hearing. | personal | Guinivere | current", "EVENTS:"].join("\n"));
  for (let n = 21; n <= 39; n++) {
    expect((await request.post(`/api/chats/${id}/messages`, { data: { content: `Your Highness, word ${n} of the council.` } })).status()).toBe(201);
  }
  expect((await request.post(`/api/chats/${id}/generate`, { data: {} })).status()).toBe(202);
  await expect.poll(async () => (await (await request.get("/api/memories")).json()).length).toBe(4);
  provider.remembers(NOTHING);
});
test.afterAll(() => provider.close());

for (const [width, height] of SIZES) {
  for (const theme of THEMES) {
    const named = (screen: string) => `${screen}-${width}-${theme}`;

    test.describe(`at ${width} px, ${theme}`, () => {
      test.use({ viewport: { width, height }, colorScheme: theme });
      test.beforeEach(({ page }) => stopClock(page));

      test("Knowledge › Memories: four memories of a chat, one pointed at", async ({ page }) => {
        await page.goto("/#/knowledge/memories");
        const rows = page.locator(".memory-row");
        await expect(rows).toHaveCount(4);
        await rows.nth(1).hover();
        await expect(rows.nth(1).locator(".reveal")).toHaveCSS("opacity", "1");
        await picture(page, named("memories"));
      });

      test("the chat: the newest reply's memories as given, and the one it saved beneath", async ({ page }) => {
        await goHeard(page, `/#/chats/${id}`);
        const part = (heading: string) => chatPanelPart(page, heading);
        await expect(part("Used in last reply").locator(".used-line")).toHaveCount(3);
        await expect(part("Memorized from last reply").locator(".item")).toHaveText(["Wanderer was promised a seat at the hearing."]);
        await picture(page, named("chat-memories"), railChats(page, "Guinivere"));
      });
    });
  }
}
