// How a field is placed by its text (milestone 248), one module for every place: `fitField` makes a textarea grow and
// shrink with its words (`field-sizing: content`, text-fit.css), held to `max` lines where given, and, with `lines`,
// cut to that many lines and "…" while not written in, whole once written in. `oneLine` fields take no line break:
// typed ones are refused, pasted or dropped ones become spaces. `setText` is the one way a fitted field's text is set
// from code, so its copy and its measured height follow. Only placement: no colour, font, size or spacing.
//
// `fitText` places a read-only text the same way: cut to `lines` (a control's label, `control`, at one line), a
// tooltip with its whole words while it is cut (off.ts `tipWith`); `unbroken`, `balance` and `middle` (a file path,
// its words set by `setWords`) as their fields say. The app's own buttons (`.btn`, `.rbtn`, a `.lst`'s) keep their
// label on one line by text-fit.css alone: they are made in many places, by no one maker.
//
// Traps: a cut field is a grid box (`.fit-box`) holding the textarea and an aria-hidden copy of its words in the same
// cell; the copy shows the cut text in the field's own font (`followFont`), and with `words` gives the box its width,
// so the textarea is `width: 0; min-width: 100%`. Without `field-sizing` heights are measured (`measuring`).
// The observers of fields and texts are shared; a screen's end lets go of its own (`letGo`, called by shell/tabs.ts).
import { tipWith } from "./off";
import { remembered } from "./storage";
import { LOOK } from "./theme";

/** How a field is placed. */
export interface Fit {
  /** Lines shown while not written in, then "…"; none (0): the field shows all it holds. */
  lines?: number;
  /** As wide as its words (a name in a line), not the width it is given. */
  words?: boolean;
  /** One line of words: a line break typed is refused, one pasted or dropped is a space. */
  oneLine?: boolean;
  /** Lines it grows to at most, then it scrolls. */
  max?: number;
}

/** How a read-only text is placed. */
export interface TextFit {
  /** 1: one line and "…"; n: wraps, "…" after n lines; 0 (none): wraps whole. A control's label is 1. */
  lines?: number;
  /**
   * Where a cut text is shown whole: `focus` while it holds the focus (written in), `button` while the place's
   * "Show all" has set `data-shown` on it, `none` (the default) never; but for `button`, its tooltip shows it whole
   * while it is cut.
   */
  whole?: "focus" | "button" | "none";
  /**
   * `keep`: its line breaks and spaces shown as written (code, a chat's text); `lines`: its line breaks kept, its
   * spaces folded as the page's (a card's text); else both fold as the page's.
   */
  breaks?: "keep" | "lines";
  /** Cut by fading out its last line rather than by "…" (Showcase's long fields, with "Show all"). */
  fade?: boolean;
  /** A control's label (a button, a pill, a segment): one line and "…", and the control holding it may narrow. */
  control?: boolean;
  /** One line never cut, its place as wide as it (a poster's title line, laid out by its script); `lines` is left 0. */
  unbroken?: boolean;
  /** Its lines balanced in length (a poster's tagline). */
  balance?: boolean;
  /**
   * A file path, its words set by `setWords`: whole where its box holds it on one line, else cut in its middle at its
   * separators ("C:\\Users\\…\\Documents", `middleCuts`), down to its start and its own name, which wraps where still
   * too wide; its tooltip shows it whole while it is cut. `lines` is left 0.
   */
  middle?: boolean;
}

/** Whether `node`'s words are cut now: more of them than it shows, down or across. */
const isCut = (node: HTMLElement): boolean => node.scrollHeight > node.clientHeight + 1 || node.scrollWidth > node.clientWidth + 1;

/**
 * Places the read-only text `node` as `fit` says (classes and `--fit-lines`, text-fit.css), its whole words kept in
 * the page. Where it is cut, a tooltip shows them whole (off.ts `tipWith`: on hover, also under a row's stretched
 * link, and on a keyboard focus of the row); a control narrows with its label. One line (`lines: 1`) needs a block
 * box: a block, an inline block or a flex or grid item. Returns `node`.
 */
