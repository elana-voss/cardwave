// What cannot be used now, and why: the one way the app greys out a control (docs/design.md, "Greyed-out controls").
//
// `setOff(button, reason)` greys a button by `aria-disabled`, not `disabled`, so it keeps its focus and its
// pointer: pointing at it, reaching it with the keyboard or tapping it shows `reason` (why, and what to do) in the
// one tip of the app, the design system's `.tip`; `null` makes it usable again. `isOff` reads either off state.
// `setFieldOff` greys what is no button (a text field, a slider, a switch, a fieldset) by the browser's own
// `disabled`; `setRegionOff` a region the user cannot reach (`inert`). `tipWith(node, text)` shows the same tip with
// a cut text's whole words (text-fit.ts).
//
// Traps: a greyed button still gets its clicks and keys, so one listener on the document, in the capture phase,
// stops click, Enter and Space on it (also the click a form's Enter gives its submit button) and shows the reason
// instead. The tip lies in the top layer (`popover`), shown anew each time so it stands above an open dialog; the
// tests' DOM has no popover, where `hidden` alone shows it. It follows its button as what holds the button scrolls,
// and goes when the button leaves the page. It imports no module of the app: dom.ts and dialogs.ts import it.

/** The reason of each greyed button. */
const reasons = new WeakMap<HTMLElement, string>();
/** The tooltip of each greyed button, which comes back when it can be used again. */
const titles = new WeakMap<HTMLElement, string>();
/** The whole text of each node `tipWith` was given, or null while it is not cut. */
const texts = new WeakMap<HTMLElement, () => string | null>();
const TIP = "off-tip";
/** The space between the button and its tip, in pixels. */
const GAP = 6;

let tip: HTMLElement | null = null;
/** The button whose reason the tip shows. */
let shownFor: HTMLElement | null = null;
/** Whether the last input was a key, so a focus came by the keyboard (as `:focus-visible` reads it). */
let byKeys = false;

/**
 * Greys `button` with the `reason` it cannot be used (one short line: why, and what to do), or with `null` makes it
 * usable again. While off, the button's own tooltip (`title`) waits aside, also one set while it is off, which the
 * next `setOff` puts aside. Returns `button`, for use as it is made.
 */
export function setOff<T extends HTMLButtonElement>(button: T, reason: string | null): T {
  listen();
  // An off state the browser keeps would block the focus and the pointer the reason needs.
  button.disabled = false;
  const title = button.getAttribute("title");
  if (reason === null) {
    if (!reasons.has(button)) return button;
    reasons.delete(button);
    button.removeAttribute("aria-disabled");
    describedBy(button, false);
    const kept = titles.get(button);
    titles.delete(button);
    if (kept !== undefined && title === null) button.setAttribute("title", kept);
    if (shownFor === button) hide();
    return button;
  }
  reasons.set(button, reason);
  button.setAttribute("aria-disabled", "true");
  describedBy(button, true);
  if (title !== null) {
    titles.set(button, title);
    button.removeAttribute("title");
  }
  if (shownFor === button) tipNode().textContent = reason;
  return button;
}

/** Whether `control` is greyed: by `setOff`, or by the browser's `disabled` (`setFieldOff`). */
export function isOff(control: Element): boolean {
  return control.getAttribute("aria-disabled") === "true" || (control as HTMLInputElement).disabled === true;
}

/** The reason `button` is greyed, or `null` where it can be used. */
export const offReason = (button: Element): string | null => reasons.get(button as HTMLElement) ?? null;

/**
 * Greys what is not a button (a text field, a slider, a switch, a fieldset) by the browser's own `disabled`, or makes
 * it usable again; it takes no focus while off. Returns `field`.
 */
export function setFieldOff<T extends HTMLInputElement | HTMLTextAreaElement | HTMLFieldSetElement>(field: T, off: boolean): T {
  field.disabled = off;
  return field;
}

/** Greys a region of a screen that cannot be used yet: it takes no focus, pointer or key (`inert`). */
export function setRegionOff<T extends HTMLElement>(region: T): T {
  region.inert = true;
  region.setAttribute("aria-disabled", "true");
  return region;
}

