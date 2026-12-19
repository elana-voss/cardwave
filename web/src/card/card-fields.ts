// The card page's Fields panel (design.md "Character page", Fields): at the right of the page, in both views, the card's
// fields (its text blocks, as the page shows them) a line each, cut to one line and whole on hover; a click scrolls
// to the field and marks it (`chosen`), until the user scrolls the page (`userScroll`): the page's own scrolls (its
// height changing, the click's) keep it; else the one in view is marked (`aria-current`), on the left navigation's
// grey fill. Its button in the page bar ("Hide fields", "Show fields") closes and opens it, the choice kept (`OPEN`).
// At 960 px and less it is a sheet over the page
// (app/chat.css `.side-panel`), closed at first, opened for the moment: its ×, a field's click, a press on the page
// beside it (`pressedOutside`, on the page only, until it is left) and Escape close it, and a wide window shows it again as it was kept. Traps: the list is drawn anew only when the
// fields' names change, a click finding its block by place at that moment (the page draws its blocks anew); the
// marking follows the scroll of the box the page scrolls in (`scroller`: the screen above 960 px, else the page);
// a page with no field shows neither panel nor button.
import { closeButton, el, NARROW, writtenIn } from "../dom";
import { pressedOutside } from "../dialogs";
import { icon } from "../icons";
import { wording } from "../language/language";
import { remember, remembered } from "../storage";
import { scroller, type Card } from "./card-page";
import { fitText } from "../text-fit";

/** Where a block counts as in view: this far under the top of the scrolling page. */
const MARGIN = 120;
/** How long after the user's wheel, touch or scrolling key a scroll counts as theirs, in milliseconds (Claude's figure). */
const USER_SCROLL_MS = 1000;
/** The keys that scroll the page where no field is written in. */
const SCROLL_KEYS = new Set(["ArrowUp", "ArrowDown", "PageUp", "PageDown", "Home", "End", " "]);
/** Where the panel's open state is kept, for wide windows. */
const OPEN = "card-fields";
const blocks = (c: Card) => [...c.body.querySelectorAll<HTMLElement>(":is(.reading, .cdv-texts, .tr-texts) section.tb")];

/** The panel of the card `c`: `node` beside the page in `screen`, `toggle` for the page bar, `draw` after the page is drawn. */
export function fieldsPanel(c: Card, screen: HTMLElement) {
  const list = el("ul", { className: "field-list" });
  const close = closeButton();
  const node = el(
    "aside",
    { className: "side-panel fields-panel", ariaLabel: wording("character-fields") },
    el("div", { className: "fields-head flex ai-c jc-sb" }, el("h2", { className: "label panel-label m0" }, wording("character-fields")), close),
    list,
  );
  const toggle = el("button", { type: "button", className: "btn btn-quiet btn-icon" }, icon("panel"));
  // Under 960 px it opens for the moment; the kept choice is the wide window's.
  let open = !NARROW.matches && remembered(OPEN) !== "closed";
  let names: string | null = null;
  /** The field clicked, marked until the user scrolls: the last fields never reach the top. */
  let chosen: number | null = null;
  /** Until when a scroll is the user's (`performance.now()`): set by their wheel, touch and keys, endless while the scrollbar is held. */
  let userScroll = 0;

  function show(): void {
    const any = list.childElementCount > 0;
    node.hidden = !open || !any;
    toggle.hidden = !any;
    toggle.ariaPressed = String(open);
    toggle.ariaLabel = toggle.title = open ? wording("character-hide-fields") : wording("character-show-fields");
  }
  const to = (now: boolean) => {
    open = now;
    if (!NARROW.matches) remember(OPEN, now ? "open" : "closed");
    show();
    // A sheet takes the focus when it opens, so the keyboard is in it (Escape too).
    if (now && NARROW.matches) (list.querySelector<HTMLElement>("button") ?? close).focus();
  };
  toggle.onclick = () => to(!open);
  close.onclick = () => (to(false), toggle.focus());
  // Escape closes the sheet from anywhere on the page, unless something else (a dialog, a menu) took it.
  document.addEventListener(
    "keydown",
    (event) => {
      if (event.key !== "Escape" || event.defaultPrevented || !NARROW.matches || !open) return;
      event.preventDefault();
      to(false);
      toggle.focus();
    },
    { signal: c.leaving.signal },
  );
  // A press on the page beside the sheet closes it; one on the left navigation or the bars, outside the page, does not.
  // The sheet lies beside the page, so only its button, in the page's bar, counts as inside.
  pressedOutside(() => [toggle], () => NARROW.matches && open && to(false), c.leaving.signal, c.node);
  // The page scrolls in itself or, above 960 px, in the screen around it (`scroller`): caught on the way down, both are heard here.
  screen.addEventListener(
    "scroll",
    () => {
      if (performance.now() < userScroll) chosen = null;
      mark(c, list, chosen);
    },
    { passive: true, capture: true },
  );
  // What the user scrolls by: a wheel, a touch, a scrolling key outside a field, the scrollbar held (a press on the
  // scroller itself past its content's width); a press into the page's content is none.
  const soon = () => void (userScroll = performance.now() + USER_SCROLL_MS);
  for (const kind of ["wheel", "touchmove"]) screen.addEventListener(kind, soon, { passive: true, capture: true, signal: c.leaving.signal });
  document.addEventListener("keydown", (event) => void (SCROLL_KEYS.has(event.key) && !writtenIn(event.target) && soon()), { signal: c.leaving.signal });
  screen.addEventListener(
    "pointerdown",
    (event) => {
      const box = scroller(c);
      if (event.target === box && event.clientX >= box.getBoundingClientRect().left + box.clientLeft + box.clientWidth) userScroll = Infinity;
    },
    { capture: true, signal: c.leaving.signal },
  );
  document.addEventListener("pointerup", () => void (userScroll === Infinity && soon()), { signal: c.leaving.signal });
  NARROW.addEventListener("change", () => ((open = !NARROW.matches && remembered(OPEN) !== "closed"), show()), { signal: c.leaving.signal });

  /** Lists the fields the page shows, anew where their names changed. */
  function draw(): void {
    const shown = blocks(c).map((block) => block.getAttribute("aria-label") ?? "");
    if (shown.join("\n") !== names) {
      names = shown.join("\n");
      chosen = null;
      list.replaceChildren(
        ...shown.map((name, place) => {
          const go = () => {
            userScroll = 0;
            blocks(c)[place]?.scrollIntoView({ block: "start" });
            chosen = place;
            mark(c, list, place);
            if (NARROW.matches) to(false);
          };
          return el("li", null, fitText(el("button", { type: "button", className: "field-link", onclick: go }, name), { lines: 1 }));
        }),
      );
    }
    show();
    mark(c, list, chosen);
  }
  return { node, toggle, draw };
}

/** Marks the field `chosen`, or else the one in view: the last whose top has passed the top of the page, the first before any has. */
function mark(c: Card, list: HTMLElement, chosen: number | null): void {
  const top = scroller(c).getBoundingClientRect().top + MARGIN;
  const at = chosen ?? Math.max(0, blocks(c).map((block) => block.getBoundingClientRect().top <= top).lastIndexOf(true));
  list.querySelectorAll<HTMLElement>(".field-link").forEach((link, place) => (place === at ? link.setAttribute("aria-current", "location") : link.removeAttribute("aria-current")));
}