export function fitText<T extends HTMLElement>(node: T, fit: TextFit = {}): T {
  const lines = fit.control ? 1 : (fit.lines ?? 0);
  const whole = fit.whole ?? "none";
  node.classList.add("fit");
  if (lines > 0) {
    node.classList.add(fit.fade ? "fit-fade" : lines === 1 ? "fit-line" : "fit-clamp");
    node.style.setProperty("--fit-lines", String(lines));
  }
  if (whole !== "none") node.dataset.whole = whole;
  if (fit.breaks) node.classList.add(fit.breaks === "keep" ? "fit-keep" : "fit-lines");
  if (fit.control) node.classList.add("fit-control");
  if (fit.unbroken) node.classList.add("fit-unbroken");
  if (fit.balance) node.classList.add("fit-balance");
  if (lines > 0 && whole !== "button") tipWith(node, () => (isCut(node) ? (node.textContent ?? "").trim() || null : null));
  if (fit.middle) {
    paths.set(node, node.textContent ?? "");
    tipWith(node, () => {
      const path = paths.get(node) ?? "";
      return node.textContent !== path || isCut(node) ? path : null;
    });
    // Only a change of width cuts anew: the height is the cut's own doing (one line, or the shortest cut wrapped).
    pathSizes ??= watcher((entry) => {
      const box = entry.target as HTMLElement;
      if (widths.get(box) === entry.contentRect.width) return;
      widths.set(box, entry.contentRect.width);
      cutMiddle(box);
    });
    watch(pathSizes, node);
  }
  return node;
}

/** The whole path of each `middle` text. */
const paths = new WeakMap<HTMLElement, string>();
/** Cuts each `middle` text anew when its box's size changes. */
let pathSizes: ResizeObserver | null = null;

/** What each of this module's observers of fields and texts watches, so that a screen's end lets go of them. */
const watched = new Map<ResizeObserver, Set<Element>>();
/** What an observer found in the page once: out of it later, and in no kept tab's screen, it was drawn away. */
const shown = new WeakSet<Element>();

/** An observer of fields or texts that calls `each` for each entry, its targets let go by `letGo`. */
function watcher(each: (entry: ResizeObserverEntry) => void): ResizeObserver {
  const observer = new ResizeObserver((entries) =>
    entries.forEach((entry) => {
      if (entry.target.isConnected) shown.add(entry.target);
      each(entry);
    }),
  );
  watched.set(observer, new Set());
  return observer;
}

/** `observer` watches `target` until `letGo` lets it go. */
function watch(observer: ResizeObserver, target: Element): void {
  observer.observe(target);
  watched.get(observer)?.add(target);
}

/**
 * A screen ended (shell/tabs.ts `drop`): its fields and texts are let go, and with them each one shown once (or in
 * the page at an earlier end) and now drawn away, out of the page and in no kept tab's screen (a redraw's, a closed dialog's). A tab's screen kept out
 * of view holds `data-tab` on its root and keeps its own, so it comes back fitted.
 */
export function letGo(screen: Element): void {
  for (const [observer, targets] of watched) {
    for (const target of targets) {
      // One in the page now counts as shown, though hidden its observer never found it.
      if (target.isConnected) shown.add(target);
      const away = shown.has(target) && !target.isConnected && !(target.getRootNode() as Element).hasAttribute?.("data-tab");
      if (!away && !screen.contains(target)) continue;
      observer.unobserve(target);
      targets.delete(target);
    }
  }
}
/** Each `middle` text's width when it was last cut. */
const widths = new WeakMap<Element, number>();

/**
 * `path` whole, then cut in its middle at its separators a part more each time, down to its start and its own name
 * ("C:\\Users\\…\\Documents"): a start of separators ("/", a share's "\\\\") is kept whole, one at the end is no part.
 */
export function middleCuts(path: string): string[] {
  const lead = /^[\\/]*/.exec(path)![0];
  const parts = path.slice(lead.length).split(/[\\/]+/).filter(Boolean);
  const sign = path.includes("\\") ? "\\" : "/";
  const cuts = [path];
  for (let keep = parts.length - 2; keep >= 1; keep--) cuts.push(lead + [...parts.slice(0, keep), "…", parts[parts.length - 1]].join(sign));
  return cuts;
}

/** Shows the longest of `node`'s middle cuts its box holds on one line; the shortest wraps where none fits. */
function cutMiddle(node: HTMLElement): void {
  const cuts = middleCuts(paths.get(node) ?? "");
  node.classList.add("fit-line");
  for (const cut of cuts) {
    node.textContent = cut;
    if (!isCut(node)) return;
  }
  node.classList.remove("fit-line");
}

