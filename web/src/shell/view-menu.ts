// The view button, the eye, and its menu (boards "View menu · App theme side menu", "… Chat message colours side
// menu", "… 600 px, App theme"; docs/design.md "The view menu"): in the title bar between the chevron and the
// magnifier, and at 600 px in the narrow bar before Create (rail.ts). The menu, drawn anew each time it opens and moved in from the window's left edge as it opens and as the window narrows (`keepFitted`),
// holds the page's name over its views (`View.views`; none on a page of one view), a rule, "App theme ›" and
// "Compact spacing" with its switch, a rule, "Chat message colours ›". A line with › opens its side menu to the
// menu's left (`.vm-side`), level with the line and moved up to stay in a short window; at 600 px and less the side
// menu takes the menu's place under a back line (`.vm-narrow`, `.vm-back`), moved in from the window's left edge as
// the menu is; both refitted as the window's width changes while it is open, also across 600 px (`fit`), not once it is shut. A view picked closes the menu; a theme,
// a set or Compact spacing applies at once and the menus stay. Keys: ↑ ↓ move, → or Enter opens a side menu,
// ← or Escape closes it, a second Escape closes all. Pointing at a line without a side menu closes an open one after
// `WAIT_MS`, unless the pointer comes back to it or its line first (not at 600 px). The side menu is `sideMenu`'s, the
// menu `viewButton`'s. The choices are theme.ts's; the words language.ts's.
import { el, SMALL, type View } from "../dom";
import { fitMenu, keepFitted, opener, step } from "../dialogs";
import { fitText } from "../text-fit";
import { icon } from "../icons";
import { compact, setCompact, setTextSet, setTheme, textSet, textSets, theme, themes, type TextSet, type Theme } from "../theme";
import { onLanguage, wording } from "../language/language";

/** Room kept between a side menu and the window's lower edge, in pixels. */
const SPARE = 8;
/** How long a side menu stays open after the pointer went to a line without one, in milliseconds. */
const WAIT_MS = 300;

/** A choice of a group, ticked on its light blue ground while `on`; with `note`, a grey line under its words. */
function choice(words: string, on: boolean, act: (event: MouseEvent) => void, note?: string): HTMLButtonElement {
  const tick = on ? icon("check", 16) : null;
  tick?.classList.add("chk");
  const props = { type: "button", role: "menuitemradio", ariaChecked: String(on), tabIndex: -1, onclick: act } as const;
  if (note === undefined) return el("button", props, words, tick);
  return el("button", { ...props, className: "two" }, el("span", { className: "l1" }, words, tick), fitText(el("span", { className: "sub" }, note)));
}

/** A side menu's matter: its name, the words of the one in use, and its choices drawn by `pick`. */
interface Side {
  name: () => string;
  now: () => string;
  lines: (pick: (act: () => void) => (event: MouseEvent) => void) => HTMLButtonElement[];
}

const THEMES: Side = {
  name: () => wording("view-theme"),
  now: () => themes().find(([name]) => name === theme())![1],
  lines: (pick) => themes().map(([name, words]) => choice(words, name === theme(), pick(() => setTheme(name as Theme)))),
};

const TEXT_SETS: Side = {
  name: () => wording("view-text-set"),
  now: () => textSets().find(([name]) => name === textSet())![1],
  lines: (pick) => textSets().map(([name, words, note]) => choice(words, name === textSet(), pick(() => setTextSet(name as TextSet)), note)),
};

/** The side menu beside the menu `list`: opened from one of its lines, drawn, placed and closed; its own keys. */
interface SideMenu {
  node: HTMLElement;
  /** Opens `of`'s side menu from `line`, with the focus on its first line at 600 px, else its ticked one, unless `focus` is false. */
  open(of: Side, line: HTMLButtonElement, focus?: boolean): void;
  /** Closes it, the focus back on its line. */
  close(): void;
  /** Hides it without moving the focus, for the menu opening anew. */
  reset(): void;
  /** Whether it is open from `line`. */
  from(line: HTMLButtonElement): boolean;
  /** The pointer went to a line without a side menu: closes it after `WAIT_MS` unless `stay` comes first. */
  leave(): void;
  /** The pointer came back to it or its line: it stays. */
  stay(): void;
  /** Refits it as the window's size changes while the menu is open, until `shut`. */
  keepFitted(shut: AbortSignal): void;
}

