// A prompt's list of entries, the panel at the right of its editor (../views/prompt.ts), the shared one of
// ../entry-panel.ts: how many are on, "New entry", a search from FIND_FROM entries, and a line per entry with its
// name, a grey line of who says it and where, and its switch; one is moved by dragging its grip (held, by touch) or
// by Alt+↑/↓ on its line. Default's: how many entries, On and Off in words, no grip, no search, no "New entry".
// Traps: a line's key is its entry's ID, so the focus stays with its entry when the list is drawn anew after a move or
// another window's change; the grip uses pointer events, not HTML drag, so mouse, pen and touch drag alike.
import { el, switchBox } from "../dom";
import { entryPanel, panelLine } from "../entry-panel";
import { icon } from "../icons";
import { wording } from "../language/language";
import { counts, entryLine, entryName, textOf } from "./entries";
import type { PromptEntry } from "../api/generated/PromptEntry";
import type { PromptEditor } from "./prompt-editor";
import { fitText } from "../text-fit";

/** From how many entries the panel has its search (Claude). */
export const FIND_FROM = 9;

/** The panel of `e`'s entries; `addEntry` adds one after the entry shown. */
export function entryList(e: PromptEditor, addEntry: () => void) {
  const asked = { q: "" };
  const words = {
    label: wording("prompt-entries-label"),
    add: wording("prompt-new-entry"),
    find: wording("prompt-find-entry"),
    entry: wording("prompt-head-entry"),
  };
  const shared = entryPanel("prompt-entries", words, asked, addEntry, () => drawLines());
  shared.add.hidden = e.readOnly;
  shared.heads.hidden = e.readOnly;

  /** The entries the search shows, each with its index in the whole list. */
  function shownEntries() {
    const q = asked.q.toLowerCase();
    return e.entries.map((entry, index) => [entry, index] as const).filter(([entry]) => !q || entryName(entry).toLowerCase().includes(q) || textOf(entry).toLowerCase().includes(q));
  }

  function drawLines() {
    const { on, all } = counts(e.entries);
    // Default's panel: how many entries, no search (board PresetDefault).
    shared.counted.textContent = e.readOnly ? wording("prompt-entries-all", { all }) : wording("prompt-entries", { on, all });
    shared.find.hidden = e.readOnly || (e.entries.length < FIND_FROM && !asked.q);
    const shown = shownEntries();
    shared.draw(...shown.map(([entry, index]) => line(entry, index)), !shown.length && el("li", { className: "meta none" }, wording("prompt-no-entry-found")));
  }

  function line(entry: PromptEntry, index: number): HTMLElement {
    const name = entryName(entry);
    const link = fitText(
      el(
        "button",
        { type: "button", className: "entry-link plain-button ink-link item-text", ariaCurrent: index === e.at ? "true" : null, onclick: () => e.choose(index) },
        el("span", { className: "entry-label item-label" }, name),
        fitText(el("span", { className: "meta" }, entryLine(entry)), { lines: 1 }),
      ),
    );
    const on = e.readOnly
      ? el("span", { className: "meta" }, entry.on ? wording("prompt-on") : wording("prompt-off"))
      : switchBox({ checked: entry.on, ariaLabel: name, onchange: () => e.change(entry.id, { on: !entry.on }, true) });
    const li = panelLine(String(entry.id), link, on, !entry.on);
    if (e.readOnly) return li;
    const grip = el("span", { className: "grip", title: wording("prompt-drag"), ariaHidden: "true" }, icon("grip", 16));
    grip.onpointerdown = (event) => {
      event.preventDefault();
      grip.setPointerCapture?.(event.pointerId);
      li.classList.add("dragged");
    };
    grip.onpointerup = (event) => {
      li.classList.remove("dragged");
      const over = document.elementFromPoint(event.clientX, event.clientY)?.closest<HTMLElement>(".entry-line");
      const to = over?.dataset.key ? e.entries.findIndex((one) => String(one.id) === over.dataset.key) : -1;
      if (to >= 0) e.move(entry.id, to);
    };
    grip.onpointercancel = () => li.classList.remove("dragged");
    li.prepend(grip);
    li.onkeydown = (event) => {
      if (!event.altKey || (event.key !== "ArrowUp" && event.key !== "ArrowDown")) return;
      event.preventDefault();
      // The neighbour is the one shown: the search may hide the one next in the list.
      const indexes = shownEntries().map(([, at]) => at);
      const to = indexes[indexes.indexOf(index) + (event.key === "ArrowUp" ? -1 : 1)];
      if (to !== undefined) e.move(entry.id, to);
    };
    return li;
  }

  /** Puts the focus on the line of the entry `id`. */
  const focus = (id: number) => shared.focus(String(id));

  return { panel: shared.panel, drawLines, focus };
}
