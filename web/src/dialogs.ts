// The menus and the windows over the page, closed on a press outside by the one rule `pressedOutside` (also the search panel and the two narrow-window sheets, each on what it lies over): `menu`, `menuOn`, `opener` (a button given a new one ends the old's listeners), `keepOpen` (a menu made anew while open), `contextMenu` and `menuAt` (one at a point, closed by `closeMenus` on a change of screen), `withoutBrowserMenu` (no browser menu on a right-click but in a text field), a line of one a
// `MenuItem` (its label fitted by text-fit.ts: two lines, then "…"), with `step` and `within` for the arrow keys and the window's edge; `dialog`, `formDialog` with "Save"
// or the word it is given, `folderDialog`, `sheet`, and `askFirst`, the question in a line's place (`askUnder`: under a list's line;
// `menuDeleting`: a line's "…" whose last line asks so).
//
// Traps: a menu that would be cut off places itself in the window (`float`) and closes when the window changes
// its size or what its button stands in scrolls it out of view (a scroll that keeps it in view takes the menu along); every other menu is kept inside the window as it opens and as the
// window changes its size (`fitMenu`, `keepFitted`, also the view menu's); a dialog stands in its screen and goes with it.
import { icon, type IconName } from "./icons";
import { type Child, closeButton, el, noticeBox, oneAtATime, writtenIn } from "./dom";
import { wording } from "./language/language";
import { isOff } from "./off";
import { fitText } from "./text-fit";

/**
 * Moves the focus through `all` as an arrow key does: `down` to the next,
 * else to the one before, after the last to the first and before the first to
 * the last. From outside them it goes to the first, or to the last.
 */
export function step(all: HTMLElement[], down: boolean): void {
  after(all, all.indexOf(document.activeElement as HTMLElement), down)?.focus();
}

/**
 * The one of `all` an arrow key leads to from the one at `at`: `down` the
 * next, else the one before, after the last the first and before the first the
 * last. From none of them (-1) it is the first, or the last.
 */
export function after<T>(all: T[], at: number, down: boolean): T | undefined {
  const by = down ? 1 : at < 0 ? 0 : -1;
  return all[(at + by + all.length) % all.length];
}

/** One line of a menu. */
export interface MenuItem {
  label: string;
  action(): void;
  /** The drawing at the line's right. */
  shape?: IconName;
  /** A picture at the line's right in the drawing's place, by its address: the app's icon of "Open Cardwave". */
  picture?: string;
  /** The line deletes: it is red. */
  danger?: boolean;
  /** The line begins a group: a rule stands over it. */
  apart?: boolean;
  /** The line is a narrow window's alone, where the button that does the same has no room (`.narrow-only`). */
  narrow?: boolean;
  /** The line begins a group of this name, which stands over it, under a rule unless the menu begins with it. */
  group?: string;
  /** The group's name stands only in a narrow window (`.narrow-only`): what the page's head shows in a wide one. */
  groupNarrow?: boolean;
  /** The line is one choice of several, and whether it is the one made: that one is semibold and has a tick at its right. */
  chosen?: boolean;
  /** Why the line cannot be picked now: it is greyed, a press on it does nothing, and this stands in grey under its name. */
  off?: string;
  /** What the line does, in grey under its name; read again at each opening, as `off` and `hidden` are ("" for none). */
  sub?: string;
  /** The line is not shown, as what it does is not there for the user. */
  hidden?: boolean;
  /** The language the label is in where it is not the app's (a language named in its own words). */
  lang?: string;
}

/** Greys `line` with the reason `item` cannot be picked now (`off`), or makes it pickable again. */
export function showLine(line: HTMLButtonElement, item: MenuItem): void {
  // Greyed here, not by `setOff`: inside a menu the reason stands in the line, not in a tip over it.
  if (item.off) line.setAttribute("aria-disabled", "true");
  else line.removeAttribute("aria-disabled");
  // The grey line under the name says why the line cannot be picked, else what it does.
  const sub = item.off ?? item.sub;
  let under = line.querySelector<HTMLElement>(".sub");
  if (sub && !under) {
    under = fitText(el("span", { className: "sub" }), { lines: 2 });
    line.replaceChildren(el("span", { className: "l1" }, ...Array.from(line.childNodes)), under);
    // The line's name is its label; the grey line under it describes it.
    line.ariaLabel = item.label;
  }
  line.classList.toggle("two", !!sub);
  if (under) Object.assign(under, { textContent: sub ?? "", hidden: !sub });
  if (sub) line.setAttribute("aria-description", sub);
  else line.removeAttribute("aria-description");
}

