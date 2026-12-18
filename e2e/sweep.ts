// The sweep of every screen (specs 98-sweep-<area>-<language>, each `sweepSpec` of an `AREAS` part, in English or
// German; `openers` opens each part a screen's buttons open): `seed` makes one of everything, `addresses` names every
// screen of web/src/main.ts by its address, `watch` notes each console error and failed request and `settle` waits
// for the page's requests, `look` measures the page as it is (`lookLayout`: overflow, edges, icons, contrast, English
// in German; `lookPlaces`: a text past its box or over a sibling part, a field's words cut without "…"), and `sweep`
// passes a screen through the widths and both themes.
//
// Traps: contrast is computed from the computed styles: the colours through a canvas (so oklch and color-mix are
// read as drawn), the background the first opaque one up the tree, layers and opacity blended; text over a picture or
// gradient is left out. A request the page cancels as it moves on (ERR_ABORTED, WebKit's "Load request cancelled") is
// no failure. The event stream is never "pending". A menu closes when the window changes its size, so `sweep` opens
// it again. A test written here has this file as `info.file`: test.ts keys a spec file's server by the title path.
// The long sweep (98-sweep-long-<area>-<seed 248..251>, -german of seed 248, -look and -large, `SweepLook`): `seed`
// writes long-text.ts's texts of the file's seed; SWEEP_SEED=<n> overrides it, SWEEP_OUT=<file> collects the findings.
import { appendFileSync, readdirSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import type { APIRequestContext, Page, Request } from "@playwright/test";
import { composer, expect, menuItem, messages, test } from "./test";
import { cardFile, pictureFile } from "./card";
import { NOTHING, startFakeProvider, type FakeProvider } from "./fake-provider";
import { chatWith, setImages, setSettings } from "./stored";
import { longTexts, runSeed, type Texts } from "./long-text";

export const WIDTHS = [1440, 960, 800, 390] as const;
/** The long sweep's widths: also 1100 (a card's Fields panel open beside the page), the 600 px fold and the narrowest
 * phone (docs/design.md, the 600 px and 320 px boards). */
export const LONG_WIDTHS = [1440, 1100, 960, 800, 600, 390, 320] as const;
/** The pages `look` measures each text's and control's place on (milestone 248): every sweep's, short and long. */
const PLACES = new WeakSet<Page>();
export type Scheme = "light" | "dark";

/**
 * A look the long sweep also runs in (milestone 248), its findings named by it: `widest-font` every screen in the
 * theme whose fonts set a sample widest (`widestTheme`), `large-compact` at 390 and 320 px with the root's text at
 * 24 px (Chrome's largest choice) and Compact on. One colour scheme each: a look of its own sets its colours.
 */
export type SweepLook = "widest-font" | "large-compact";
const LARGE_TEXT = "24px";

/** Of web/src/theme.ts's themes, the one whose body text and heading together draw a sample widest, measured on `page`. */
async function widestTheme(page: Page): Promise<string> {
  const source = readFileSync(resolve(import.meta.dirname, "../web/src/theme.ts"), "utf8");
  const list = /export type Theme = ([^;]+);/.exec(source)?.[1].match(/"[\w-]+"/g)?.map((one) => one.slice(1, -1)) ?? [];
  if (!list.length) throw new Error("no Theme list in web/src/theme.ts");
  const widths = await page.evaluate(async (themes) => {
    const root = document.documentElement;
    const sample = "Wide Mmm Www 0123456789 The quick brown fox jumps over the lazy dog";
    const body = document.body.appendChild(Object.assign(document.createElement("span"), { textContent: sample }));
    const heading = document.body.appendChild(Object.assign(document.createElement("h1"), { textContent: sample }));
    heading.style.display = "inline";
    const out: [string, number][] = [];
    for (const theme of themes) {
      root.dataset.theme = theme;
      await document.fonts.load(`16px ${getComputedStyle(body).fontFamily}`);
      await document.fonts.load(`32px ${getComputedStyle(heading).fontFamily}`);
      out.push([theme, body.getBoundingClientRect().width + heading.getBoundingClientRect().width]);
    }
    body.remove();
    heading.remove();
    return out;
  }, list);
  return widths.reduce((most, one) => (one[1] > most[1] ? one : most))[0];
}

/** The codes of the app's languages, by their .ftl files of the library (`en`, `pt-BR`, …). */
export const languageCodes = (): string[] =>
  readdirSync(resolve(import.meta.dirname, "../web/src/language")).flatMap((name) => /^([\w-]+)\.library\.ftl$/.exec(name)?.[1] ?? []);

/** The single-line texts of a language's .ftl files (`en`, `de`) by their keys, an attribute's as `key.attribute`. */
export function ftl(code: string): Map<string, string> {
  const dir = resolve(import.meta.dirname, "../web/src/language");
  const all = new Map<string, string>();
  for (const file of readdirSync(dir).filter((name) => name.startsWith(`${code}.`) && name.endsWith(".ftl"))) {
    let key = "";
    for (const line of readFileSync(join(dir, file), "utf8").split(/\r?\n/)) {
      const term = /^([a-z][\w-]*)\s*=\s*(.*)$/i.exec(line);
      const attribute = /^\s+\.([\w-]+)\s*=\s*(.*)$/.exec(line);
      if (term) key = term[1];
      if (term) all.set(key, term[2].trim());
      else if (attribute && key) all.set(`${key}.${attribute[1]}`, attribute[2].trim());
    }
  }
  return all;
}

/** The texts of en*.ftl a German screen never shows: single-line, with words, and no German text is the same. */
export function english(): Set<string> {
  const de = ftl("de");
  const german = new Set(de.values());
  return new Set([...ftl("en")].filter(([key, text]) => /[a-z]{3}/i.test(text) && !/[{}]/.test(text) && de.get(key) !== text && !german.has(text)).map(([, text]) => text));
}

/** Notes each console error, page error and failed request in `problems`; `settle` waits until no request is open. */
export function watch(page: Page): { problems: string[]; settle: () => Promise<void> } {
  const problems: string[] = [];
  const open = new Set<Request>();
  const counted = (kind: string) => kind !== "eventsource";
  const at = (url: string) => url.replace(/^https?:\/\/[^/]+/, "");
  // WebKit (Linux's window) says it as an error that the viewport's `interactive-widget` (Chromium's, for a phone's
  // keyboard) is unknown to it; it is ignored there as meant (web/src/shell/keyboard.ts), so no failure.
  const harmless = (text: string) => text.includes('"interactive-widget" not recognized');
  page.on("console", (message) => void (message.type() === "error" && !harmless(message.text()) && problems.push(`console: ${message.text().slice(0, 160)}`)));
  page.on("pageerror", (error) => void problems.push(`page error: ${error.message.slice(0, 160)}`));
  page.on("request", (request) => void (counted(request.resourceType()) && open.add(request)));
  page.on("requestfinished", (request) => void open.delete(request));
  page.on("requestfailed", (request) => {
    open.delete(request);
    const why = request.failure()?.errorText ?? "";
    // Chromium's word for a request the page cancelled, and WebKit's.
    if (!why.includes("ERR_ABORTED") && !why.includes("Load request cancelled")) problems.push(`failed: ${request.method()} ${at(request.url())} ${why}`);
  });
  // A request's 4xx or 5xx is noted with what the server said, so its cause is read in the finding.
  page.on("response", (response) => {
    if (response.status() < 400) return;
    const line = `${response.status()}: ${response.request().method()} ${at(response.url())}`;
    void response.text().then((said) => problems.push(`${line} ${said.slice(0, 160)}`), () => problems.push(line));
  });
  const settle = async () => {
    if (open.size) await expect.poll(() => [...open].map((one) => `${one.method()} ${at(one.url())}`), { timeout: 10_000, intervals: [30] }).toEqual([]);
    // Transitions (a panel sliding as the width changes) run to their end; endless ones (a spinner) are left.
    await page.evaluate(() => Promise.race([
      Promise.all(document.getAnimations().filter((one) => one.effect?.getComputedTiming().iterations !== Infinity).map((one) => one.finished.catch(() => null))),
      new Promise((done) => setTimeout(done, 2000)),
    ]).then(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done)))));
  };
  return { problems, settle };
}

