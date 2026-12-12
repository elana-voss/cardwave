// The side panel's groups of lines that show their first three until opened (boards "Chat · used in this reply" and
// "Chat · memories read and memorized"): "Used in this reply" is one box of groups, each under a small grey heading
// (`group`); "Memorized from this reply" follows the same rule in its own part's heading line (`foldable`). A group of
// three lines or fewer shows them all with neither count nor chevron; a longer one its first three, its count after
// its name ("Memories · 12") and the chevron "Show all" (pointing up, "Show fewer", while open), the whole heading
// line its target, opening and closing the rest in place. Which groups are open is kept for the reply shown
// (`Opened`): a redraw for the same reply keeps them, another reply starts with all closed. The panel's two parts
// made of them are here too: Used (`usedPart`: lorebook entries, memories as sent, a group per tool fact) and
// Memorized (`memorizedPart`).
import type { CallEnd } from "../api/generated/CallEnd";
import type { ChatView } from "../api/generated/ChatView";
import type { Lore } from "../api/generated/Lore";
import type { MessageView } from "../api/generated/MessageView";
import type { UsedCall } from "../api/generated/UsedCall";
import { el } from "../dom";
import { draw, from, heading, keyOf, lastReply, part, removeButton, type LoreRef, type PanelActions, type Part } from "./panel-parts";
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

const same = (a: LoreRef, b: LoreRef) => keyOf(a) === keyOf(b);

/**
 * "Used in last reply", or "Used in this reply" for a reply chosen with a click: the lorebook entries it was given
 * (those the chat has left out since aside), the memories it was given as sent (`read`) and the tools it called;
 * it counts no tokens, which the reply's statistics do (stats.ts).
 */
export function usedPart(actions: PanelActions): Part {
  const title = heading(wording("panel-used-in-last-reply"));
  const used = el("div", { className: "group used-groups" });
  // How to see another reply's, while the part shows the newest's.
  const hint = el("p", { className: "meta m0" }, wording("panel-click-a-reply"));
  const node = part(title, hint, used);
  const open = opened();
  return {
    node,
    show({ view, locked, chosen }) {
      title.textContent = chosen === null ? wording("panel-used-in-last-reply") : wording("panel-used-in-this-reply");
      hint.hidden = chosen !== null;
      const reply = view.messages.find((message) => message.id === chosen) ?? usedReply(view);
      const removed = view.lorebooks.flatMap((book) => book.removed);
      const entries = (reply?.lore ?? []).filter((lore) => !removed.some((gone) => same(gone, lore)));
      // The lorebook of an entry, which the chat may no longer have (it let the lorebook go, or is with a version of the
      // card without it): the entry is named with it, and without it can no longer be left out.
      const found = entries.map((lore) => view.lorebooks.find((book) => from(book) === from(lore) && book.entries.includes(lore.reference)));
      const kept = found.map((book) => !locked && book !== undefined);
      const rest = reply ? usedFacts(reply) : [];
      const books = found.map((book) => book?.name);
      const read = reply?.read ?? [];
      const id = reply?.id ?? null;
      showing(open, id);
      draw(used, [id, entries, kept, rest, books, read], () => [
        ...group(wording("panel-lorebook-entries"), entries.map((lore, at) => usedRow(actions, lore, kept[at], books[at])), open, "entries"),
        ...group(wording("panel-memories"), read.map(readRow), open, "memories"),
        ...rest.flatMap((fact) => group(fact.about, fact.lines.map(factLine), open, `fact:${fact.about}`)),
      ]);
      // Where the reply used nothing, the part does not show.
      node.hidden = entries.length === 0 && read.length === 0 && rest.length === 0;
    },
  };
}

/** "Memorized from last reply", or "from this reply" for a reply chosen: a line per memory saved from it, as saved; none, no part. */
export function memorizedPart(): Part {
  const title = heading(wording("panel-memorized-from-last-reply"));
  const saved = el("div", { className: "group" });
  // Its heading's line holds the count and the chevron from four memories.
  const head = el("div", { className: "flex ai-c jc-sb used-head" }, title);
  const node = part(head, saved);
  const open = opened();
  return {
    node,
    show({ view, chosen }) {
      const name = chosen === null ? wording("panel-memorized-from-last-reply") : wording("panel-memorized-from-this-reply");
      const reply = view.messages.find((message) => message.id === chosen) ?? usedReply(view);
      const memories = reply?.memories ?? [];
      showing(open, reply?.id ?? null);
      draw(saved, [reply?.id, name, memories], () => {
        const lines = memories.map((text) => el("div", { className: "item item-side" }, el("span", { className: "item-text fs-small lh-snug" }, cut(text))));
        foldable(head, title, name, lines, open, "memorized");
        return lines;
      });
      node.hidden = memories.length === 0;
    },
  };
}