/**
 * The lines of a menu in their box, each with its name at the left and its
 * drawing at the right, and what the `keys` do while it is open: the arrows go
 * through the lines. A line that is picked, Tab and Escape `shut` the menu
 * first; Escape and a line picked ask for the focus to go `back` to where the
 * menu was opened from, and Escape is the menu's alone: what the menu stands in stays open. `first`
 * reads anew which lines cannot be picked (`off`), as that may have changed
 * since the menu was made, and puts the focus on the first line that can.
 */
function menuItems(given: MenuItem[] | (() => MenuItem[]), shut: (back: boolean) => void): { list: HTMLElement; keys(event: KeyboardEvent): void; first(): void } {
  const pick = (item: MenuItem) => {
    // A line that cannot be picked leaves the menu as it is.
    if (item.off) return;
    // The focus goes back to where the menu was opened from: what the line opens (a dialog, a field written in
    // place) gives it back there when it closes, and what moves it elsewhere does so after.
    shut(true);
    item.action();
  };
  // Lines given as what makes them are made anew as the menu opens (`first`), of what holds then.
  let items: MenuItem[] = [];
  let lines: HTMLButtonElement[] = [];
  let rules: (HTMLHRElement | null)[] = [];
  const list = el("div", { className: "pop", role: "menu" });
  const build = () => {
    items = typeof given === "function" ? given() : given;
    lines = items.map((item) => {
      const choice = item.chosen !== undefined;
      const mark = item.chosen ? icon("check", 16) : item.picture ? el("img", { className: "menu-picture ico", width: 16, height: 16, src: item.picture, alt: "" }) : item.shape && icon(item.shape, 16);
      const line = el(
        "button",
        { type: "button", className: [item.danger && "danger", item.narrow && "narrow-only"].filter(Boolean).join(" "), role: choice ? "menuitemradio" : "menuitem", onclick: () => pick(item) },
        // Through the module as every text: a name in the label (a character's) wraps, breaks a spaceless word and
        // is cut by "…" after two lines, as the grey line under it, never pushing the drawing out of the menu.
        fitText(el("span", null, item.label), { lines: 2 }),
        mark,
      );
      if (choice) line.ariaChecked = String(item.chosen);
      if (item.lang) line.lang = item.lang;
      return line;
    });
    rules = items.map((item, at) => ((item.group !== undefined || item.apart) && at > 0 ? el("hr") : null));
    const parted = items.flatMap((item, at) => [rules[at], item.group !== undefined && el("div", { className: item.groupNarrow ? "menu-group sec narrow-only" : "menu-group sec", role: "presentation" }, item.group), lines[at]]);
    list.replaceChildren(...parted.filter((part): part is HTMLButtonElement | HTMLDivElement | HTMLHRElement => !!part));
  };
  build();
  // Greyed by `aria-disabled`, not by `disabled`: a press on a disabled button takes the focus out of the menu, which Escape would no longer close.
  // A rule stands only under a line that is there: lines hidden above it would leave it at the menu's top.
  const offs = () =>
    lines.forEach((line, at) => {
      showLine(line, items[at]);
      line.hidden = items[at].hidden ?? false;
      const rule = rules[at];
      if (rule) rule.hidden = items.slice(0, at).every((item) => item.hidden);
    });
  offs();
  /** The lines to pick from that the window shows: one of a narrow window alone is not there in a wide one. */
  const shown = () => lines.filter((line) => !isOff(line) && line.getClientRects().length > 0);
  const keys = (event: KeyboardEvent) => {
    if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      event.preventDefault();
      step(shown(), event.key === "ArrowDown");
    } else if (event.key === "Escape") {
      event.preventDefault();
      shut(true);
    } else if (event.key === "Tab") {
      shut(false);
    }
  };
  return {
    list,
    keys,
    first: () => {
      if (typeof given === "function") build();
      offs();
      shown()[0]?.focus();
    },
  };
}

/** The ending of what the last opener of a button listens to. */
const closers = new WeakMap<HTMLButtonElement, () => void>();

/**
 * Notes the menu `button` has open (its panel) and the line holding the focus; what it returns opens the menu of
 * `again` (the same button, or its new one) and puts the focus back on that line: by its name, else its place where
 * the menu has as many lines, else it stays where the opening put it. For a menu made anew while it is open.
 */
