// The panel of entries at the right of an entry editor, the lorebook's (views/lorebook.ts) and the prompt's
// (prompts/entry-list.ts), one for both: a count and "New entry", a search, the heads "Entry" and, where an editor words it
// (the lorebook's), "On", and the list, a line per entry with its link and its switch. Each editor fills it, words and lines its own.
// Trap: the lines are drawn anew on every change, so `draw` puts the focus back where it was, on the same line's
// link or switch, found by the line's key (`data-key`, a lorebook entry's reference, a prompt entry's index).
import { el, searchField, type Child } from "./dom";
import { icon } from "./icons";

/** The panel's words: its name, its button, its search, its heads (the switches' column's is optional). */
interface PanelWords {
  label: string;
  add: string;
  find: string;
  entry: string;
  /** The switches' column's head; none where the column needs no word (the prompt's list). */
  on?: string;
}

/** The panel, of the area `area` (its class): `onAdd` for "New entry", `onFind` after `asked` is searched for. */
export function entryPanel(area: string, words: PanelWords, asked: { q: string }, onAdd: () => void, onFind: () => void) {
  const counted = el("span", { className: "label panel-label" });
  const add = el("button", { type: "button", className: "btn btn-quiet btn-fit", onclick: () => onAdd() }, icon("plus", 16), words.add);
  const find = searchField(words.find, words.find, asked, onFind, "w100 bb");
  const head = (text: string) => el("span", { className: "meta fs-caption" }, text);
  const heads = el("div", { className: "entry-heads flex jc-sb", ariaHidden: "true" }, head(words.entry), ...(words.on ? [head(words.on)] : []));
  const lines = el("ul", { className: "rows-plain" });
  const panel = el(
    "aside",
    { className: `${area} entry-panel side-panel bb flex f-col g-12`, ariaLabel: words.label },
    el("div", { className: "flex ai-c jc-sb" }, counted, add),
    find,
    heads,
    lines,
  );
  const lineOf = (key: string) => [...lines.querySelectorAll<HTMLElement>(".entry-line")].find((li) => li.dataset.key === key);

  /** Puts `shown` in the list, the focus kept on the line it was on, on its link or its switch. */
  function draw(...shown: Child[]): void {
    const had = document.activeElement;
    const key = had instanceof HTMLElement && lines.contains(had) ? had.closest<HTMLElement>(".entry-line")?.dataset.key : undefined;
    const onSwitch = had instanceof HTMLElement && had.matches(".switch");
    lines.replaceChildren(...shown.filter((one): one is Node | string => one !== null && one !== false && one !== undefined));
    if (key !== undefined) lineOf(key)?.querySelector<HTMLElement>(onSwitch ? ".switch" : ".entry-link")?.focus();
  }

  /** Puts the focus on the link of the line `key`. */
  const focus = (key: string) => lineOf(key)?.querySelector<HTMLElement>(".entry-link")?.focus();

  return { panel, counted, add, find, heads, lines, draw, focus };
}

/** An entry's line, of key `key`: its link, its switch or what stands for it, marked when the entry is off. */
export function panelLine(key: string, link: HTMLElement, on: HTMLElement | null, off = false): HTMLElement {
  const li = el("li", { className: `entry-line item row item-side item-line g-10${off ? " entry-off" : ""}` }, link, on);
  li.dataset.key = key;
  return li;
}