/** A box on the page, as getBoundingClientRect gives it. */
type Box = { left: number; right: number; top: number; bottom: number };

/**
 * The page's measures for `lookLayout` and `lookPlaces`, run in the page (`installKit` sets them on `window.sweepKit`):
 * a page.evaluate callback reaches nothing of this file.
 */
function layoutKit() {
  const W = innerWidth;
  const H = innerHeight;
  const CONTROLS = "button, a[href], input:not([type=hidden]), select, textarea, summary, [role=button], [role=tab], [role=switch], [role=menuitem]";
  /** The parts `part` names, or the whole page, and what in them `selector` finds. */
  const roots = (part: string | null) => (part ? [...document.querySelectorAll(part)] : [document.body]);
  const all = (part: string | null, selector: string) => roots(part).flatMap((root) => [...root.querySelectorAll(selector)]);
  const shown = (one: Element) => {
    const r = one.getBoundingClientRect();
    return r.width > 1 && r.height > 1 && getComputedStyle(one).visibility !== "hidden";
  };
  const name = (one: Element) => {
    const cls = typeof one.className === "string" && one.className ? `.${one.className.trim().split(/\s+/).slice(0, 2).join(".")}` : "";
    const words = (one.getAttribute("aria-label") || one.textContent || "").trim().replace(/\s+/g, " ").slice(0, 30);
    return `${one.tagName.toLowerCase()}${cls}${words ? ` "${words}"` : ""}`;
  };
  /** Held by an ancestor that scrolls or clips that way and itself ends inside the window. */
  const held = (one: Element, side: "overflowX" | "overflowY") => {
    for (let up = one.parentElement; up && up !== document.body; up = up.parentElement) {
      if (getComputedStyle(up)[side] === "visible") continue;
      const r = up.getBoundingClientRect();
      return side === "overflowX" ? r.right <= W + 1 && r.left >= -1 : r.bottom <= H + 1;
    }
    return false;
  };
  const union = (boxes: Box[]): Box => ({ left: Math.min(...boxes.map((b) => b.left)), right: Math.max(...boxes.map((b) => b.right)), top: Math.min(...boxes.map((b) => b.top)), bottom: Math.max(...boxes.map((b) => b.bottom)) });
  const meet = (a: Box, b: Box): Box => ({ left: Math.max(a.left, b.left), right: Math.min(a.right, b.right), top: Math.max(a.top, b.top), bottom: Math.min(a.bottom, b.bottom) });
  const tag = (one: Element) => `${one.tagName.toLowerCase()}${typeof one.className === "string" && one.className.trim() ? `.${one.className.trim().split(/\s+/).slice(0, 2).join(".")}` : ""}`;
  const where = (one: Element) => {
    const path = [tag(one)];
    for (let up = one.parentElement; up && up !== document.body && path.length < 3; up = up.parentElement) if (typeof up.className === "string" && up.className.trim()) path.unshift(tag(up));
    return path.join(" > ");
  };
  const FLOATS = "dialog[open], [role=menu], [role=listbox], [popover], [role=tooltip], .tip";
  /** The layer a part lies in: its nearest float, sticky bar or box laid over the page; null for the page itself. */
  const layer = (one: Element): Element | null => {
    for (let up: Element | null = one; up && up !== document.body; up = up.parentElement) {
      if (up.matches(FLOATS)) return up;
      const style = getComputedStyle(up);
      if (style.position === "sticky" || (/absolute|fixed/.test(style.position) && Number.parseInt(style.zIndex, 10) > 0)) return up;
    }
    return null;
  };
  const scrolls = (overflow: string) => overflow === "auto" || overflow === "scroll";
  const dots = (one: Element) => /…|\\2026/.test(getComputedStyle(one, "::after").content) || /…/.test(getComputedStyle(one.parentElement ?? one, "::after").content);
  /** Where a text's lines or a control's box leave their place, or null. */
  const placed = (one: Element, b: Box, control: boolean): string | null => {
    if (control && /absolute|fixed/.test(getComputedStyle(one).position)) return null;
    for (let up: Element | null = control ? one.parentElement : one; up && up !== document.body; up = up.parentElement) {
      const style = getComputedStyle(up);
      if (style.display === "contents") continue;
      const r = up.getBoundingClientRect();
      const box = up === one ? "its own box" : where(up);
      const side = Math.round(Math.max(r.left - b.left, b.right - r.right) - 2);
      const down = Math.round(Math.max(r.top - b.top, b.bottom - r.bottom) - 3);
      if (side > 0 && style.overflowX === "visible") return `runs past ${box} sideways by ${side} px`;
      if (side > 0 && scrolls(style.overflowX) && !control && !up.closest("pre")) return `makes ${box} scroll sideways by ${side} px`;
      if (side > 0 && !scrolls(style.overflowX) && style.textOverflow !== "ellipsis") return `cut sideways without "…" by ${box} by ${side} px`;
      if (down > 0 && style.overflowY === "visible") return `runs past ${box} down by ${down} px`;
      if (down > 0 && !scrolls(style.overflowY) && ["none", ""].includes(style.getPropertyValue("-webkit-line-clamp")) && !dots(up)) return `cut down without "…" by ${box} by ${down} px`;
      if (style.overflowX !== "visible" || style.overflowY !== "visible" || /absolute|fixed/.test(style.position)) return null;
    }
    return null;
  };
  /** What of a box its clipping ancestors show. */
  const seen = (one: Element, b: Box): Box => {
    let left = b;
    for (let up: Element | null = one; up && up !== document.body; up = up.parentElement) {
      const style = getComputedStyle(up);
      if (style.overflowX !== "visible" || style.overflowY !== "visible") left = meet(left, up.getBoundingClientRect());
      if (/fixed/.test(style.position)) break;
    }
    return left;
  };
  /** The boxes of an element's own text's words: a line's last space hangs past its box under pre-wrap (a chat
   * message, a cut field's copy), drawn as nothing, so it is never measured. */
  const words = (one: Element): Box[] => [...one.childNodes].filter((node) => node.nodeType === 3 && node.textContent!.trim()).flatMap((node) => {
    const runs = [...node.textContent!.matchAll(/\S+/g)];
    return runs.flatMap((run) => {
      const range = document.createRange();
      range.setStart(node, run.index!);
      range.setEnd(node, run.index! + run[0].length);
      return [...range.getClientRects()];
    });
  }).filter((r) => r.width > 0.5 && r.height > 0.5);
  return { W, H, CONTROLS, roots, all, shown, name, held, union, meet, where, layer, scrolls, dots, placed, seen, words };
}
type Kit = ReturnType<typeof layoutKit>;