/** Puts the side menu `side` of the menu `list` level with `line` (none at 600 px: in the menu's place), moved up to stay in the window. */
function placeSide(side: HTMLElement, list: HTMLElement, line: HTMLButtonElement | null): void {
  side.style.top = side.style.maxHeight = "";
  if (!line) return;
  const top = list.offsetTop + line.offsetTop - parseFloat(getComputedStyle(side).paddingTop || "0");
  side.style.top = `${top}px`;
  const box = side.getBoundingClientRect();
  const over = box.bottom + SPARE - innerHeight;
  if (over <= 0) return;
  const up = Math.min(over, box.top - SPARE);
  side.style.top = `${top - Math.max(up, 0)}px`;
  if (up < over) side.style.maxHeight = `${innerHeight - 2 * SPARE - (box.height - side.clientHeight)}px`;
}

function sideMenu(list: HTMLElement): SideMenu {
  const side = el("div", { className: "pop vmenu vm-side", role: "menu", hidden: true });
  /** The side menu open and the line that opened it. */
  let open: { of: Side; line: HTMLButtonElement } | null = null;
  /** The wait after the pointer left for a line without a side menu. */
  let wait: ReturnType<typeof setTimeout> | undefined;
  const stay = () => {
    clearTimeout(wait);
    wait = undefined;
  };

  /** Draws `of`'s choices; a pick applies, both menus show it, and the focus stays on it. */
  const draw = (of: Side) => {
    const pick = (act: () => void) => (event: MouseEvent) => {
      act();
      const at = [...side.querySelectorAll("[role=menuitemradio]")].indexOf(event.currentTarget as Element);
      open!.line.querySelector(".vm-val")!.firstChild!.textContent = of.now();
      draw(of);
      side.querySelectorAll<HTMLElement>("[role=menuitemradio]")[Math.max(at, 0)]?.focus();
    };
    const back = SMALL.matches
      ? [el("button", { type: "button", className: "vm-back", role: "menuitem", tabIndex: -1, onclick: close }, icon("left", 16), el("span", null, of.name())), el("hr")]
      : [];
    side.ariaLabel = of.name();
    side.replaceChildren(...back, ...of.lines(pick));
  };
  const reset = () => {
    stay();
    open = null;
    side.hidden = true;
    list.hidden = false;
  };
  function close(): void {
    if (!open) return;
    const { line } = open;
    reset();
    line.ariaExpanded = "false";
    line.focus();
  }
  /** Shows the open side menu as the window's width has it: beside the menu, level with its line, in its own place
   * (`.vm-side`); at 600 px in the menu's place, moved in from the window's left edge (`fitMenu`). */
  const fit = () => {
    const narrow = SMALL.matches;
    side.classList.toggle("vm-narrow", narrow);
    list.hidden = narrow;
    placeSide(side, list, narrow ? null : open!.line);
    if (narrow) fitMenu(side, true);
    else side.style.right = "";
  };
  // Fitted again as the window changes its size while it is open; across 600 px its back line comes or goes.
  const refit = () => {
    if (!open) return;
    if (side.classList.contains("vm-narrow") !== SMALL.matches) {
      const focused = side.contains(document.activeElement);
      draw(open.of);
      if (focused) side.querySelector<HTMLElement>("[aria-checked=true], button")?.focus();
    }
    fit();
  };
  side.onpointerenter = stay;
  side.onkeydown = (event) => {
    if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      event.preventDefault();
      step([...side.querySelectorAll<HTMLElement>("button")], event.key === "ArrowDown");
    } else if (event.key === "ArrowLeft" || event.key === "Escape") {
      event.preventDefault();
      close();
    }
  };
  return {
    node: side,
    open(of, line, focus = true) {
      stay();
      if (open) open.line.ariaExpanded = "false";
      open = { of, line };
      line.ariaExpanded = "true";
      draw(of);
      side.hidden = false;
      fit();
      if (focus) (side.querySelector<HTMLElement>(SMALL.matches ? ".vm-back" : "[aria-checked=true]") ?? side.querySelector<HTMLElement>("button"))?.focus();
    },
    close,
    reset,
    from: (line) => open?.line === line,
    leave() {
      if (!open || wait !== undefined || SMALL.matches) return;
      wait = setTimeout(() => {
        // The focus goes back to the line only from the side menu; where it was elsewhere it stays.
        if (side.contains(document.activeElement)) return close();
        open!.line.ariaExpanded = "false";
        reset();
      }, WAIT_MS);
    },
    stay,
    keepFitted: (shut) => addEventListener("resize", refit, { signal: shut }),
  };
}

