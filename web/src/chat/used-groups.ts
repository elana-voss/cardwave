// The side panel's groups of lines that show their first three until opened (boards "Chat · used in this reply" and
// "Chat · memories read and memorized"): "Used in this reply" is one box of groups, each under a small grey heading
// (`group`); "Memorized from this reply" follows the same rule in its own part's heading line (`foldable`). A group of
// three lines or fewer shows them all with neither count nor chevron; a longer one its first three, its count after
// its name ("Memories · 12") and the chevron "Show all" (pointing up, "Show fewer", while open), the whole heading
// line its target, opening and closing the rest in place. Which groups are open is kept for the reply shown
// (`Opened`): a redraw for the same reply keeps them, another reply starts with all closed.
import { el } from "../dom";
import { icon } from "../icons";
import { wording } from "../language/language";

/** How many lines of a group show before it is opened. */
export const SHOWN_LINES = 3;

/** The groups opened, by name, while the reply `reply` is shown. */
export type Opened = { reply: number | null; names: Set<string> };

/** No group open. */
export const opened = (): Opened => ({ reply: null, names: new Set() });

/** Keeps the groups open while `reply` is the one shown; another reply closes them all. */
export function showing(open: Opened, reply: number | null): void {
  if (open.reply === reply) return;
  open.reply = reply;
  open.names.clear();
}

/**
 * Gives the heading line `head`, whose words are `label`, the group's name `name` and, from four `lines`, its count
 * and the chevron that opens and closes them; `key` names the group in `open`.
 */
export function foldable(head: HTMLElement, label: HTMLElement, name: string, lines: HTMLElement[], open: Opened, key: string): void {
  const folds = lines.length > SHOWN_LINES;
  label.textContent = folds ? wording("panel-group-count", { name, count: lines.length }) : name;
  const was = head.querySelector<HTMLButtonElement>(".used-more");
  head.classList.toggle("folds", folds);
  head.onclick = null;
  if (!folds) return was?.remove();
  // The chevron is kept when its lines are drawn anew, and so its focus: in a part's heading line (Memorized) it is
  // outside what panel.ts `draw` redraws, which keeps the focus only of its own controls (`data-key`).
  const more = was ?? el("button", { type: "button", className: "btn btn-quiet btn-icon btn-sm used-more" });
  more.dataset.key = `more:${key}`;
  const shown = () => {
    const now = open.names.has(key);
    lines.forEach((line, at) => (line.hidden = !now && at >= SHOWN_LINES));
    const says = now ? wording("panel-show-fewer") : wording("panel-show-all");
    more.ariaLabel = says;
    more.title = says;
    more.ariaExpanded = String(now);
    more.replaceChildren(icon(now ? "up" : "down", 16));
  };
  // A click on the chevron reaches the line too: one toggle.
  head.onclick = () => {
    if (!open.names.delete(key)) open.names.add(key);
    shown();
  };
  if (!was) head.append(more);
  shown();
}

/** A group of the box: its small grey heading over its lines, folded from four (`foldable`). */
export function group(name: string, lines: HTMLElement[], open: Opened, key: string): HTMLElement[] {
  if (lines.length === 0) return [];
  const label = el("span", { className: "meta" });
  const head = el("div", { className: "item used-head" }, label);
  foldable(head, label, name, lines, open, key);
  return [head, ...lines];
}

/** A line of a group: its words in the small text, and what follows them (a lorebook entry's ×). */
export function groupLine(words: (string | HTMLElement)[], ...after: (HTMLElement | false)[]): HTMLElement {
  return el("div", { className: "item used-line" }, el("span", { className: "item-text" }, el("span", { className: "entry-name fs-small lh-snug" }, ...words)), ...after);
}