/** Sets `layoutKit`'s measures on the page as it is now (a page drawn anew has none). */
async function installKit(page: Page): Promise<void> {
  await page.evaluate(`window.sweepKit = (${layoutKit.toString()})(); 0`);
}

/**
 * What is wrong with the page's layout as it is now, a line each: wider than the window, a control outside it, a
 * dialog's text or control under 8 px from its edge, an icon off its label's line by over 1.5 px.
 */
async function lookLayout(page: Page, part?: string): Promise<string[]> {
  await installKit(page);
  const found = await page.evaluate((part) => {
    const { W, H, CONTROLS, roots: rootsOf, all: allOf, shown, name, held } = (window as unknown as { sweepKit: Kit }).sweepKit;
    const roots = rootsOf(part);
    const all = (selector: string) => allOf(part, selector);
    const found: string[] = [];
    if (document.documentElement.scrollWidth > W) found.push(`page ${document.documentElement.scrollWidth} px wide`);
    for (const one of all(CONTROLS)) {
      if (!shown(one)) continue;
      const r = one.getBoundingClientRect();
      if (getComputedStyle(one).position === "fixed" && r.left >= W) continue;
      const across = (r.right > W + 1 || r.left < -1) && !held(one, "overflowX");
      const down = one.closest("dialog[open], [role=menu]") && r.bottom > H + 1 && !held(one, "overflowY");
      if (across || down) found.push(`outside the window: ${name(one)} at ${Math.round(r.left)}..${Math.round(r.right)}, ${Math.round(r.bottom)}`);
    }
    // A dialog's text and controls keep off its edge (fix 10 of milestone 246): at least 8 px from its left and right sides.
    for (const box of [...document.querySelectorAll("dialog[open]")].filter((one) => roots.some((root) => root === one || root.contains(one)))) {
      const edge = box.getBoundingClientRect();
      const words = (one: Element) => [...one.childNodes].some((node) => node.nodeType === 3 && node.textContent!.trim());
      for (const one of box.querySelectorAll(`${CONTROLS}, *`)) {
        if (!shown(one) || one.closest(".sr, .visually-hidden") || (!one.matches(CONTROLS) && !words(one))) continue;
        // What is drawn: a text cut by a box that clips it (`.pic-chat`'s "…") ends at that box's side.
        const r = one.getBoundingClientRect();
        let [left, right] = [r.left, r.right];
        for (let up = one.parentElement; up && up !== box; up = up.parentElement) {
          const s = getComputedStyle(up);
          if (s.overflowX === "visible" || s.textOverflow !== "ellipsis") continue;
          const u = up.getBoundingClientRect();
          [left, right] = [Math.max(left, u.left), Math.min(right, u.right)];
        }
        if (left - edge.left < 8 || edge.right - right < 8) found.push(`touches its dialog's edge: ${name(one)} at ${Math.round(left - edge.left)}..${Math.round(edge.right - right)}`);
      }
    }
    // An icon beside a label is centred on the label's line (fix 11 of milestone 246): the icon box's middle within 1.5 px of the text's.
    for (const one of document.querySelectorAll("button, a, [role=button], .textbtn")) {
      if (!shown(one) || !roots.some((root) => root === one || root.contains(one))) continue;
      const mark = [...one.children].find((part) => part.tagName.toLowerCase() === "svg");
      const word = [...one.childNodes].find((node) => node.nodeType === 3 && node.textContent!.trim());
      if (!mark || !word) continue;
      const text = document.createRange();
      text.selectNodeContents(word);
      const t = text.getBoundingClientRect();
      const m = mark.getBoundingClientRect();
      if (Math.abs((m.top + m.bottom) / 2 - (t.top + t.bottom) / 2) > 1.5) found.push(`icon not centred on its label: ${name(one)} off by ${Math.round(((m.top + m.bottom) - (t.top + t.bottom)) * 5) / 10}`);
    }
    return found;
  }, part ?? null);
  return [...new Set([...found, ...(PLACES.has(page) ? await lookPlaces(page, part) : [])])];
}

/**
 * A text and a control stay in their place (milestone 248, on the pages `PLACES` holds): each text node's
 * lines (Range.getClientRects) and each control's box end inside their own element and every box it sits in, up to
 * the first that scrolls or is placed apart (absolute, fixed); a control itself placed apart (a tile's corner ×, a
 * slider's 44 px reach over its track) is placed on purpose, only what it lies over counts. A box that clips (overflow hidden or clip) may cut
 * them only when it cuts with "…" (text-overflow: ellipsis sideways, line-clamp down); a box that scrolls may hold
 * a text past its edge down, never sideways (a `pre` may; controls may, a row of them scrolls). A field's words
 * wider or taller than it is, while not written in, are cut with "…" (text-overflow, or a "…" its box adds by
 * ::after) or scroll. No text or control lies over another that is neither its ancestor nor its descendant, each
 * cut to what its clipping boxes show (a text's own box among them); pictures drop out, and an open menu, popover,
 * dialog or tip, a sticky bar, and a box laid over the page (absolute or fixed with a z-index above 0, as the chat's
 * panel as a sheet under 960 px) is a layer, compared only within itself; an empty button placed absolute or fixed
 * (a cover that picks, as `.pic-choose`) is no part. Hover-only tools (opacity 0) count as shown. Glyphs may stand
 * 3 px above or below their box, so a field's words cut down by up to 3 px (an input's line within its height)
 * pass; a box may stand 2 px past a side (the Fields list's mark lies over its rail).
 * A finding names the place as `tag.class` of the part and its two nearest ancestors with a class, no words.
 */
