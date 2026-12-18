import { execFileSync } from "node:child_process";
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import type { APIRequestContext, Page } from "@playwright/test";
import { expect, test } from "../test";
import { setProvider } from "../stored";
import { chatBehind, makeLibrary, openCompanion, shotPage, type Library } from "../screenshot-library";

// The companion's video for the landing site (milestone 245): the made-up library of the screenshots
// (../screenshot-library.ts) on this spec's own empty server, Nyra the companion, her chat with the app behind the
// figure as in the screenshot "companion"; the figure walks across the window, its compact chat is opened
// and two messages are typed into it at a person's pace, each answered live by a model of nano-gpt's subscription
// (`MODEL`, the chat and background model, stored through the app's own settings). It asks a live model, so it runs
// only when asked: `COMPANION_VIDEO=1 NANOGPT_API_KEY=... npx playwright test companion-video` in e2e, after
// `source tools/env.sh` (playwright.config.ts leaves it out otherwise). The key is read from the environment and
// only sent to the server, never printed or written. Each run is one take: Playwright's recording (1440 x 900) and
// its H.264 MP4 (ffmpeg, which is on the PATH: yuv420p, +faststart, no sound, the page's loading cut off) in
// test-figures/companion-video/take-<time>.*; the best take's stills are looked at (privacy, errors, empty replies)
// and it is copied to docs/screenshots/companion.mp4 by hand.
//
// Traps: the walks are the app's own interface (`/api/companion/act`), waited for by the state the window reports
// every half second; after a reply the animator, the live model too, may move the figure itself.

const MODEL = "deepseek/deepseek-v4.1-flash";
const PROVIDER = "https://nano-gpt.com/api/v1";
const OUT = fileURLToPath(new URL("../../test-figures/companion-video/", import.meta.url));
const SIZE = { width: 1440, height: 900 };
/** What the user types to Nyra, one message after the other. */
const SAID = ["*holds up the ember lantern* I'm here, Nyra. Where do we start?", "And if the Frost Court finds us first?"];
/** How long a key takes, in milliseconds. */
const KEY_MS = 65;

let made: Library;

test.beforeAll(async ({ request }) => {
  made = await makeLibrary(request);
  const key = process.env.NANOGPT_API_KEY;
  if (!key) throw new Error("NANOGPT_API_KEY is not set");
  const set = await setProvider(request, { base_url: PROVIDER, model: MODEL, api_key: key, sampling: {} });
  expect(set.status()).toBe(200);
  const list = await (await request.get("/api/provider-list")).json();
  const providerId = list.kinds.find((kind: { kind: string }) => kind.kind === "chat")?.provider_id;
  const picked = await request.put("/api/kinds/background", { data: { provider_id: providerId, model: MODEL } });
  expect(picked.status(), await picked.text()).toBe(200);
});
test.afterAll(() => made.provider.close());
test.use({ viewport: SIZE, colorScheme: "light" });

/** Walks the figure to `x` by the companion's interface and waits until its window says it is there. */
async function walk(request: APIRequestContext, x: number): Promise<void> {
  const acted = await request.post("/api/companion/act", { data: { steps: [{ do: "walk", x }] } });
  expect(acted.status(), await acted.text()).toBe(200);
  await expect.poll(async () => Math.abs((await (await request.get("/api/companion/state")).json()).figure.x - x), { timeout: 30_000 }).toBeLessThan(4);
}

/** Types `text` into the compact chat at a person's pace, sends it, and waits for the reply's end, then as long as it takes to read. */
async function say(page: Page, request: APIRequestContext, text: string): Promise<void> {
  const before = (await (await request.get(`/api/chats/${made.chat}`)).json()).messages.length;
  const field = page.getByRole("dialog", { name: "Chat with your companion" }).getByRole("textbox", { name: "Message" });
  await field.pressSequentially(text, { delay: KEY_MS });
  await page.waitForTimeout(400);
  await field.press("Enter");
  let reply = "";
  let ending = "";
  await expect
    .poll(
      async () => {
        const shown = (await (await request.get(`/api/chats/${made.chat}`)).json()).messages;
        const last = shown[shown.length - 1];
        reply = last.complete && last.role === "assistant" && shown.length >= before + 2 ? last.content : "";
        ending = last.ending;
        return reply.trim().length > 0;
      },
      { timeout: 60_000 },
    )
    .toBe(true);
  expect(ending, "a reply cut or broken off").toBe("whole");
  // Read while it streamed, then a while more, three to five seconds, so the video stays about 30 seconds long.
  await page.waitForTimeout(Math.min(5000, Math.max(3000, reply.split(/\s+/).length * 60)));
}

test("the companion's video", async ({ page, request, browser, baseURL }) => {
  test.setTimeout(300_000);
  await shotPage(page);
  const behind = await chatBehind(page, made.chat);
  mkdirSync(OUT, { recursive: true });
  const context = await browser.newContext({ baseURL, viewport: SIZE, colorScheme: "light", recordVideo: { dir: OUT, size: SIZE } });
  const shown = await context.newPage();
  const began = Date.now();
  await openCompanion(shown, request, made.nyra, behind);
  await expect.poll(async () => (await (await request.get("/api/companion/state")).json()).figure?.x ?? null).not.toBeNull();
  const ready = Date.now();
  await shown.waitForTimeout(1200);

  await walk(request, 260);
  await shown.waitForTimeout(600);
  await shown.locator("canvas.companion-figure").dblclick();
  await expect(shown.getByRole("dialog", { name: "Chat with your companion" })).toBeVisible();
  await shown.waitForTimeout(800);
  for (const text of SAID) await say(shown, request, text);

  await context.close();
  const name = `take-${new Date().toISOString().replace(/[:.]/g, "-")}`;
  const webm = join(OUT, `${name}.webm`);
  await shown.video()!.saveAs(webm);
  await shown.video()!.delete();
  const from = ((ready - began) / 1000 + 0.3).toFixed(2);
  const mp4 = join(OUT, `${name}.mp4`);
  execFileSync("ffmpeg", ["-y", "-loglevel", "error", "-ss", from, "-i", webm, "-an", "-c:v", "libx264", "-preset", "slow", "-crf", "24", "-pix_fmt", "yuv420p", "-movflags", "+faststart", mp4]);
});