export function keepOpen(button: HTMLButtonElement): (again?: HTMLButtonElement) => void {
  const linesOf = (b: HTMLElement) => [...(b.nextElementSibling?.querySelectorAll("button") ?? [])];
  const nameOf = (line: HTMLElement) => line.ariaLabel || line.textContent;
  const before = linesOf(button);
  const held = before.indexOf(document.activeElement as HTMLButtonElement);
  const named = held < 0 ? undefined : nameOf(before[held]);
  return (again = button) => {
    if (again.ariaExpanded !== "true") again.onclick?.call(again, new PointerEvent("click"));
    const lines = linesOf(again);
    if (named === undefined) return;
    const same = lines.filter((line) => nameOf(line) === named);
    (same.find((line) => line === lines[held]) ?? same[0] ?? (lines.length === before.length ? lines[held] : undefined))?.focus();
  };
}

/**
 * The app's one rule for closing what is open: until `signal` ends, a press
 * on `on` (the whole document when none) outside every node `inside` names
 * (read at each press) calls `away`.
 */
export function pressedOutside(inside: () => Node[], away: () => void, signal: AbortSignal, on: Node = document): void {
  on.addEventListener("pointerdown", (down) => !inside().some((node) => node.contains(down.target as Node)) && away(), { signal });
}

/**
 * A `button` with what it opens under it, `panel`: a press on the button
 * opens and closes it, and a press beside the two closes it. `opened` is told
 * each time it has opened.
 */
export function opener(
  button: HTMLButtonElement,
  panel: HTMLElement,
  opened: (shut: AbortSignal) => void,
): { node: HTMLElement; open(now: boolean): void } {
  closers.get(button)?.();
  const node = el("div", { className: "menu" }, button, panel);
  /** Ends what listens while it is open, so a closed one leaves nothing behind. */
  let listening: AbortController | null = null;
  function open(now: boolean): void {
    panel.hidden = !now;
    button.ariaExpanded = String(now);
    listening?.abort();
    listening = now ? new AbortController() : null;
    if (listening) pressedOutside(() => [node], () => open(false), listening.signal);
  }
  // A button given a new opener (its menus made anew) ends what the old one listens to.
  closers.set(button, () => {
    listening?.abort();
    listening = null;
  });
  button.onclick = () => {
    open(panel.hidden);
    if (listening) opened(listening.signal);
  };
  open(false);
  return { node, open };
}

/** How far under its button a menu that places itself opens, in pixels. */
const MENU_GAP = 6;

/**
 * Gives `button` a list of actions that opens under it. With `float` the menu
 * places itself in the window: under the button, from its left edge on, or
 * with `"end"` back from its right edge, and all of it inside the window. That
 * is for a button whose surroundings would cut a menu off, as the rail does;
 * it closes when the window changes its size, or when what the button stands in
 * scrolls it out of view; a scroll that keeps it in view takes the menu along. A menu that stands in its page
 * has the page move as far as shows all of it.
 */
export function menuOn(button: HTMLButtonElement, items: MenuItem[] | (() => MenuItem[]), float: boolean | "end" = false): HTMLElement {
  button.ariaHasPopup = "menu";
  const { list, keys, first } = menuItems(items, (back) => {
    open(false);
    if (back) button.focus();
  });
  const { node, open } = opener(button, list, (shut) => {
    if (!float) keepFitted(list, shut);
    if (float) {
      const follow = () => {
        const at = button.getBoundingClientRect();
        place(list, float === "end" ? at.right - list.getBoundingClientRect().width : at.left, at.bottom + MENU_GAP, at.top - MENU_GAP);
      };
      follow();
      window.addEventListener("resize", () => open(false), { signal: shut });
      // A scroll that keeps the button in view (a reply's text scrolling the chat to its bottom) takes the menu along.
      const scrolled = (event: Event) => {
        const target = event.target as Node;
        if (!target.contains(button)) return;
        if (inView(button, target instanceof Element ? target.getBoundingClientRect() : null)) follow();
        else open(false);
      };
      document.addEventListener("scroll", scrolled, { signal: shut, capture: true });
    }
    first();
    // The focus has the page show the menu's first line; all of the menu is to show, where the page can move so far.
    if (!float) list.scrollIntoView({ block: "nearest" });
  });
  if (float) node.classList.add("float");
  // On its button too, which can hold the focus while the menu is open.
  node.onkeydown = (event) => {
    if (!list.hidden) keys(event);
  };
  return node;
}