async function lookPlaces(page: Page, part?: string): Promise<string[]> {
  return page.evaluate((part) => {
    const { CONTROLS, all: allOf, shown, union, meet, where, layer, scrolls, dots, placed, seen, words } = (window as unknown as { sweepKit: Kit }).sweepKit;
    const all = (selector: string) => allOf(part, selector);
    const found: string[] = [];
    const parts: { one: Element; lines: Box[]; all: Box; layer: Element | null }[] = [];
    for (const one of all("*")) {
      if (!shown(one) || one.closest("svg, .sr, .visually-hidden, [aria-hidden=true]")) continue;
      const control = one.matches(CONTROLS) && !one.matches("input[type=checkbox], input[type=radio]");
      const lines = control ? [one.getBoundingClientRect()] : words(one);
      if (!lines.length) continue;
      const wrong = placed(one, union(lines), control);
      if (wrong) found.push(`out of its place: ${where(one)} ${wrong}`);
      if (one.matches("input:not([type]), input[type=text], input[type=search], input[type=url], input[type=email], textarea") && document.activeElement !== one) {
        // A cut field (text-fit.ts's `.fit-box`) not written in shows its copy, clamped with "…", over its own
        // words drawn transparent: the words seen are the copy's, so the copy is what is measured. Sideways, the copy's
        // words themselves (`words`): its scrollWidth, or a range over all its text, runs a few px past its box by the
        // clamp's "…" or a line's hanging space while every word is inside.
        const copy = one.parentElement?.matches(".fit-box") ? one.parentElement.querySelector<HTMLElement>(":scope > .fit-copy") : null;
        const field = copy && getComputedStyle(copy).visibility === "visible" ? copy : (one as HTMLElement);
        const style = getComputedStyle(field);
        const past = (node: HTMLElement) => {
          const box = node.getBoundingClientRect();
          return Math.max(0, ...words(node).map((r) => Math.max(r.right - box.right, box.left - r.left)));
        };
        const side = Math.round(field === copy ? past(copy) : field.scrollWidth - field.clientWidth);
        const down = Math.round(field.scrollHeight - field.clientHeight);
        const clamped = style.webkitLineClamp !== "none" && style.webkitLineClamp !== "";
        if (side > 1 && !scrolls(style.overflowX) && style.textOverflow !== "ellipsis") found.push(`out of its place: ${where(one)} its words cut sideways without "…" by ${side} px`);
        if (down > 3 && !scrolls(style.overflowY) && !clamped && !dots(field)) found.push(`out of its place: ${where(one)} its words cut down without "…" by ${down} px`);
      }
      if (one.matches("img, video, canvas")) continue;
      if (control && one.matches("button, [role=button]") && !one.childElementCount && !one.textContent!.trim() && /absolute|fixed/.test(getComputedStyle(one).position)) continue;
      const kept = lines.map((line) => seen(one, line)).filter((line) => line.right - line.left > 2 && line.bottom - line.top > 2);
      if (kept.length) parts.push({ one, lines: kept, all: union(kept), layer: layer(one) });
    }
    for (let a = 0; a < parts.length; a++) {
      for (let b = a + 1; b < parts.length; b++) {
        const [one, other] = [parts[a], parts[b]];
        const both = meet(one.all, other.all);
        if (both.right - both.left <= 2 || both.bottom - both.top <= 2 || one.layer !== other.layer) continue;
        if (one.one.contains(other.one) || other.one.contains(one.one)) continue;
        const over = one.lines.flatMap((m) => other.lines.map((t) => meet(m, t))).find((m) => m.right - m.left > 2 && m.bottom - m.top > 2);
        if (over) found.push(`over another part: ${where(one.one)} and ${where(other.one)} by ${Math.round(over.right - over.left)}x${Math.round(over.bottom - over.top)} px`);
      }
    }
    return [...new Set(found)];
  }, part ?? null);
}