/** Sets the words of `node`, a text placed by `fitText`: a `middle` one keeps them whole and is cut to its box anew. */
export function setWords(node: HTMLElement, words: string): void {
  if (!paths.has(node)) {
    node.textContent = words;
    return;
  }
  paths.set(node, words);
  cutMiddle(node);
}

/** An aria-hidden span of the module's own (it imports no dom.ts, which uses it). */
function span(className: string, text = ""): HTMLSpanElement {
  const node = Object.assign(document.createElement("span"), { className, textContent: text });
  node.ariaHidden = "true";
  return node;
}

/** A text's line breaks, and the spaces around them, as one space: what a one-line field takes from a paste. */
export function oneLine(text: string): string {
  return text.replace(/\s*[\r\n\u2028\u2029]+\s*/g, " ");
}

/** What follows a fitted field's text: its copy and, where measured, its height. */
const follows = new WeakMap<HTMLTextAreaElement, () => void>();

/** Whether heights are measured here rather than by the browser: where `field-sizing` is missing, or with
 *  `remembered("text-fit-fallback") === "1"` (set by e2e/tests/10-text-fit.spec.ts). Then the root gets `fit-measured`,
 *  and a height is measured on input, `setText`, the field's resize, the look's change (`LOOK`) and the root's text
 *  size (a probe of one line). */
let measured: boolean | null = null;
const measuring = (): boolean => {
  if (measured !== null) return measured;
  measured = !(window.CSS?.supports?.("field-sizing", "content") ?? false) || remembered("text-fit-fallback") === "1";
  if (measured) {
    document.documentElement.classList.add("fit-measured");
    const all = () => document.querySelectorAll<HTMLTextAreaElement>("textarea.fit-grow").forEach(measure);
    document.addEventListener(LOOK, () => requestAnimationFrame(all));
    // The root's text size changes no field's width: a line's height tells it.
    const probe = span("fit-probe", "x");
    document.documentElement.append(probe);
    new ResizeObserver(all).observe(probe);
  }
  return measured;
};

/** A measured field's height: its words' (`height: auto` then `scrollHeight`), as its box sizing counts it. */
function measure(field: HTMLTextAreaElement): void {
  if (!field.isConnected) return;
  field.style.height = "auto";
  // Not shown yet: nothing to measure until its observer finds it shown.
  if (field.scrollHeight === 0) {
    field.style.removeProperty("height");
    return;
  }
  // `scrollHeight` holds the padding: a content-box field (the composer) leaves it out of its height, a border-box one adds its border.
  const style = getComputedStyle(field);
  const extra = style.boxSizing === "border-box" ? field.offsetHeight - field.clientHeight : -(parseFloat(style.paddingTop) + parseFloat(style.paddingBottom));
  field.style.height = `${field.scrollHeight + extra}px`;
}

/** What of a field's look places its words: its copy takes them, so that the copy's lines are the field's. */
const FONT = ["font-family", "font-size", "font-style", "font-weight", "font-stretch", "line-height", "letter-spacing", "word-spacing", "text-transform"];
/** The copy of each cut field. */
const copies = new WeakMap<HTMLTextAreaElement, HTMLElement>();
/** Has a copy take its field's font when the field is first shown (and resized, which its font may have done). */
let shownFields: ResizeObserver | null = null;
/** Measures a field anew when it is resized, where heights are measured (`measuring`). */
let measuredFields: ResizeObserver | null = null;

/** `copy` takes `field`'s font, as its own rules set it in this place, look and window. */
function takeFont(field: HTMLTextAreaElement, copy: HTMLElement): void {
  if (!field.isConnected) return;
  const style = getComputedStyle(field);
  for (const key of FONT) if (copy.style.getPropertyValue(key) !== style.getPropertyValue(key)) copy.style.setProperty(key, style.getPropertyValue(key));
}

/** Every shown copy takes its field's font anew: the look changed, or the window crossed 600 px (dom.ts `SMALL`, not imported: dom.ts imports this module). */
const fontsAnew = () =>
  document.querySelectorAll<HTMLTextAreaElement>(".fit-box > textarea").forEach((field) => {
    const copy = copies.get(field);
    if (copy) takeFont(field, copy);
  });

/** Has `copy` follow `field`'s font from now on: when the field is first shown or resized, on the look's change
 *  (`LOOK`) and when the window crosses 600 px. */