/** The button of a `menu`, named `label`. */
const menuButton = (label: string, shape: IconName = "more", size?: number) =>
  el("button", { type: "button", className: "quiet icon btn btn-quiet btn-icon", ariaLabel: label }, icon(shape, size));

/** A button named `label` that opens a list of actions under it: a "more" button, unless it is given another `shape` and `size`. */
export function menu(label: string, items: MenuItem[] | (() => MenuItem[]), shape: IconName = "more", size?: number): HTMLElement {
  return menuOn(menuButton(label, shape, size), items);
}

/** What a line's "…" asks before it deletes: the words of its line, the question, the word that says yes, and what yes does. */
export interface Deleting {
  label: string;
  question: () => string;
  yes: string;
  action: () => void;
}

/**
 * A list line's "…" (`menu`, named `label`) with `items` and, last, apart from them, the red line that deletes, which asks
 * first under the line (`askUnder`): the tools hidden meanwhile are what the "…" stands in, and Cancel gives the
 * focus back to its button.
 */
export function menuDeleting(label: string, items: MenuItem[], deleting: Deleting): HTMLElement {
  const button = menuButton(label);
  const ask = () => askUnder(node.parentElement!, button, deleting.question(), deleting.yes, deleting.action);
  const node: HTMLElement = menuOn(button, [...items, { label: deleting.label, shape: "trash", danger: true, apart: items.length > 0, action: ask }]);
  return node;
}

/**
 * Gives the list of a dialog the one fixed height (`.dlg-list`, app.css) all list dialogs share, so the window
 * keeps the height it opens at whatever a search leaves in the list; the list scrolls within it.
 */
export function fixedList<T extends HTMLElement>(list: T): T {
  list.classList.add("dlg-list");
  return list;
}

/**
 * Opens a window over the page, named `title`: its name and the × that closes
 * it, over `content`. Escape closes it too, and so does a click beside it; the
 * focus then goes back to where it was. It stands in `home`, the screen it
 * belongs to, and goes with it.
 */
export function dialog(home: HTMLElement, title: string, ...content: Child[]): HTMLDialogElement {
  const close = closeButton();
  // The design system's: what is not its foot (`.dfoot`) stands in its body, unless it brings its own.
  const nodes = content.filter((part): part is HTMLElement => part instanceof HTMLElement);
  const own = nodes.some((part) => part.classList.contains("dlg-body"));
  const foot = nodes.filter((part) => part.classList.contains("dfoot"));
  const body = own ? content : [el("div", { className: "dlg-body" }, ...content.filter((part) => !foot.includes(part as HTMLElement))), ...foot];
  return raise(home, el("dialog", { className: "dialog", ariaLabel: title }, el("header", { className: "dlg-head" }, el("h2", null, title), close), ...body), close);
}

/**
 * Opens a [`dialog`] that is a form to save (`dialog.form-dialog > .form`):
 * `fields`, why it was not saved, and "Save" (or what `action` calls it) and
 * "Cancel" (or what `back` calls it). "Save" runs `save`, one at a time, which closes the dialog itself
 * once it has saved.
 */
export function formDialog(home: HTMLElement, title: string, fields: Child[], save: () => Promise<void>, action = wording("common-save"), back = wording("common-cancel")): HTMLDialogElement {
  const failed = noticeBox();
  const cancel = el("button", { type: "button", className: "btn btn-secondary" }, back);
  const buttons = [el("button", { type: "submit", className: "primary btn btn-primary" }, action), cancel];
  const form = el("form", { className: "dlg-body" }, ...fields, failed, el("div", { className: "flex g-8" }, ...buttons));
  const box = dialog(home, title, form);
  box.classList.add("form-dialog");
  cancel.onclick = () => box.close();
  const run = oneAtATime(failed);
  form.onsubmit = (event) => {
    event.preventDefault();
    void run(save);
  };
  return box;
}

/**
 * Opens the dialog `title` (This computer's models, the folder of cards): the
 * field "Folder on this computer" holding `value`, `words` under it, and Save,
 * which hands the folder typed to `save`.
 */
