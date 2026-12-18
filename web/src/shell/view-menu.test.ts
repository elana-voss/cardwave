// What the view menu decides, without a browser: its lines for a page of several views and of one, what choosing a
// view, a theme, Compact spacing or a set of message colours does to the page and to the menus, the side menus' keys,
// the wait before pointing elsewhere closes a side menu, at 600 px the side menu in the menu's place, and the menu
// kept inside the window as it narrows.
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { SMALL, type View } from "../dom";
import { showTextSet } from "../theme";
import { viewButton } from "./view-menu";

beforeEach(() => {
  localStorage.clear();
  delete document.documentElement.dataset.theme;
  delete document.documentElement.dataset.density;
  document.body.replaceChildren();
});

afterEach(() => {
  delete (SMALL as { matches?: boolean }).matches;
});

/** A page of the views List, Gallery and Discovery, List in use; `chosen` holds what was chosen. */
function library(chosen: string[]): View {
  let now = "list";
  return {
    node: document.createElement("div"),
    views: {
      heading: () => "Characters page",
      list: [
        ["list", "List"],
        ["gallery", "Gallery"],
        ["discovery", "Discovery"],
      ],
      now: () => now,
      choose: (name) => {
        now = name;
        chosen.push(name);
      },
    },
  };
}

const key = (at: Element, name: string) => at.dispatchEvent(new KeyboardEvent("keydown", { key: name, bubbles: true }));

/** The button made for `page`, put in the page and opened; a menu's lines as words or "—" for a rule, and the ticked ones. */
function opened(page: View | null) {
  const node = viewButton("btn", () => page);
  document.body.append(node);
  const button = node.firstElementChild as HTMLButtonElement;
  button.click();
  const [menu, side] = node.querySelectorAll<HTMLElement>("[role=menu]");
  const lines = (of = menu) => [...of.children].map((one) => (one.tagName === "HR" ? "—" : one.textContent));
  const ticked = (of = menu) => [...of.querySelectorAll("button")].filter((one) => one.ariaChecked === "true").map((one) => one.textContent);
  const line = (words: string, of = menu) => [...of.querySelectorAll<HTMLButtonElement>("button")].find((one) => one.textContent!.startsWith(words))!;
  const shown = () => !menu.hidden && !menu.parentElement!.hidden;
  return { button, menu, side, lines, ticked, line, shown };
}

test("a page of several views: its name, its views, a rule, App theme and Compact spacing, a rule and the message colours", () => {
  const { button, lines, ticked, side } = opened(library([]));
  expect(button.title).toBe("View");
  expect(lines()).toEqual(["Characters page", "List", "Gallery", "Discovery", "—", "App themeSystem", "Compact spacing", "—", "Chat message coloursGrey"]);
  expect(ticked()).toEqual(["List"]);
  expect(side.hidden).toBe(true);
});

test("a page of one view leaves out its name, the views and their rule", () => {
  const { lines } = opened({ node: document.createElement("div") });
  expect(lines()).toEqual(["App themeSystem", "Compact spacing", "—", "Chat message coloursGrey"]);
});

test("open while the window narrows, the menu is moved in again from the window's left edge", () => {
  Element.prototype.scrollIntoView = () => undefined;
  const { menu } = opened(library([]));
  vi.spyOn(menu, "getBoundingClientRect").mockReturnValue(new DOMRect(-58, 40, 232, 300));
  window.dispatchEvent(new Event("resize"));
  expect(menu.style.right).toBe("-62px");
});

test("a view chosen is the page's at once and closes the menu", () => {
  const chosen: string[] = [];
  const { line, button, ticked, shown } = opened(library(chosen));
  line("Gallery").click();
  expect(chosen).toEqual(["gallery"]);
  expect(shown()).toBe(false);
  button.click();
  expect(ticked()).toEqual(["Gallery"]);
});