/** What `look` finds in the words: English in German, and contrast under 4.5. */
async function lookText(page: Page, english: string[] | null, part?: string): Promise<string[]> {
  return page.evaluate(([english, part]) => {
    const roots = part ? [...document.querySelectorAll(part)] : [document.body];
    const all = (selector: string) => roots.flatMap((root) => [...root.querySelectorAll(selector)]);
    const found: string[] = [];
    const shown = (one: Element) => {
      const r = one.getBoundingClientRect();
      return r.width > 1 && r.height > 1 && getComputedStyle(one).visibility !== "hidden";
    };
    const name = (one: Element) => {
      const cls = typeof one.className === "string" && one.className ? `.${one.className.trim().split(/\s+/).slice(0, 2).join(".")}` : "";
      const words = (one.getAttribute("aria-label") || one.textContent || "").trim().replace(/\s+/g, " ").slice(0, 30);
      return `${one.tagName.toLowerCase()}${cls}${words ? ` "${words}"` : ""}`;
    };
    const paint = document.createElement("canvas").getContext("2d", { willReadFrequently: true })!;
    const rgba = (colour: string) => {
      paint.clearRect(0, 0, 1, 1);
      paint.fillStyle = "#000";
      paint.fillStyle = colour;
      paint.fillRect(0, 0, 1, 1);
      const [r, g, b, a] = paint.getImageData(0, 0, 1, 1).data;
      return [r, g, b, a / 255];
    };
    const over = (top: number[], under: number[]) => [0, 1, 2].map((i) => top[i] * top[3] + under[i] * (1 - top[3])).concat(1);
    const light = (c: number[]) => {
      const [r, g, b] = c.slice(0, 3).map((v) => (v / 255 <= 0.04045 ? v / 255 / 12.92 : ((v / 255 + 0.055) / 1.055) ** 2.4));
      return 0.2126 * r + 0.7152 * g + 0.0722 * b;
    };
    /** The background drawn under `one`, or null over a picture or gradient. */
    const grounds = new Map<Element, number[] | null>();
    const ground = (one: Element): number[] | null => {
      if (grounds.has(one)) return grounds.get(one)!;
      const layers: number[][] = [];
      for (let up: Element | null = one; up; up = up.parentElement) {
        const style = getComputedStyle(up);
        if (style.backgroundImage !== "none") return null;
        const colour = rgba(style.backgroundColor);
        if (colour[3] > 0) layers.push(colour);
        if (colour[3] >= 1) break;
      }
      const under = layers.reduceRight((under, top) => over(top, under), rgba("Canvas"));
      grounds.set(one, under);
      return under;
    };
    const opacities = new Map<Element, number>();
    const opacity = (one: Element | null): number => {
      if (!one) return 1;
      if (!opacities.has(one)) opacities.set(one, Number(getComputedStyle(one).opacity) * opacity(one.parentElement));
      return opacities.get(one)!;
    };
    for (const one of all("*")) {
      if (english === null && one.closest("svg")) continue;
      const own = [...one.childNodes].filter((node) => node.nodeType === Node.TEXT_NODE).map((node) => node.textContent ?? "").join("").trim().replace(/\s+/g, " ");
      const said = [one.getAttribute("aria-label"), one.getAttribute("title"), one.getAttribute("placeholder")].filter(Boolean) as string[];
      // Words marked as another language than the page's (a language named in its own words) are not the app's.
      const foreign = one.closest("[lang]") !== document.documentElement;
      if (english && !foreign && shown(one)) for (const text of [own, ...said]) if (text && english.includes(text)) found.push(`English in German: "${text.slice(0, 60)}" in ${name(one)}`);
      if (!own || !shown(one) || one.closest("[disabled], [aria-disabled=true], svg")) continue;
      const style = getComputedStyle(one);
      const size = parseFloat(style.fontSize);
      if (size >= 24 || (size >= 18.66 && Number(style.fontWeight) >= 700)) continue;
      const under = ground(one);
      if (!under) continue;
      const seen = opacity(one);
      const text = rgba(style.color);
      if (seen === 0) continue;
      text[3] *= seen;
      const [a, b] = [light(over(text, under)), light(under)];
      const ratio = (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
      if (ratio < 4.5) found.push(`contrast ${ratio.toFixed(2)}: ${name(one)}`);
    }
    return [...new Set(found)];
  }, [english, part ?? null] as const);
}

/**
 * What is wrong with the page's layout and words: `lookLayout`'s and, on PLACES pages, `lookPlaces`' findings; small
 * text under contrast 4.5 (WCAG's large text, 24 px or 18.66 px bold, is left out, as are disabled controls), and in
 * German an English text of en*.ftl (`english`), but in words marked another `lang`.
 */
export async function look(page: Page, english: string[] | null, part?: string): Promise<string[]> {
  return [...new Set([...(await lookLayout(page, part)), ...(await lookText(page, english, part))])];
}

/** The ids `seed` made, for `addresses`. */
export interface Seeded { card: number; chat: number; plain: number; lorebook: number; entry: string; prompt: number }

/**
 * One of everything: a card with its lorebook and its chat, which has a memory (18 messages and one reply the helper remembers
 * from), a document attached and a tool the model wrote; two archived chats with more pictures than its page's row holds; a chat without a character, a lorebook with an entry
 * and a persona. The provider is stored first, so no screen leads to first run; with `long` it is named long.
 */
export async function seed(page: Page, request: APIRequestContext, api: FakeProvider, long?: Texts): Promise<Seeded> {
  // Each text a user writes or a card brings: as it is, or long (`long`, the long sweep's texts) after its short words.
  const t = (short: string, most?: number) => (long ? long(short, most) : short);
  const ok = async (response: Promise<{ status(): number; json(): Promise<any>; text(): Promise<string> }>) => {
    const done = await response;
    expect(done.status(), await done.text()).toBeLessThan(300);
    return done.json().catch(() => null);
  };
  await ok(request.put("/api/provider", { data: { base_url: api.url, model: "tide-1", api_key: "sk-test", sampling: {} } }));
  if (long) {
    // The provider's name, as its row and the model pickers show it.
    const [first] = (await ok(request.get("/api/provider-list"))).providers as { id: number }[];
    await ok(request.patch(`/api/provider-list/${first.id}`, { data: { base_url: api.url, name: t("Tide", 60) } }));
  }
  api.models(["tide-1", long ? t("tide-2", 200) : "tide-2"]);
  const texts = long ? {
    description: t("Mira keeps the light."), personality: t("Calm."), scenario: t("A storm."), mes_example: t("<START>\n{{char}}: The lamp."),
    creator_notes: t("Notes."), system_prompt: t("Stay in the story."), post_history_instructions: t("Be brief."), creator: t("Ana"),
    character_version: t("1", 60), alternate_greetings: [t("The sea is calm.")], tags: [t("coast", 80), t("lamp", 80), t("night", 80)],
  } : {};
  const mira = await ok(request.post("/api/cards", { data: cardFile({ name: t("Mira", 200), first_mes: t("The lamp is lit."), ...texts, character_book: { name: t("Lighthouse", 64), entries: [{ name: long ? t("Lamp", 64) : undefined, keys: [t("lamp", 64)], content: t("The lamp burns oil."), enabled: true, insertion_order: 0, id: 0 }] } }) }));
  const chat = await chatWith(request, mira.card_id);
  if (long) {
    await ok(request.put(`/api/chats/${chat}/title`, { data: { title: t("Mira", 100) } }));
    await ok(request.put("/api/account", { data: { name: t("Ada", 40) } }));
    // A summary is only edited on a described card: the fake worker answers the classifier, the writer and the needs.
    const classified = { verdict: "classified", characters: [{ name: "Mira", gender: "female", age: "adult" }], pairing: "unspecified", engine: "comfort", multi_mode: false, per_greeting: [], frame: "neighbor", frame_display: "neighbor", rating: "sfw", content_flags: [], archetype: ["keeper"], mechanism: "keeps the light" };
    api.next([JSON.stringify(classified)]);
    api.next([JSON.stringify({ title: t("The Keeper", 100), logline: t("She keeps the light."), summary: t("Mira keeps a lighthouse.") })]);
    api.next([JSON.stringify({ verdict: "classified", needs: [{ need: "keep_company", quote: "", level: 0 }] })]);
    await ok(request.post("/api/describe"));
    await expect.poll(async () => (await (await request.get(`/api/cards/${mira.card_id}`)).json()).summary, { timeout: 20_000 }).toBeTruthy();
    await ok(request.put(`/api/cards/${mira.card_id}/summary`, { data: { summary: t("A keeper of a lighthouse.") } }));
    const edit = await ok(request.get(`/api/cards/${mira.card_id}/edit`));
    // The modes' names are the user's words: never an English text of the app's (en*.ftl's "Roleplay"), which the
    // German sweep's English check would take for an untranslated label when the seed keeps the short text.
    await ok(request.put(`/api/cards/${mira.card_id}/edit`, { data: { ...edit, modes: [t("Lamp watch", 80), t("Sea guide", 80)] } }));
    await setSettings(request, { plain_prompt: t("Answer plainly."), tools: { excluded_names: t("shell", 400) } });
    await ok(request.post("/api/presets", { data: { name: t("Calm", 60) } }));
  }
  const plain = (await ok(request.post("/api/chats", { data: { characters: [] } }))).chat.id;
  const lorebook = (await ok(request.post("/api/lorebooks/new", { data: { name: t("Harbour Lore", 64) } }))).id;
  const entry = (await ok(request.post(`/api/lorebooks/${lorebook}/entries`, { data: { name: t("Gulls", 64), keywords: [t("birds", 64)], content: t("They steal chips.") } }))).reference;
  await ok(request.post("/api/personas", { data: { name: t("Ada", 64), description: t("A keeper of the light.") } }));
  for (let n = 2; n <= 18; n++) await ok(request.post(`/api/chats/${chat}/messages`, { data: { content: t(`Message ${n}.`) } }));
  await ok(request.put(`/api/chats/${chat}/reply`, { data: { reply_length: 350, code_mode: true } }));

  await page.goto(`/#/chats/${chat}`);
  const field = composer(page);
  api.remembers(`PRESENT: Mira, User\nFACTS:\nuser | sister | ${t("The user's sister is called Ana.", 400)} | personal | Mira | current\nEVENTS:`);
  api.calls("make_tool", { name: "word_count", description: t("Counts the words of a text.", 300), parameters: { type: "object", properties: { text: { type: "string" } } }, code: "export default function word_count({ text }) {\n  return text.trim().split(/\\s+/).length;\n}" });
  api.calls("word_count", { text: "the lamp is lit" });
  api.next([long ? long("It has four words.") : "It has four words."]);
  await field.fill(t("My sister Ana comes tonight. How many words are in “the lamp is lit”?"));
  await field.press("Enter");
  await page.locator(".tool-ask").getByRole("button", { name: "Allow" }).click();
  await expect(messages(page).last()).toContainText("It has four words.");
  await expect.poll(async () => JSON.stringify(await (await request.get("/api/memories")).json())).toContain("Ana");
  api.remembers(NOTHING);
  const chooser = page.waitForEvent("filechooser");
  await page.getByRole("button", { name: "Attach, or let the AI write" }).click();
  await menuItem(page, "Attach picture or document").click();
  await (await chooser).setFiles({ name: `${t("Coast notes", 190)}.txt`, mimeType: "text/plain", buffer: Buffer.from("The tide turns at nine.") });
  await expect.poll(async () => JSON.stringify(await (await request.get("/api/documents")).json())).toContain("Coast notes");
  // Archived, and drawn at a provider deleted after, so no other screen changes.
  await ok(setImages(request, { model: "gpt-image-1", base_url: api.url, api_key: "sk-images" }));
  api.paints(pictureFile([832, 1216]));
  for (const count of [9, 1]) {
    const drawn = await chatWith(request, mira.card_id);
    for (let n = 0; n < count; n++) {
      api.next(["a lighthouse, storm"]);
      await ok(request.post(`/api/chats/${drawn}/picture`, { data: {} }));
    }
    await ok(request.patch(`/api/chats/${drawn}`, { data: { archived: true } }));
  }
  const offered = (await ok(request.get("/api/provider-list"))).providers as { id: number }[];
  await ok(request.delete(`/api/provider-list/${Math.max(...offered.map(({ id }) => id))}`));
  const prompt = (await ok(request.post("/api/prompt-presets", { data: { name: t("Story", 60) } }))).id as number;
  if (long) {
    const preset = await ok(request.post(`/api/prompt-presets/${prompt}/entries`, { data: { name: t("Scene", 100) } }));
    const added = (preset.entries as { id: number; name: string }[]).find(({ name }) => name.startsWith("Scene"))!;
    await ok(request.patch(`/api/prompt-presets/${prompt}/entries/${added.id}`, { data: { entry: { ...added, text: t("Set the scene in the lighthouse.") } } }));
  }
  return { card: mira.card_id, chat, plain, lorebook, entry, prompt };
}

/**
 * Every screen of web/src/main.ts's `screen`, by a short name; the coding task is the one `taskRoute` answers. Not
 * swept apart: `#/library/3/character/1`, `#/library/3/edit` and `#/library/3/edit/1`, old addresses that open the
 * card's page ("card"), and `#/library/3/lorebook.x`, the card's lorebook page for another of its books.
 */
export const addresses = (ids: Seeded): Record<string, string> => ({
  chats: "/#/chats",
  companion: "/#/companion",
  chat: `/#/chats/${ids.chat}`,
  "chat without a character": `/#/chats/${ids.plain}`,
  "coding task": `/#/chats/${ids.chat}/tasks/7`,
  library: "/#/library",
  card: `/#/library/${ids.card}`,
  "card's lorebook": `/#/library/${ids.card}/lorebook`,
  "new card": "/#/library/new",
  lorebooks: "/#/library/lorebooks",
  lorebook: `/#/library/lorebooks/${ids.lorebook}`,
  "lorebook entry": `/#/library/lorebooks/${ids.lorebook}/${ids.entry}`,
  prompts: "/#/library/prompts",
  prompt: `/#/library/prompts/${ids.prompt}`,
  personas: "/#/library/personas",
  memories: "/#/knowledge/memories",
  documents: "/#/knowledge/documents",
  generator: "/#/generator",
  interview: "/#/interview",
  profile: "/#/account/profile",
  server: "/#/account/server",
  settings: "/#/settings",
  trash: "/#/settings/trash",
  advanced: "/#/settings/advanced",
  providers: "/#/settings/providers",
  css: "/#/settings/advanced/css",
  "written tools": "/#/settings/tools/written",
  "coding team": "/#/settings/tools/coding",
  about: "/#/settings/about",
  voices: "/#/settings/voices",
  setup: "/#/setup",
});

/**
 * A coding task needs a team run, which no test has, so the page is answered one task (as spec 53 does): two
 * steps done, the verdict and one changed file.
 */
export async function taskRoute(page: Page, chat: number, long?: Texts): Promise<void> {
  const t = (short: string, most?: number) => (long ? long(short, most) : short);
  const at = "2026-11-16T10:00:00Z";
  const step = (id: number, who: object, what: object, detail: object) => ({ id, who, what, detail, state: "done", output: [], files: [], checkpoint: null, undone: false, started_at: at, ended_at: at });
  const task = {
    id: 7, chat_id: chat, chat_title: t("Mira", 100), message_id: 3, goal: t("Add an export of chats as Markdown"), folder: t("C:\Projects\harbour", 260),
    crew: { team: "balanced", workers: 1, audit: "end", planner_model: "tide-1", worker_model: "tide-1", auditor_model: "tide-1", permissions: { read: "allow", write: "allow", commands: "ask", install: "ask", web: "never" } },
    state: "done", planned: 1, verdict: { passed: true, tests_passed: 4, tests_total: 4, failures: [], notes: t("") }, error: null, started_at: at, ended_at: at,
    steps: [step(1, { role: "planner" }, { code: "planned", steps: 1 }, { code: "show_plan" }), step(2, { role: "auditor" }, { code: "verdict", passed: true, tests_passed: 4, tests_total: 4 }, { code: "none" })],
    files: [{ path: t("src/export/markdown.ts", 260), added: 24, removed: 0, diff: "" }],
    ask: null,
  };
  await page.route("**/api/coding/tasks/7", (route) => route.fulfill({ json: task }));
}

/** `look` at every width and scheme, each finding named by where it was seen; a picture of the first state with one.
 * `open` opens the part again at each width: a width where its button is not there is left out, one where it does
 * not open is a finding. */
export async function sweep(page: Page, settle: () => Promise<void>, english: string[] | null, widths: readonly number[], schemes: readonly Scheme[], open?: () => Promise<Opened>, part?: string): Promise<{ found: string[]; picture?: Buffer }> {
  const found: string[] = [];
  let picture: Buffer | undefined;
  for (const width of widths) {
    await page.setViewportSize({ width, height: 900 });
    const state = open ? await open() : "open";
    if (state === "gone") continue;
    if (state === "shut") {
      found.push(`${width}: did not open`);
      continue;
    }
    await settle();
    for (const colorScheme of schemes) {
      await page.emulateMedia({ colorScheme });
      const seen = await look(page, english, part);
      found.push(...seen.map((line) => `${width} ${colorScheme}: ${line}`));
      if (seen.length && !picture) picture = await page.screenshot();
    }
  }
  return { found, picture };
}

/**
 * What a click must never be tried on in the sweep, at a word's start (not inside a path): it removes data (delete,
 * remove, empty, clear, discard, reset, undo, restore, leave, sign out), sends or asks the provider (send, write again,
 * regenerat, generat, make, continue, describe, retry, test, check, speak, listen, play, try, record), moves a flow on (next,
 * start, allow, deny, switch, quit), or reaches outside (download, install, update, import, export, copy). A label is
 * read to its first ":" or " · ": what follows names the item (a menu's "Provider menu: edit, remove").
 */
const DENY = /(?<![\p{L}/])(delete|remove|send|stop|write again|regenerat|make|try|continue|describe|next|download|restore|empty|sign out|log out|reset|undo|install|update|import|export|record|play|listen|speak|leave|clear|discard|copy|start|retry|test|check|generat|allow|deny|quit|switch)/iu;
const head = (label: string) => label.split(/:| · /)[0];
const escaped = (text: string) => text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
/** DENY for a screen in German: also the German of each short English text it names (de.ftl's text of the same key). */
function denies(german: boolean): (label: string) => boolean {
  if (!german) return (label) => DENY.test(head(label));
  const de = ftl("de");
  // A placeable (`{ $name }`) stands for any words: "Try { $name }" is "{ $name } anhören".
  const words = [...ftl("en")].filter(([key, text]) => DENY.test(text) && text.replace(/\{[^}]*\}/g, "").trim().split(/\s+/).length <= 3 && /\p{L}/u.test((de.get(key) ?? "").replace(/\{[^}]*\}/g, ""))).map(([key]) => de.get(key)!.split(/\{[^}]*\}/).map(escaped).join(".+"));
  const also = new RegExp(`(?<!\\p{L})(${words.join("|")})(?!\\p{L})`, "iu");
  return (label) => DENY.test(head(label)) || also.test(head(label));
}
/** What shows that a click opened something: a dialog, a menu, a sheet; else its button now expanded (a panel). */
const WINDOW = "dialog[open], [role=menu], [role=dialog]:not(dialog)";
/** Where a part is: open, not opened by its button (`shut`), or its button not on the screen at this width (`gone`). */
type Opened = "open" | "shut" | "gone";