/**
 * Shows `text()` in the app's one tip on hover of `node` and on a keyboard focus of what holds it or of its row,
 * whenever it answers a text (a cut text's whole words; null while nothing is cut). On hover, the native `title` of
 * the node or what holds it waits aside, its words under the whole text where they differ. Returns `node`.
 */
export function tipWith<T extends HTMLElement>(node: T, text: () => string | null): T {
  texts.set(node, text);
  node.setAttribute("data-tip", "");
  listen();
  return node;
}

/** The node with a whole-text tip that `target` is in. */
function tipped(target: EventTarget | null): HTMLElement | null {
  const node = target instanceof Element ? target.closest<HTMLElement>("[data-tip]") : null;
  return node && texts.has(node) ? node : null;
}

/** Shows a tipped node's whole text, if it answers one now; the native tooltip of it or what holds it waits aside. */
function showWhole(node: HTMLElement): void {
  const text = texts.get(node)?.();
  if (!text) return;
  titleBack();
  // The browser would show that tooltip over the tip; its words, where they say more, go under the whole text.
  const titled = node.closest<HTMLElement>("[title]");
  const title = titled?.getAttribute("title") ?? "";
  show(node, title && title !== text ? `${text}\n${title}` : text, true);
  if (titled && shownFor === node) {
    titled.removeAttribute("title");
    aside = { node: titled, title };
  }
}

/** The native tooltip put aside while the tip shows a whole text. */
let aside: { node: HTMLElement; title: string } | null = null;

/** Gives the tooltip put aside back, unless one was set since. */
function titleBack(): void {
  if (aside && aside.node.getAttribute("title") === null) {
    // Greyed since, the tooltip waits on with setOff's.
    if (reasons.has(aside.node)) titles.set(aside.node, aside.title);
    else aside.node.setAttribute("title", aside.title);
  }
  aside = null;
}

/** Shows, under the focused `target`, the whole words of every cut text in it or in its row (a list's line). */
function showRow(target: Element): void {
  const row = target.closest("li, [role='row'], [role='option'], .item") ?? target;
  const whole = [...(row.matches("[data-tip]") ? [row as HTMLElement] : []), ...row.querySelectorAll<HTMLElement>("[data-tip]")].flatMap((node) => texts.get(node)?.() ?? []);
  if (whole.length && target instanceof HTMLElement) show(target, whole.join("\n"), true);
}

/** Points `button`'s accessible description at the tip, which holds its reason when it has the focus, or no more. */
function describedBy(button: HTMLElement, on: boolean): void {
  const ids = (button.getAttribute("aria-describedby") ?? "").split(" ").filter((id) => id && id !== TIP);
  if (on) ids.push(TIP);
  if (ids.length) button.setAttribute("aria-describedby", ids.join(" "));
  else button.removeAttribute("aria-describedby");
}

function tipNode(): HTMLElement {
  if (!tip?.isConnected) {
    tip = Object.assign(document.createElement("div"), { id: TIP, className: "tip off-tip fit", role: "tooltip", hidden: true });
    tip.setAttribute("popover", "manual");
    document.body.append(tip);
  }
  return tip;
}

/** The greyed button `target` is in, if any. */
function offButton(target: EventTarget | null): HTMLElement | null {
  const node = target instanceof Element ? target.closest<HTMLElement>('[aria-disabled="true"]') : null;
  return node && reasons.has(node) ? node : null;
}

/** Shows `text` (a button's reason, or a cut text's whole words) in the tip, under `button`, or over it where the window ends there. */
function show(button: HTMLElement, text = reasons.get(button), whole = false): void {
  if (!text || !button.isConnected) return;
  titleBack();
  const node = tipNode();
  node.textContent = text;
  node.classList.toggle("fit-keep", whole);
  shownFor = button;
  node.hidden = false;
  // Shown anew, so that it stands over a dialog opened since.
  if (typeof node.showPopover === "function") {
    if (node.matches(":popover-open")) node.hidePopover();
    node.showPopover();
  }
  // A button taken from the page, as a list drawn anew takes its old buttons, takes its tip along.
  leaving ??= new MutationObserver(() => {
    if (shownFor && !shownFor.isConnected) hide();
  });
  leaving.observe(document.body, { childList: true, subtree: true });
  place(node, button);
}