test("App theme opens the eight themes beside the menu; one picked is set at once and both menus stay", () => {
  const { line, side, lines, ticked, shown } = opened(null);
  line("App theme").click();
  expect(side.hidden).toBe(false);
  expect(line("App theme").ariaExpanded).toBe("true");
  expect(lines(side)).toEqual(["System", "Light", "Dark", "Downtempo", "Outrun", "Retrowave", "Neon Wave dark", "Neon Wave light"]);
  expect(document.activeElement).toBe(line("System", side));
  line("Dark", side).click();
  expect(document.documentElement.dataset.theme).toBe("dark");
  expect(shown()).toBe(true);
  expect(side.hidden).toBe(false);
  expect(ticked(side)).toEqual(["Dark"]);
  expect(line("App theme").textContent).toBe("App themeDark");
  expect(document.activeElement).toBe(line("Dark", side));
});

test("keys: → opens a side menu, ↓ moves in it, ← returns to its line, Escape there and a second Escape closes all", () => {
  const { button, line, side, shown } = opened(null);
  line("Chat message colours").focus();
  key(line("Chat message colours"), "ArrowRight");
  expect(side.hidden).toBe(false);
  expect(document.activeElement).toBe(line("Grey", side));
  key(document.activeElement!, "ArrowDown");
  expect(document.activeElement).toBe(line("Off", side));
  key(document.activeElement!, "ArrowLeft");
  expect(side.hidden).toBe(true);
  expect(document.activeElement).toBe(line("Chat message colours"));
  key(line("Chat message colours"), "Enter");
  key(document.activeElement!, "Escape");
  expect(side.hidden).toBe(true);
  expect(shown()).toBe(true);
  key(document.activeElement!, "Escape");
  expect(shown()).toBe(false);
  expect(document.activeElement).toBe(button);
});

test("nothing chosen shows Grey on a chat's root; a stored Off, which the menu keeps, shows none", () => {
  const chat = document.createElement("div");
  showTextSet(chat);
  expect(chat.dataset.textSet).toBe("grey");
  const { line, side } = opened(null);
  line("Chat message colours").click();
  expect(line("Chat message colours").textContent).toBe("Chat message coloursGrey");
  line("Off", side).click();
  expect(localStorage.getItem("text-set")).toBe("off");
  expect(chat.dataset.textSet).toBeUndefined();
  const later = document.createElement("div");
  showTextSet(later);
  expect(later.dataset.textSet).toBeUndefined();
});

test("a set of message colours picked is kept and shown on a chat's root while it applies; Off shows none", () => {
  const chat = document.createElement("div");
  const other = document.createElement("div");
  let character = true;
  const followed = showTextSet(chat, () => character);
  showTextSet(other, () => false);
  const { line, side, lines } = opened(null);
  line("Chat message colours").click();
  expect(lines(side)).toEqual(["GreyOne soft grey, matched to the theme", "OffThe theme's own colours", "LightFor light themes", "DarkFor dark themes"]);
  line("Light", side).click();
  expect(chat.dataset.textSet).toBe("light");
  expect(other.dataset.textSet).toBeUndefined();
  expect(line("Chat message colours").textContent).toBe("Chat message coloursLight");
  character = false;
  followed.show();
  expect(chat.dataset.textSet).toBeUndefined();
  character = true;
  line("Off", side).click();
  expect(chat.dataset.textSet).toBeUndefined();
  line("Grey", side).click();
  expect(chat.dataset.textSet).toBe("grey");
  line("Dark", side).click();
  followed.stop();
  line("Light", side).click();
  expect(chat.dataset.textSet).toBe("dark");
});

test("Compact spacing turns with its switch, set at once, and the menu stays", () => {
  const { line, shown } = opened(null);
  line("Compact spacing").click();
  expect(document.documentElement.dataset.density).toBe("compact");
  expect(shown()).toBe(true);
  expect(line("Compact spacing").ariaChecked).toBe("true");
  line("Compact spacing").click();
  expect(document.documentElement.dataset.density).toBeUndefined();
  expect(line("Compact spacing").ariaChecked).toBe("false");
});