/**
 * Tries each button of the screen at `address` (in `#view`, and `#titlebar`, `#topbar` when `shell`), but those
 * DENY names (in German also by its German words), and of those named alike the first; each that opens a dialog, menu, sheet or panel is swept as the screen is (`sweep`, opened again at
 * each width, as a menu closes then, by its button found again by its words), and closed by Escape, else by loading the address again.
 * A part is open only where the click made it so: a window shown, or its button `aria-expanded` (the rail's fold button is so on every screen).
 */
export async function openers(page: Page, settle: () => Promise<void>, address: string, english: string[] | null, widths: readonly number[], schemes: readonly Scheme[], shell = false): Promise<{ found: string[]; picture?: Buffer; tried: string[]; denied: string[]; rest: string[] }> {
  const scope = shell ? "#view, #titlebar, #topbar" : "#view";
  const candidates = page.locator(`:is(${scope}) :is(button, summary, [role=button]):visible`);
  // A button is known by its words, else its label: the "Licence" of each row, the "Edit" of each field, open the same
  // part; a line's name (`.row-link`) opens that line's item, the same part for every line of a list; a picture's name holds how long ago it was made, which moves on.
  const key = (all: Element[]) => all.map((one) => (one.matches(".row-link") ? "a line's name" : one.matches(".box-pic") ? "a chat's picture" : ((one.textContent || "").trim() || one.getAttribute("aria-label") || "").trim().replace(/\s+/g, " ")));
  const deny = denies(english !== null);
  const names = await candidates.evaluateAll(key);
  const found: string[] = [];
  let picture: Buffer | undefined;
  const tried: string[] = [];
  const denied = names.filter((label, at) => label && deny(label) && names.indexOf(label) === at);
  // The button of `label` as the screen is now: the topbar comes before #view where the window is narrow.
  const button = async (label: string) => {
    const at = (await candidates.evaluateAll(key)).indexOf(label);
    return at < 0 ? null : candidates.nth(at);
  };
  const windows = page.locator(WINDOW).locator("visible=true");
  // The list of chats' "Select" opens no part: it picks on the page itself, until Escape.
  const isOpen = async (label: string) => (await windows.count()) > 0 || (await page.locator("#view .picking").count()) > 0 || (await (await button(label))?.getAttribute("aria-expanded")) === "true";
  const back = async (label: string) => {
    for (let n = 0; n < 2 && (await isOpen(label)); n++) await page.keyboard.press("Escape");
    if ((await isOpen(label)) || !page.url().endsWith(address.slice(1))) {
      // A goto to another hash is no load: its screen's requests end before the reload, which would leave them unreported.
      await page.goto(address);
      await settle();
      await page.reload();
    }
    await settle();
  };
  for (const [at, label] of names.entries()) {
    try {
    // A button named as one before it (the "…" of each line of a list) opens the same part: the first stands for all.
    if (!label || deny(label) || names.indexOf(label) < at) continue;
    const open = async (): Promise<Opened> => {
      if (await isOpen(label)) return "open";
      const named = await button(label);
      if (!named) return "gone";
      // Brought into view first, its scroll's event past (it fires at the next frame): a menu that places itself in the
      // window closes when what its button stands in scrolls, so the click's own scrolling would shut it at once.
      await named.scrollIntoViewIfNeeded({ timeout: 2000 }).catch(() => null);
      await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
      await named.click({ timeout: 2000 }).catch(() => null);
      await settle();
      return (await isOpen(label)) ? "open" : "shut";
    };
    await page.setViewportSize({ width: widths[0], height: 900 });
    if ((await isOpen(label)) || (await open()) !== "open") {
      await back(label);
      continue;
    }
    tried.push(label);
    // What opened is measured, and the page's width; a panel (a button expanded) is measured with its screen.
    const part = (await windows.count()) ? WINDOW : undefined;
    const swept = await sweep(page, settle, english, widths, schemes, open, part);
    found.push(...swept.found.map((line) => `"${label}" open: ${line}`));
    picture ??= swept.picture;
    await back(label);
    } catch (error) {
      throw new Error(`the button "${label}": ${error instanceof Error ? error.message : String(error)}`);
    }
  }
  const rest = names.filter((label, at) => names.indexOf(label) === at && !tried.includes(label) && !denied.includes(label));
  return { found, picture, tried, denied, rest };
}