export function folderDialog(home: HTMLElement, title: string, value: string, example: string, words: string, save: (folder: string) => Promise<void>, action?: string): void {
  const input = el("input", { id: "folder-field", className: "field", type: "text", value, placeholder: example, autocomplete: "off" });
  const folder = el("div", { className: "fld" }, el("label", { className: "label", htmlFor: input.id }, wording("dialogs-folder-on-this-computer")), input, el("p", { className: "hint" }, words));
  const box = formDialog(
    home,
    title,
    [folder],
    async () => {
      await save(input.value);
      box.close();
    },
    action,
  );
  input.focus();
}

/**
 * Asks in `place`, which is in the page, before what cannot be taken back is
 * done: the place holds the `question` (red in a `.confirm`), the red button
 * `yes` that does it and "Cancel", which has the focus, so a second Enter does
 * no harm, and which calls `back`, for the place to hold what it held again.
 */
export function askFirst(place: HTMLElement, question: string, yes: string, action: () => void, back: () => void): void {
  const cancel = el("button", { type: "button", className: "btn btn-secondary", onclick: back }, wording("common-cancel"));
  place.replaceChildren(
    el("span", { className: "question c-danger medium" }, question),
    el("button", { type: "button", className: "danger btn btn-danger-fill", onclick: action }, yes),
    cancel,
  );
  cancel.focus();
}

/**
 * Asks as `askFirst` does, on a line of its own under the row that holds `tools` (a list's line), so the row's
 * name stays whole: the tools hide meanwhile, and Cancel takes the line away, shows them again and gives the
 * focus back to `opener`, the button the ask was begun from. The line is right-aligned; the prompts' list makes it
 * a grey band (app/prompts.css).
 */
export function askUnder(tools: HTMLElement, opener: HTMLElement, question: string, yes: string, action: () => void): void {
  const asking = el("div", { className: "confirm flex ai-c jc-e g-8" });
  tools.hidden = true;
  tools.parentElement!.after(asking);
  askFirst(asking, question, yes, action, () => {
    asking.remove();
    tools.hidden = false;
    opener.focus();
  });
}

/**
 * Opens a panel that slides in from the window's right, over the page, named
 * `title`: the × that closes it and its name, over `content`, which scrolls,
 * and `foot`, where there is one, which stays at its end. It closes as a
 * [`dialog`] does, stands in `home` and goes with it.
 */
export function sheet(home: HTMLElement, title: string, content: HTMLElement, foot?: HTMLElement): HTMLDialogElement {
  const close = closeButton();
  const head = el("header", { className: "sheet-head" }, close, el("h2", null, title));
  content.classList.add("sheet-body");
  foot?.classList.add("sheet-foot");
  return raise(home, el("dialog", { className: "sheet", ariaLabel: title }, head, content, ...(foot ? [foot] : [])), close);
}

/** Shows `box` over the page, in `home`: its `close` closes it, as do Escape and a click beside it, and closed it is gone. */
function raise(home: HTMLElement, box: HTMLDialogElement, close: HTMLButtonElement): HTMLDialogElement {
  close.onclick = () => box.close();
  // What it holds fills it: a click on the dialog itself is one on the page behind it. But one that began in it
  // (words marked, the mouse let go beside it) is told as the dialog's too, and closes nothing.
  let pressed: EventTarget | null = null;
  box.onpointerdown = (event) => (pressed = event.target);
  box.onclick = (event) => {
    if (event.target === box && pressed === box) box.close();
  };
  box.onclose = () => box.remove();
  home.append(box);
  box.showModal();
  return box;
}

/** How near a window's edge a menu at the pointer, or what a button opens under it, may come, in pixels. */
const MENU_EDGE = 4;

/** Where something `size` long that would begin `at` begins, so that all of it is inside a window with `room`. */
export const within = (at: number, size: number, room: number) => Math.max(MENU_EDGE, Math.min(at, room - size - MENU_EDGE));

/**
 * Keeps a menu inside the window: never higher than the window, its lines scrolling in it (a long list, as the
 * languages); one `under` its button, which stands from its button's right edge, moved in from the window's left.
 */
export function fitMenu(list: HTMLElement, under: boolean): void {
  // Only one too high scrolls: scrolling clips what stands past the lines, as the focus ring of the first.
  list.style.maxHeight = "";
  list.style.overflowY = "";
  if (list.getBoundingClientRect().height > innerHeight - 2 * MENU_EDGE) {
    const style = getComputedStyle(list);
    const padding = parseFloat(style.paddingTop) + parseFloat(style.paddingBottom);
    list.style.maxHeight = `${innerHeight - 2 * MENU_EDGE - padding}px`;
    list.style.overflowY = "auto";
  }
  if (!under) return;
  list.style.right = "";
  const { left } = list.getBoundingClientRect();
  if (left < MENU_EDGE) list.style.right = `${left - MENU_EDGE}px`;
}