/** Where `cut` cuts (cw-coding's tools/used.rs `MOST`; server-facts.test.ts holds the two equal). */
export const CUT_AT = 80;

/** `text` cut at 80 characters with "…" where it goes on, as the server cuts a tool call's words. */
export function cut(text: string): string {
  const letters = [...text];
  return letters.length > CUT_AT ? `${letters.slice(0, CUT_AT).join("")}…` : text;
}

/** A memory the reply was given, its words as sent; not a control. */
const readRow = (text: string) => groupLine([cut(text)]);

/** A line of a `Fact`, with in grey at its end how it came out where that needs saying. */
type FactLine = { text: string; note?: string };
/** A line of "Used in this reply" besides its lorebook entries: what it is, and under that each of them. */
type Fact = { about: string; lines: FactLine[] };

/** The reply "Used in last reply" tells of: the newest, also where pictures it made came after it as messages of their own. */
export function usedReply(view: ChatView): MessageView | undefined {
  const last = lastReply(view);
  if (!last?.picture) return last;
  const before = view.messages.slice(0, view.messages.indexOf(last)).filter((message) => !message.picture).at(-1);
  return before?.role === "assistant" ? before : last;
}

/** Each built-in tool's name for the user, by the name the server reports it under (a call each, so the build's check of the words sees its key). */
const TOOL_WORDS = new Map([
  ["dice", () => wording("panel-tool-dice")],
  ["suggest_npc_name", () => wording("panel-tool-names")],
  ["web_search", () => wording("panel-tool-web-search")],
  ["read_web_page", () => wording("panel-tool-read-web-page")],
  ["list_files", () => wording("panel-tool-list-files")],
  ["read_file", () => wording("panel-tool-read-file")],
  ["write_file", () => wording("panel-tool-write-file")],
  ["run_command", () => wording("panel-tool-run-command")],
  ["start_coding_task", () => wording("panel-tool-coding-task")],
  ["make_picture", () => wording("panel-tool-make-picture")],
  ["make_tool", () => wording("panel-tool-make-tool")],
  ["cardwave", () => wording("panel-tool-cardwave")],
  ["cardwave_help", () => wording("panel-tool-cardwave-help")],
]);

/** A call's tool by its name for the user; a tool the AI wrote (also where it holds a built-in one's name), or one it made up, goes by its own. */
function toolName({ tool, written }: UsedCall): string {
  return (written ? undefined : TOOL_WORDS.get(tool)?.()) ?? tool;
}

/** How a call came out, where it did not simply succeed. */
function callNote(end: CallEnd): string | undefined {
  switch (end) {
    case "done":
      return undefined;
    case "not_allowed":
      return wording("panel-call-not-allowed");
    case "failed":
      return wording("panel-call-failed");
    case "stopped":
      return wording("panel-call-stopped");
  }
}

/** A tool call as "[tool's name] · [what]", the name alone where there is nothing to say of it. */
function callLine(call: UsedCall): FactLine {
  const name = toolName(call);
  const note = callNote(call.end);
  return { text: call.what ? `${name} · ${call.what}` : name, ...(note ? { note } : {}) };
}

/** The tools a reply called. */
export function usedFacts(reply: MessageView): Fact[] {
  return reply.calls.length ? [{ about: wording("panel-tools-used"), lines: reply.calls.map(callLine) }] : [];
}

/** A tool's call: its line, how it came out in grey at its end where that needs saying. */
const factLine = (line: FactLine) => groupLine(line.note ? [line.text, " ", el("span", { className: "meta" }, line.note)] : [line.text]);

/**
 * A lorebook entry the reply was given: its name and in grey its lorebook ("Lorebook" where the chat no longer has
 * it), with the × that keeps it out of the chat from now on where there is one.
 */
function usedRow(actions: PanelActions, lore: Lore, removable: boolean, book?: string): HTMLElement {
  const line = groupLine(
    [lore.name, " ", el("span", { className: "meta" }, `· ${book ?? wording("page-lorebook")}`)],
    removable && removeButton(wording("panel-remove-from-this-chat-2", { name: lore.name }), () => void actions.setLore(lore, false)),
  );
  line.classList.add("used", "g-8");
  return line;
}