/** The screens of each sweep spec, so each file of them runs near the others' time; together they are `addresses`. */
export const AREAS = {
  chats: ["chats", "companion", "chat", "chat without a character", "coding task", "personas", "memories", "documents", "generator", "interview"],
  library: ["library", "card", "card's lorebook", "new card", "lorebooks", "lorebook", "lorebook entry", "prompts", "prompt", "setup", "profile", "server"],
  settings: ["settings", "trash", "advanced", "providers", "css", "written tools", "coding team", "about", "voices"],
} as const;

/**
 * A sweep spec: one of everything seeded on the file's own server, then each screen named a test, swept at every
 * width in light and dark, with each part its buttons open (`openers`); in German, when `german`, with the English
 * texts of en*.ftl looked for. `#/companion` turns into the list of chats under the window that picks the companion:
 * that window is swept with the screen, the list's buttons are under "chats". A picture is attached only to a screen
 * with a finding. Debug: SWEEP_ONLY=<names,> sweeps only those; SWEEP_OUT=<file> writes the findings (and in
 * `<file>.tried` the buttons whose parts each screen opened, those DENY names and those that opened nothing) instead of failing.
 * With a `long` seed every text `seed` writes is long (e2e/long-text.ts) of that seed (SWEEP_SEED overrides it), and a
 * failure names the seed to run it again.
 */
