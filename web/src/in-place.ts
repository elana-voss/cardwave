// A part of a page written where it stands (`inPlace`): a click or the focus shows a field in its place with what
// it holds, and leaving the field saves. A text being written that is not saved yet is kept as the field's unsaved
// text (`InPlace.keep`, unsaved.ts) and comes back when it is written in again. Its hint ("Click to edit") is the
// tooltip while it is not written in (`InPlace.hint`): shown on hover only, so a touch is not in its way.
// A `plainBox` keeps the words committed while their save is under way, and those of a save that failed, when drawn again
// (`redraw`); leaving it again saves the latter.
// Every field here is a textarea placed by text-fit.ts (grows and shrinks; `Plain.lines` cuts it, a `line` to one line
// and "…", a line takes no line break); its text is set by `setText`. The node itself, read, is a text the module
// places (`fitText`, wraps whole unless its place cut it already).
import { atMost, el } from "./dom";
import { fitField, fitText, setText } from "./text-fit";
import { forget, keep, kept } from "./unsaved";

/** What a field being written in place is told. */
export interface InPlace {
  /** What the field is called, for who cannot see it. */
  label: string;
  /** What it holds as saved, or as waiting to be. */
  value(): string;
  /** What it shows while not written in. */
  show(): (Node | string)[];
  /** Told what was written, where it differs from `value`; may answer, once tried, whether it was saved. */
  commit(text: string): void | Promise<boolean>;
  multiline?: boolean;
  placeholder?: string;
  /** How many signs it takes at most. */
  limit?: number;
  /** Told every letter typed. */
  input?(text: string): void;
  /** Told when it is begun and ended. */
  editing?(on: boolean): void;
  /** Whether it cannot be written in now. */
  blocked?(): boolean;
  /** Whether, not written in, it shows a button to begin (Add tags): then it is a button to who cannot see it. */
  button?(): boolean;
  /** Its tooltip while not written in ("Click to edit"), none while it is. */
  hint?: string;
  /** The name what is written and not saved yet is kept by (unsaved.ts), to come back when it is written in again. */
  keep?(): string | null;
}

/**
 * Makes `node` a thing written where it stands: a click or the focus shows a field in its place with what it
 * holds, and leaving the field saves what was written (Enter too, in a line; Escape in a line takes it back).
 * Answers what begins the writing.
 */
export function inPlace(node: HTMLElement, place: InPlace): () => void {
  fitText(node);
  let field: HTMLTextAreaElement | null = null;
  const read = () => {
    field = null;
    node.tabIndex = 0;
    if (place.hint) node.title = place.hint;
    node.replaceChildren(...place.show());
    if (place.button?.()) node.role = "button";
    else node.removeAttribute("role");
  };
  const begin = () => {
    if (field || place.blocked?.()) return;
    // Begun from elsewhere (a menu's Rename), Escape and Enter give the focus back there.
    const active = document.activeElement;
    const from = active instanceof HTMLElement && active !== document.body && !node.contains(active) ? active : null;
    const now = el("textarea", { className: "in-place" });
    field = now;
    now.value = place.value();
    const key = place.keep?.() ?? null;
    now.ariaLabel = place.label;
    if (place.placeholder) now.placeholder = place.placeholder;
    // Counted as signs, as the server counts them, where `maxLength` counts a 🌊 twice.
    if (place.limit) atMost(now, place.limit);
    // A text grows and shrinks with its words (text-fit.ts), a line takes no break; after `atMost`, so it reads the value held.
    const shown = fitField(now, { oneLine: !place.multiline });
    now.oninput = () => {
      place.input?.(now.value);
      if (key) keep(key, now.value === place.value() ? "" : now.value);
    };
    now.onkeydown = (event) => {
      if (event.key === "Escape" && !place.multiline) setText(now, place.value());
      if (event.key === "Escape" || (event.key === "Enter" && !place.multiline && !event.isComposing)) {
        event.preventDefault();
        now.blur();
        if (from?.isConnected) from.focus();
      }
    };
    now.onblur = () => {
      const text = now.value;
      place.editing?.(false);
      // Unsaved words are let go once saved: a save that fails leaves them to come back.
      if (text.trim() !== place.value().trim()) {
        const saved = Promise.resolve(place.commit(text));
        if (key) void saved.then((done) => done !== false && forget(key));
      } else if (key) forget(key);
      read();
    };
    node.tabIndex = -1;
    node.removeAttribute("role");
    node.removeAttribute("title");
    node.replaceChildren(shown);
    place.editing?.(true);
    now.focus();
    // What was written here and not saved comes back, unless something is typed meanwhile.
    if (key) {
      const was = now.value;
      void kept(key).then((text) => {
        if (text === null || field !== now || now.value !== was) return;
        setText(now, text);
        // Told as typed, so what waits on typing (a new card's New chat) is ready.
        place.input?.(text);
      });
    }
  };
  // Pointed at while it cannot be written in (an AI change waiting with Keep and Undo), it says nothing.
  node.addEventListener("pointerenter", () => {
    if (place.hint && !field) node.title = place.blocked?.() ? "" : place.hint;
  });
  node.addEventListener("focus", begin);
  node.addEventListener("click", begin);
  read();
  return begin;
}