test("at 600 px the side menu takes the menu's place, its back line first, which returns to the menu", () => {
  Object.defineProperty(SMALL, "matches", { value: true, configurable: true });
  const { line, menu, side, lines } = opened(null);
  line("App theme").click();
  expect(menu.hidden).toBe(true);
  expect(side.classList.contains("vm-narrow")).toBe(true);
  expect(lines(side).slice(0, 3)).toEqual(["App theme", "—", "System"]);
  expect(document.activeElement).toBe(side.querySelector(".vm-back"));
  (side.querySelector(".vm-back") as HTMLButtonElement).click();
  expect(menu.hidden).toBe(false);
  expect(side.hidden).toBe(true);
  expect(document.activeElement).toBe(line("App theme"));
});

test("a side menu stays inside the window: at 600 px moved in from its left edge on opening and as it narrows; wider again, beside the menu in its own place", () => {
  Element.prototype.scrollIntoView = () => undefined;
  Object.defineProperty(SMALL, "matches", { value: true, configurable: true });
  const { line, menu, side, lines } = opened(null);
  const at = vi.spyOn(side, "getBoundingClientRect").mockReturnValue(new DOMRect(-58, 40, 232, 300));
  line("App theme").click();
  expect(side.style.right).toBe("-62px");
  at.mockReturnValue(new DOMRect(-30, 40, 232, 300));
  window.dispatchEvent(new Event("resize"));
  expect(side.style.right).toBe("-34px");
  Object.defineProperty(SMALL, "matches", { value: false, configurable: true });
  window.dispatchEvent(new Event("resize"));
  expect(side.style.right).toBe("");
  expect(side.classList.contains("vm-narrow")).toBe(false);
  expect(menu.hidden).toBe(false);
  expect(lines(side)[0]).toBe("System");
});

test("a menu shut with its side menu open, by a press outside or by Escape, leaves the side menu alone as the window crosses 600 px", () => {
  Element.prototype.scrollIntoView = () => undefined;
  const { button, line, menu, side } = opened(null);
  const shuts = [() => document.body.dispatchEvent(new Event("pointerdown", { bubbles: true })), () => key(menu, "Escape")];
  for (const shut of shuts) {
    if (menu.parentElement!.hidden) button.click();
    line("App theme").click();
    shut();
    expect(menu.parentElement!.hidden).toBe(true);
    Object.defineProperty(SMALL, "matches", { value: true, configurable: true });
    window.dispatchEvent(new Event("resize"));
    expect(side.classList.contains("vm-narrow")).toBe(false);
    Object.defineProperty(SMALL, "matches", { value: false, configurable: true });
  }
});

test("pointing at a line without a side menu closes an open side menu after 300 ms; pointing back within the wait keeps it", () => {
  vi.useFakeTimers();
  try {
    const { line, side } = opened(null);
    const point = (at: Element, kind = "pointerover") => at.dispatchEvent(new Event(kind, { bubbles: kind === "pointerover" }));
    point(line("App theme"), "pointerenter");
    expect(side.hidden).toBe(false);
    point(line("Compact spacing").firstElementChild!);
    vi.advanceTimersByTime(299);
    point(side, "pointerenter");
    vi.advanceTimersByTime(400);
    expect(side.hidden).toBe(false);
    point(line("Compact spacing"));
    vi.advanceTimersByTime(299);
    point(line("App theme"));
    point(line("App theme"), "pointerenter");
    vi.advanceTimersByTime(400);
    expect(side.hidden).toBe(false);
    point(line("Compact spacing"));
    vi.advanceTimersByTime(300);
    expect(side.hidden).toBe(true);
    expect(line("App theme").ariaExpanded).toBe("false");
  } finally {
    vi.useRealTimers();
  }
});