function followFont(field: HTMLTextAreaElement, copy: HTMLElement): void {
  copies.set(field, copy);
  if (!shownFields) {
    shownFields = watcher(({ target }) => {
      const copy = copies.get(target as HTMLTextAreaElement);
      if (copy) takeFont(target as HTMLTextAreaElement, copy);
    });
    document.addEventListener(LOOK, () => requestAnimationFrame(fontsAnew));
    matchMedia("(max-width: 600px)").addEventListener("change", fontsAnew);
  }
  watch(shownFields, field);
}

/** Sets a field's text from code, so what follows it (its copy, its measured height) does. */
export function setText(field: HTMLTextAreaElement | HTMLInputElement, text: string): void {
  field.value = text;
  if (field instanceof HTMLTextAreaElement) follows.get(field)?.();
}

// A press outside a cut field written in: its box keeps its height until that click is done (`held`), so what was
// under the pointer stays. Taken at the press, before the field's blur, whose layout already has the field cut.
const cutBoxes = new WeakMap<HTMLTextAreaElement, HTMLElement>();
const held = new Set<HTMLElement>();
let listening = false;
const listen = () => {
  if (listening) return;
  listening = true;
  document.addEventListener(
    "pointerdown",
    (event) => {
      const field = document.activeElement;
      const box = field instanceof HTMLTextAreaElement ? cutBoxes.get(field) : undefined;
      if (!box || box.contains(event.target as Node | null)) return;
      box.style.minHeight = `${box.getBoundingClientRect().height}px`;
      held.add(box);
    },
    true,
  );
  const release = () =>
    setTimeout(() => {
      for (const box of held) box.style.removeProperty("min-height");
      held.clear();
    });
  document.addEventListener("pointerup", release, true);
  document.addEventListener("pointercancel", release, true);
};

/**
 * Places `field` by its text as `fit` says. Answers the node to put in the page: the field, or the box holding it
 * and its copy where it is cut (`lines`) or as wide as its words.
 */
export function fitField(field: HTMLTextAreaElement, fit: Fit = {}): HTMLElement {
  const lines = fit.lines ?? 0;
  field.rows = 1;
  field.classList.add("fit-grow");
  if (fit.max) {
    field.classList.add("fit-max");
    field.style.setProperty("--fit-max", String(fit.max));
  }
  if (fit.oneLine) noBreaks(field);
  const boxed = lines > 0 || fit.words === true;
  const copy = boxed ? span("fit-copy") : null;
  const node = copy ? Object.assign(document.createElement("span"), { className: fit.words ? "fit-box fit-words" : "fit-box" }) : field;
  if (copy) {
    node.append(field, copy);
    followFont(field, copy);
  }
  if (lines > 0) node.style.setProperty("--fit-lines", String(lines));
  const follow = () => {
    if (copy) {
      // Empty, the copy holds the placeholder, for the width; the field shows the placeholder itself.
      copy.textContent = field.value || field.placeholder;
      node.toggleAttribute("data-empty", !field.value);
    }
    if (measuring()) measure(field);
  };
  follows.set(field, follow);
  field.addEventListener("input", follow);
  if (measuring()) watch((measuredFields ??= watcher(({ target }) => measure(target as HTMLTextAreaElement))), field);
  if (lines > 0) {
    listen();
    cutBoxes.set(field, node);
  }
  follow();
  return node;
}

/** A field of one line: Enter's and a paste's line breaks never reach it (the input's own check is the last net). */
function noBreaks(field: HTMLTextAreaElement): void {
  field.addEventListener("beforeinput", (event) => {
    if (event.inputType === "insertLineBreak" || event.inputType === "insertParagraph") return event.preventDefault();
    const text = event.dataTransfer?.getData("text/plain") ?? event.data;
    if ((event.inputType === "insertFromPaste" || event.inputType === "insertFromDrop") && text && /[\r\n\u2028\u2029]/.test(text)) {
      event.preventDefault();
      // `execCommand` is the one way to insert that the field's undo keeps; its answer is false only where it is unsupported.
      if (!document.execCommand("insertText", false, oneLine(text))) field.setRangeText(oneLine(text), field.selectionStart, field.selectionEnd, "end");
    }
  });
  field.addEventListener("input", () => {
    if (!/[\r\n\u2028\u2029]/.test(field.value)) return;
    // The caret stays after the same words: a run of breaks and spaces before it became one space.
    const at = oneLine(field.value.slice(0, field.selectionStart)).length;
    field.value = oneLine(field.value);
    field.setSelectionRange(at, at);
  });
}