/** The view button, with `className` for where it stands, and its menu for the screen `page` answers with at the time. */
export function viewButton(className: string, page: () => View | null | undefined): HTMLElement {
  const button = el("button", { type: "button", className, ariaLabel: wording("view"), title: wording("view"), ariaHasPopup: "menu" }, icon("eye", 16));
  const list = el("div", { className: "pop vmenu", role: "menu", ariaLabel: wording("view") });
  const side = sideMenu(list);
  onLanguage(() => (button.ariaLabel = button.title = list.ariaLabel = wording("view")));

  const shut = () => {
    menu.open(false);
    button.focus();
  };
  /** A line opening `of`'s side menu: its name, the one in use in grey and a chevron. */
  const more = (of: Side) => {
    const line = el(
      "button",
      { type: "button", className: "vm-more", role: "menuitem", ariaHasPopup: "menu", ariaExpanded: "false", tabIndex: -1 },
      el("span", null, of.name()),
      el("span", { className: "vm-val" }, of.now(), icon("right", 16)),
    );
    line.onclick = () => side.open(of, line);
    line.onpointerenter = () => (side.from(line) ? side.stay() : !SMALL.matches && side.open(of, line, false));
    return line;
  };
  const switchLine = () => {
    const line = el(
      "button",
      { type: "button", className: "vm-more", role: "menuitemcheckbox", ariaChecked: String(compact()), tabIndex: -1 },
      el("span", null, wording("view-compact")),
      el("span", { className: "switch", ariaHidden: "true" }),
    );
    line.onclick = () => {
      setCompact(!compact());
      line.ariaChecked = String(compact());
    };
    return line;
  };
  const draw = () => {
    const views = page()?.views;
    const now = views?.now();
    list.replaceChildren(
      ...(views
        ? [
            el("div", { className: "sec", role: "presentation" }, views.heading()),
            ...views.list.map(([name, words]) => choice(words, name === now, () => (shut(), views.choose(name)))),
            el("hr"),
          ]
        : []),
      more(THEMES),
      switchLine(),
      el("hr"),
      more(TEXT_SETS),
    );
  };

  const panel = el("div", { className: "vm" }, list, side.node);
  const menu = opener(button, panel, (shut) => {
    side.reset();
    draw();
    // Under its button at the window's left edge (the narrow bar at 320 px) the menu is moved in from that edge, also
    // when the window narrows while it is open.
    keepFitted(list, shut);
    side.keepFitted(shut);
    list.querySelector<HTMLElement>("[aria-checked=true], [role=menuitem]")?.focus();
  });
  list.onpointerover = (event) => {
    const line = (event.target as Element).closest("button");
    if (line && line.ariaHasPopup !== "menu") side.leave();
  };
  list.onkeydown = (event) => {
    const at = document.activeElement;
    if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      event.preventDefault();
      step([...list.querySelectorAll<HTMLElement>("button")], event.key === "ArrowDown");
    } else if ((event.key === "ArrowRight" || event.key === "Enter") && at instanceof HTMLButtonElement && at.ariaHasPopup === "menu") {
      event.preventDefault();
      at.click();
    } else if (event.key === "Escape") {
      event.preventDefault();
      shut();
    }
  };
  return menu.node;
}
