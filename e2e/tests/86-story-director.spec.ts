import type { APIRequestContext, Page } from "@playwright/test";
import { chatPanelPart, expect, pickFrom, say, test, toastText } from "../test";
import { chatWith, setSettings } from "../stored";
import { startFakeProvider, type FakeProvider } from "../fake-provider";

// The story director (NODES, experimental, docs/nodes-spec.md section 13): five clicks on About Cardwave's version
// lines make Settings' Experimental section appear with its switch "Story director", off; with it on, a
// character's chat has the side panel's part "Story director", and with it off none, whose dial set before a reply is
// the director's (its instructions for Bold), whose testing view and "Start over" show only with "Show what it does"
// on, the view saying there is no state before the first reply, and whose "Start over" asks first and clears the view.
// A chat without a character, the rhythm and a failed change's give-back are part.test.ts's.
//
// Trap: the director asks the stand-in before the reply does, so a scripted `next` goes to the director; the first
// reply's call is the setup run, which keeps no state unless it is a setup answer (spec 3), so `SETUP` is scripted
// for it, and the reply echoes as always.

/** A setup run's answer that changes nothing (docs/nodes-spec.md section 17). */
const SETUP = JSON.stringify({ values: [], flags: [], knows: [], lines: [], nodes: [], events: [], scene: null, goal: "Keep the lamp lit.", phase: "action", start: [] });

let api: FakeProvider;

test.beforeAll(async () => {
  api = await startFakeProvider();
});
test.afterAll(() => api.close());

/** A chat with Mira, the story director on; its number. */
async function chat(request: APIRequestContext): Promise<number> {
  await request.put("/api/provider", { data: { base_url: api.url, model: "tide-1" } });
  await setSettings(request, { experimental: { appeared: true, nodes: true, show_nodes: false } });
  const data = { title: "North Light", tags: [], creator: "", name: "Mira", greetings: ["You came in the storm."], description: "A lighthouse keeper.", personality: "", scenario: "", example_dialogue: "", creator_notes: "" };
  const made = await request.post("/api/cards/new", { data });
  expect(made.status(), await made.text()).toBe(201);
  return chatWith(request, (await made.json()).card_id);
}

/** The side panel's part of the story director. */
const part = (page: Page) => chatPanelPart(page, "Story director");

test("five clicks on a version line make Experimental appear, whose switch turns the director on", async ({ page, request }) => {
  const appeared = async () => (await (await request.get("/api/settings")).json()).experimental;
  const director = page.getByRole("switch", { name: "Story director" });
  // The head's line ("Version … · day") and a version's name in What's new, each five times.
  for (const line of [page.getByText(/^Version .+ · /), page.getByText(/^Version \S+$/).first()]) {
    await setSettings(request, { experimental: { appeared: false, nodes: false, show_nodes: false } });
    await page.goto("/#/settings/about");
    await expect(line).toBeVisible();
    for (let click = 0; click < 4; click++) await line.click();
    await page.waitForTimeout(300);
    expect((await appeared()).appeared).toBe(false);
    await line.click();
    await expect(toastText(page)).toHaveText("Experimental is now at the end of Settings.");
    await expect.poll(async () => (await appeared()).appeared).toBe(true);
  }
  await page.goto("/#/settings");
  await expect(page.getByRole("heading", { name: "Experimental", exact: true })).toBeVisible();
  await expect(director).not.toBeChecked();
  await director.click();
  await expect(director).toBeChecked();
  await expect.poll(async () => (await appeared()).nodes).toBe(true);
  // It stays, with the switch, when the page is loaded anew.
  await page.reload();
  await expect(director).toBeChecked();
});

test("the dial set before a reply is the director's, and the view tells when there is no state yet", async ({ page, request }) => {
  const id = await chat(request);
  await page.goto(`/#/chats/${id}`);
  const dial = part(page).locator("#chat-nodes-dial");
  await expect(dial).toHaveText("Balanced");
  const kept = page.waitForResponse((answer) => answer.url().endsWith(`/chats/${id}/nodes`) && answer.request().method() === "PUT");
  await pickFrom(dial, "Bold");
  expect((await kept).status()).toBe(204);
  await part(page).getByText("Show what it does", { exact: true }).click();
  await expect(part(page)).toContainText("No story director state yet: the next reply sets it up.");
  const before = api.asked.length;
  api.next([SETUP]);
  await say(page, "The lamp is out.");
  const director = api.asked.slice(before).find((call) => String(call.body.messages[0].content).includes("director of a roleplay chat"));
  expect(director, "the director was asked").toBeDefined();
  expect(director!.body.messages[0].content).toContain("How far to go: at least half the nodes in the pool are complications");
  // The view follows the chat: the reply's kept state shows.
  await expect(part(page)).toContainText("Turn 1");
  await expect(part(page)).not.toContainText("No story director state yet");
});

test("Start over asks first, then clears the chat's state", async ({ page, request }) => {
  const id = await chat(request);
  await setSettings(request, { experimental: { appeared: true, nodes: true, show_nodes: true } });
  await page.goto(`/#/chats/${id}`);
  await expect(part(page).locator("#chat-nodes-dial")).toHaveText("Balanced");
  api.next([SETUP]);
  await say(page, "The lamp is out.");
  await expect(part(page)).toContainText("Turn 1");
  await part(page).getByRole("button", { name: "Start over", exact: true }).click();
  await expect(part(page)).toContainText("Clear the story director's state on every branch of this chat? This cannot be undone.");
  await expect(part(page)).toContainText("Turn 1");
  await part(page).getByRole("button", { name: "Start over", exact: true }).click();
  await expect(part(page)).toContainText("No story director state yet: the next reply sets it up.");
  expect((await (await request.get(`/api/chats/${id}/nodes`)).json()).view).toBeNull();
});

test("the part shows only with the switch on, its view and Start over only with Show what it does on", async ({ page, request }) => {
  const id = await chat(request);
  const read = page.waitForResponse((answer) => answer.url().endsWith(`/chats/${id}/nodes`) && answer.request().method() === "GET");
  await setSettings(request, { experimental: { appeared: true, nodes: false, show_nodes: false } });
  await page.goto(`/#/chats/${id}`);
  await read;
  await page.waitForTimeout(300);
  await expect(part(page)).toBeHidden();
  // Turned on elsewhere, the part comes; the view and Start over wait for "Show what it does".
  await setSettings(request, { experimental: { appeared: true, nodes: true, show_nodes: false } });
  await expect(part(page)).toBeVisible();
  const startOver = part(page).getByRole("button", { name: "Start over", exact: true });
  const none = part(page).getByText("No story director state yet: the next reply sets it up.");
  await expect(startOver).toBeHidden();
  await expect(none).toBeHidden();
  const show = part(page).getByText("Show what it does", { exact: true });
  await show.click();
  await expect(startOver).toBeVisible();
  await expect(none).toBeVisible();
  await show.click();
  await expect(startOver).toBeHidden();
  await expect(none).toBeHidden();
  await setSettings(request, { experimental: { appeared: true, nodes: false, show_nodes: false } });
  await expect(part(page)).toBeHidden();
});