/** Places the tip under `button`, or over it where the window ends there. */
function place(node: HTMLElement, button: HTMLElement): void {
  // Measured from the window's corner, so that the last place does not narrow it.
  Object.assign(node.style, { top: "0px", left: "0px" });
  const at = button.getBoundingClientRect();
  const size = node.getBoundingClientRect();
  const below = at.bottom + GAP;
  const top = below + size.height > innerHeight ? at.top - GAP - size.height : below;
  const left = Math.min(Math.max(at.left + at.width / 2 - size.width / 2, GAP), Math.max(innerWidth - size.width - GAP, GAP));
  Object.assign(node.style, { top: `${Math.max(top, 0)}px`, left: `${left}px` });
}

let leaving: MutationObserver | null = null;

function hide(): void {
  titleBack();
  shownFor = null;
  leaving?.disconnect();
  if (!tip) return;
  if (typeof tip.hidePopover === "function" && tip.matches(":popover-open")) tip.hidePopover();
  tip.hidden = true;
}

let listening = false;

/** Listens on the document once, from the first greyed button on. */
function listen(): void {
  if (listening) return;
  listening = true;
  const stop = (event: Event, button: HTMLElement) => {
    event.preventDefault();
    event.stopImmediatePropagation();
    show(button);
  };
  document.addEventListener(
    "click",
    (event) => {
      const button = offButton(event.target);
      if (button) stop(event, button);
    },
    true,
  );
  document.addEventListener(
    "keydown",
    (event) => {
      byKeys = true;
      if (event.key === "Escape") hide();
      const button = (event.key === "Enter" || event.key === " ") && offButton(event.target);
      if (button) stop(event, button);
    },
    true,
  );
  document.addEventListener(
    "pointerdown",
    (event) => {
      byKeys = false;
      if (shownFor && !shownFor.contains(event.target as Node)) hide();
    },
    true,
  );
  document.addEventListener("pointerover", (event) => {
    const button = offButton(event.target);
    if (button && button !== shownFor) return show(button);
    const node = !button && tipped(event.target);
    if (node && node !== shownFor) showWhole(node);
  });
  // A row's link stretched over the row (`.row-link`) takes the pointer from the cut texts under it: they are
  // found by the pointer's place, and their tip goes when the pointer leaves them.
  document.addEventListener("pointermove", (event) => {
    if (offButton(event.target)) return;
    const node = document.elementsFromPoint(event.clientX, event.clientY).map((one) => tipped(one)).find((one) => one && texts.get(one)?.());
    if (node && node !== shownFor) showWhole(node);
    else if (!node && shownFor && texts.has(shownFor) && !shownFor.contains(event.target as Node)) hide();
  });
  document.addEventListener("pointerout", (event) => {
    if (shownFor && shownFor.contains(event.target as Node) && !shownFor.contains(event.relatedTarget as Node | null)) hide();
  });
  // The reason is filled in for every focus, so that what describes the button is never empty or another's; it
  // shows where the focus came by the keyboard.
  document.addEventListener("focusin", (event) => {
    const button = offButton(event.target);
    if (!button && byKeys && event.target instanceof Element) showRow(event.target);
    if (!button) return;
    tipNode().textContent = reasons.get(button)!;
    if (byKeys) show(button);
  });
  document.addEventListener("focusout", (event) => {
    if (shownFor && event.target instanceof Node && event.target.contains(shownFor)) hide();
  });
  // The tip goes with its button where what holds the button scrolls, as a focus by the keyboard scrolls it into
  // view; another scroller leaves it be.
  document.addEventListener(
    "scroll",
    (event) => {
      const scroller = event.target instanceof Document ? event.target.documentElement : event.target;
      if (tip && shownFor && scroller instanceof Node && scroller.contains(shownFor)) place(tip, shownFor);
    },
    true,
  );
}