/** What a plain box (`plainBox`) is told: of `InPlace`, what a field always shown needs. */
export type Plain = Pick<InPlace, "label" | "value" | "commit" | "input" | "placeholder" | "keep" | "limit"> & {
  /** One line: Enter leaves it. */
  line?: boolean;
  /** As wide as its words (a name inside a line), not the width it is given. */
  fit?: boolean;
  /** Lines shown while not written in, then "…" (text-fit.ts); a `line` shows 1 unless told. */
  lines?: number;
  /** Told when it is left with nothing to save, once it shows its newest `value` again. */
  left?(): void;
};

/** A plain box: its field, and what shows its `value` anew in it, unless it is being written in (then on leaving). */
export interface PlainBox {
  field: HTMLTextAreaElement;
  /** What goes into the page: the field, or the box holding it and its copy (text-fit.ts). */
  node: HTMLElement;
  redraw(): void;
}

/**
 * A text always shown in a box as written, growing with its words, so a click into it moves nothing: leaving it
 * saves what was written, as `inPlace` does, and what was written and not saved comes back as it is made. What is
 * written is measured against what the box last showed (`base`), not against `value` now: a text changed elsewhere
 * while the box is in use is not saved over by a box left untouched, and shows once it is left.
 */
export function plainBox(place: Plain): PlainBox {
  // Placed by text-fit.ts: a line (a tag, a name) is a field of no line breaks, one line and "…" until written in.
  const field = el("textarea", { className: "plain" });
  field.ariaLabel = place.label;
  // Counted as signs, as the server counts them (`atMost`), before text-fit's listener, which reads the value held.
  if (place.limit) atMost(field, place.limit);
  if (place.placeholder) field.placeholder = place.placeholder;
  const node = fitField(field, { lines: place.lines ?? (place.line ? 1 : 0), words: place.fit, oneLine: place.line });
  const key = place.keep?.() ?? null;
  // What the box last showed of `value`, or last saved: what is written is measured against it. `drawn`: the last
  // `value` it showed, so a box left untouched while its save is under way keeps the words saved, not the old ones.
  let base = "";
  let drawn = "";
  // The words a save failed for: drawn again, the box keeps them (not the text as saved), and leaving it saves them again.
  let unsaved: string | null = null;
  // The words committed whose save is under way: drawn again meanwhile (a card read before the save), the box shows them,
  // not the text as saved, which is the old one until the save is read back.
  let held: string | null = null;
  field.oninput = () => {
    place.input?.(field.value);
    if (key) keep(key, field.value === base ? "" : field.value);
  };
  field.onkeydown = (event) => {
    if (event.key !== "Escape" && !(place.line && event.key === "Enter" && !event.isComposing)) return;
    event.preventDefault();
    field.blur();
  };
  field.onblur = () => {
    const text = field.value;
    if (text.trim() !== base.trim()) {
      base = text;
      // Unsaved words are let go once saved: a save that fails leaves them to come back, and the box to save again.
      const result = place.commit(text);
      if (result instanceof Promise) held = text;
      void Promise.resolve(result).then((done) => {
        if (held === text) held = null;
        if (done !== false) {
          unsaved = null;
          if (key) forget(key);
        } else if (base === text) {
          base = place.value();
          unsaved = text;
        }
        // Drawn again by the save while the words were held: the text as saved, or the words kept, is shown now.
        if (result instanceof Promise) redraw();
      });
      return;
    }
    unsaved = null;
    if (key) forget(key);
    if (place.value() !== drawn) redraw();
    place.left?.();
  };
  const redraw = () => {
    if (document.activeElement === field) return;
    drawn = place.value();
    base = held ?? drawn;
    setText(field, unsaved ?? base);
  };
  redraw();
  // What was written here and not saved comes back, unless something is typed meanwhile.
  if (key) {
    const shown = field.value;
    void kept(key).then((text) => {
      if (text === null || field.value !== shown) return;
      setText(field, text);
      // Told as typed, so what waits on typing (a new card's New chat) is ready.
      place.input?.(text);
    });
  }
  return { field, node, redraw };
}