/**
 * Fits a menu `under` its button as it opens (`fitMenu`), and again each time the window changes its size while it
 * stays open, until `shut`: kept inside the window, the page moved to show it again.
 */
export function keepFitted(list: HTMLElement, shut: AbortSignal): void {
  fitMenu(list, true);
  const refit = () => {
    fitMenu(list, true);
    list.scrollIntoView({ block: "nearest" });
  };
  window.addEventListener("resize", refit, { signal: shut });
}

/** Whether any of `node` shows inside `area`, the window where it is null. */
function inView(node: HTMLElement, area: DOMRect | null): boolean {
  const at = node.getBoundingClientRect();
  const { top, bottom, left, right } = area ?? { top: 0, left: 0, bottom: innerHeight, right: innerWidth };
  return at.bottom > top && at.top < bottom && at.right > left && at.left < right;
}

/** Puts a menu that stands in the window by itself where its corner is at `left` and `top` (or its bottom edge at `above`, where `top` has no room), or as near as leaves all of it inside the window. */
function place(list: HTMLElement, left: number, top: number, above?: number): void {
  fitMenu(list, false);
  const { width, height } = list.getBoundingClientRect();
  // A button too near the window's bottom for the menu under it has the menu above it, where that has room: kept inside the window it would cover its button.
  const up = above !== undefined && top + height > innerHeight - MENU_EDGE && above - height >= MENU_EDGE;
  list.style.left = `${within(left, width, innerWidth)}px`;
  list.style.top = `${within(up ? above - height : top, height, innerHeight)}px`;
}

/**
 * Gives `node` a menu of its own in place of the browser's: a right-click, or
 * the keyboard's menu key, opens `items` where the pointer is, all of it inside
 * the window. It closes with a line picked, Escape or Tab, which give the focus
 * back to `node`, and with a click elsewhere, a scroll or a change of screen.
 */
export function contextMenu(node: HTMLElement, items: () => MenuItem[]): void {
  node.oncontextmenu = (event) => {
    event.preventDefault();
    menuAt(node, items(), event.clientX, event.clientY, event.button === 2);
  };
}

/**
 * Takes the browser's own menu (links, "More tools") away from a right-click anywhere on `doc`, except in a text
 * field, which keeps the system's menu for cut, copy and paste. A menu of the app's (`contextMenu`) has been opened
 * by then, and stays. Ends with `signal`.
 */
export function withoutBrowserMenu(doc: Document = document, signal?: AbortSignal): void {
  doc.addEventListener("contextmenu", (event) => !writtenIn(event.target) && event.preventDefault(), { signal });
}

/** How to close each menu at a point that is open (`menuAt`). */
const atPoint = new Set<() => void>();

/** The screen changed (main.ts `drawn`: also back, forward and a tab switch, which fire no hashchange): every menu
 *  at a point closes, its lines acting on the screen left. */
export function closeMenus(): void {
  for (const close of [...atPoint]) close();
}

/**
 * Opens `items` as a menu standing in the window by itself, its corner at `left` and `top` or as near as leaves
 * all of it inside the window, opened from `node` (where Escape, Tab and a line picked give the focus back); a
 * menu the pointer opened (`byPointer`) shows no focus ring on its first line. A click elsewhere, a scroll or a
 * change of screen (a hashchange, `closeMenus`) closes it, which the signal it gives tells.
 */
export function menuAt(node: HTMLElement, items: MenuItem[], left: number, top: number, byPointer: boolean): AbortSignal {
  const open = new AbortController();
  const shut = (back: boolean) => {
    open.abort();
    atPoint.delete(away);
    list.remove();
    if (back) node.focus();
  };
  const away = () => shut(false);
  atPoint.add(away);
  const { list, keys, first } = menuItems(items, () => shut(true));
  list.onkeydown = (down) => {
    list.classList.remove("by-pointer");
    keys(down);
  };
  list.classList.add("at-pointer", ...(byPointer ? ["by-pointer"] : []));
  document.body.append(list);
  place(list, left, top);
  first();

  pressedOutside(() => [list], away, open.signal);
  document.addEventListener("scroll", away, { signal: open.signal, capture: true });
  window.addEventListener("hashchange", away, { signal: open.signal });
  return open.signal;
}