export function sweepSpec(names: readonly string[], german: boolean, longSeed?: number, look?: SweepLook): void {
  test.describe.configure({ mode: "serial" });
  let api: FakeProvider;
  let ids: Seeded;
  const long = longSeed !== undefined;
  const seedNo = runSeed(longSeed);
  const said = long ? `long texts of SWEEP_SEED=${seedNo}${look ? `, look ${look}` : ""}` : undefined;
  const texts = german ? Array.from(english()) : null;
  let theme = "";
  test.beforeAll(async ({ browser, request }) => {
    api = await startFakeProvider();
    const page = await browser.newPage();
    ids = await seed(page, request, api, long ? longTexts(seedNo) : undefined);
    if (look === "widest-font") {
      await page.goto("/");
      theme = await widestTheme(page);
    }
    await page.close();
    if (german) await setSettings(request, { app_language: "de" });
  });
  test.afterAll(() => api.close());
  test("the buttons the sweep never clicks", () => {
    const deny = denies(german);
    const never = german ? ["Löschen", "Senden", "Neu schreiben", "Weiter", "Eve anhören", "Den Charakter erstellen"] : ["Delete", "Send", "Write again", "Continue", "Next", "Try Eve", "Make the character"];
    const clicked = ["+", "src/export/chat.ts", "Provider menu: edit, remove", "Auditor · checks the work", "Attach"];
    expect([...never.filter((label) => !deny(label)), ...clicked.filter(deny)]).toEqual([]);
  });
  const only = process.env.SWEEP_ONLY?.split(",");
  const out = process.env.SWEEP_OUT;
  for (const name of names) {
    if (only && !only.includes(name)) continue;
    test(`the screen ${name}`, async ({ page }, info) => {
      const { problems, settle } = watch(page);
      PLACES.add(page);
      const widths = look === "large-compact" ? ([390, 320] as const) : long ? LONG_WIDTHS : WIDTHS;
      const schemes: readonly Scheme[] = look ? ["light"] : ["light", "dark"];
      if (look) await page.addInitScript(([theme, size]) => {
        if (theme) localStorage.setItem("theme", theme);
        if (!size) return;
        localStorage.setItem("density", "compact");
        // The script runs before the root exists: the text size is set as soon as it does.
        const sized = () => document.documentElement && (document.documentElement.style.fontSize = size);
        if (!sized()) new MutationObserver((_, watcher) => sized() && watcher.disconnect()).observe(document, { childList: true });
      }, [theme, look === "large-compact" ? LARGE_TEXT : ""] as const);
      await taskRoute(page, ids.chat, long ? longTexts(seedNo + 1) : undefined);
      await page.setViewportSize({ width: 1440, height: 900 });
      await page.goto(addresses(ids)[name]);
      await settle();
      const screen = await sweep(page, settle, texts, widths, schemes);
      const opened = name === "companion" ? { found: [], tried: [], denied: [], rest: [] } : await openers(page, settle, addresses(ids)[name], texts, widths, schemes, name === "chats");
      const found = [...screen.found, ...opened.found];
      const picture = screen.picture ?? ("picture" in opened ? opened.picture : undefined);
      if (picture) await info.attach(name, { body: picture, contentType: "image/png" });
      const named = `${german ? "de " : ""}${look ? `${look === "widest-font" ? theme : look} ` : ""}${name}`;
      if (out) appendFileSync(`${out}.tried`, `${named}: ${opened.tried.length} ${JSON.stringify(opened.tried)} denied ${JSON.stringify(opened.denied)} opened nothing ${JSON.stringify(opened.rest)}
`);
      if (out) appendFileSync(out, [...problems, ...found].map((line) => `${named}: ${line}
`).join(""));
      else expect([...problems, ...found], said).toEqual([]);
    });
  }
}
