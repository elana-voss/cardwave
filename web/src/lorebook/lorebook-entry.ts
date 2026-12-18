// The lorebook editor's state (`Book`), which views/lorebook.ts makes, and its entry's column (`drawEntry`, with
// "More settings" in `morePart`): each part is saved as it is left, as a card's texts are, with no Save and no
// Cancel. The name is written where it stands (`plainBox`), as is Content, a card's text block with its AI tools
// and versions (`textBlock` of card-block.ts, its `CardPage` the entry). The entry's "…" has Rename and "Delete
// entry" (`drop`, with the notice's Undo). A new entry is kept once it has a name (`drawNew`).
//
// Saves go one after the other (`saveEntry`, `Book.queue`), so a keyword and a switch changed quickly are both
// kept; why one failed stands over the editor. A list's change (a keyword, a name of "Known by") is made onto the
// list as read at its save, so another window's words stay. A reading anew updates the column's parts in place
// (`drawIfChanged`, the card page's way, ../card/card-parts.ts): the name unless written in, keywords as chips kept
// by their words, Content through its `redrawTexts`, the AI's change and "Known by" as keyed parts, the other
// controls' values, a field written in kept. Only another entry, a new one or none draws the column anew
// (`replaceChildren`), and that not while it is in use (../in-use.ts, a pressed pointer too), its focus kept. The header's AI tools'
// changes waiting for Keep stand over the entry (`proposalBox` of lore-tools.ts).
import { addEntry, changeEntry, entryDrafts, removeEntry, restoreEntry, type LoreOf } from "../api/client";
import type { EditEntry } from "../api/generated/EditEntry";
import type { EntryChange } from "../api/generated/EntryChange";
import type { LorebookEdit } from "../api/generated/LorebookEdit";
import type { SelectiveLogic } from "../api/generated/SelectiveLogic";
import type { Trigger } from "../api/generated/Trigger";
import { redrawTexts, textBlock, type CardPage } from "../card/card-block";
import { part } from "../card/card-parts";
import { plainBox } from "../in-place";
import { announce, el, failure, markChosen, moreOpener, NARROW, reason, segmented, switchBox } from "../dom";
import { setText } from "../text-fit";
import { menu } from "../dialogs";
import { count, field, labelled } from "../edit-form";
import { edited, keys, NEW, said } from "./entry";
import { afterRelease, inUse, keepingFocus, pointerPressed } from "../in-use";
import { knownBy } from "./known-by";
import { proposalBox, type Proposal } from "./lore-tools";
import { MAX_NAME } from "./lorebook-dialog";
import { wording } from "../language/language";
import { fitText } from "../text-fit";

/** The editor of one lorebook: what it shows, and its parts. */
export interface Book {
  /** Which lorebook it is: of the library, or a card's own. */
  readonly of: LoreOf;
  /** The lorebook's address, and the entry it names. */
  readonly base: string;
  at: string | null;
  /** The lorebook as the server gave it. */
  book: LorebookEdit | null;
  /** The names of the library's characters, which an entry's "Known by" offers; `null` where they could not be read. */
  characters: string[] | null;
  /** Whether "More settings" is open. It stays so from one entry to the next. */
  more: boolean;
  /** The column's shape as drawn (`shapeOf`: the entry's reference, a new entry, none); nothing before it was drawn. */
  drawn: string | null | undefined;
  /** The saves on their way, one after the other. */
  queue: Promise<void>;
  /** Aborted as the page is left: an AI tool on its way, the whole lorebook's or Content's, asks the model no more. */
  readonly leaving: AbortController;
  /** The changes of the header's AI tools that wait for Keep or Undo, by entry. */
  proposed: Map<string, Proposal>;
  readonly node: HTMLElement;
  readonly page: HTMLElement;
  readonly notice: HTMLElement;
  /** The bar over the entry of the header's AI tools (lore-tools.ts). */
  readonly bar: HTMLElement;
  readonly column: HTMLElement;
  readonly lines: HTMLElement;
  attempt(action: () => Promise<void>, name?: string): Promise<boolean>;
  /** Reads the lorebook anew, and draws its list. */
  reload(): Promise<void>;
  /** Shows the entry the address names: its line marked, and its column. */
  show(): void;
  /** Draws the list's lines and the entry's column anew, where it is. */
  redraw(): void;
}

/** What the triggers are called, in the order they are offered. */
const triggers = (): [Trigger, string][] => ([
  ["keyword", wording("lorebook-entry-keywords")],
  ["always", wording("lorebook-entry-always")],
  ["vector", wording("lorebook-entry-by-meaning")],
]);

/** What the secondary keywords may ask for. */
const logics = (): [SelectiveLogic, string][] => ([
  ["and_any", wording("lorebook-entry-any-of-these")],
  ["and_all", wording("lorebook-entry-all-of-these")],
  ["not_any", wording("lorebook-entry-none-of-these")],
  ["not_all", wording("lorebook-entry-not-all-of-these")],
]);

/** A choice of several under its name, with what is to be said of it under it. */
const choice = (name: string, control: HTMLElement, hint?: string): HTMLElement => labelled(name, control, hint && el("p", { className: "meta" }, hint));

/** A switch with what it does at its left, as wide as the column. */
function flag(name: string, on: boolean, set: (on: boolean) => void): HTMLElement {
  const toggle = switchBox({ checked: on });
  toggle.onchange = () => set(toggle.checked);
  return el("label", { className: "flex ai-c jc-sb" }, el("span", { className: "label" }, name), toggle);
}

export const address = (b: Book, reference: string | null) => (reference === null ? b.base : `${b.base}/${encodeURIComponent(reference)}`);

/** The entry `reference` as last read. */
export const entryAt = (b: Book, reference: string) => b.book?.entries.find((entry) => entry.reference === reference) ?? null;

/** The entry in view: the one the address names, or the first; none where the lorebook has none, or not that one. */
export function current(b: Book): EditEntry | null {
  if (!b.book) return null;
  if (b.at === NEW) return b.book.blank;
  return (b.at === null ? b.book.entries[0] : entryAt(b, b.at)) ?? null;
}

/** The words under an entry's name in the list, with whether an AI change of it waits. */
export const under = (b: Book, entry: EditEntry) => (b.proposed.has(entry.reference) ? wording("lorebook-entry-ai-change", { said: said(entry) }) : said(entry));

/** Shows the entry `reference` without a new step in the history: the address before names what is gone. */
export function place(b: Book, reference: string | null): void {
  history.replaceState(null, "", address(b, reference));
  b.at = reference;
  b.show();
}

/** A change of an entry: given, or made at its save from the entry as read then (`null`: no longer there). */
type Change = EntryChange | ((now: EditEntry | null) => EntryChange);

/** A change saved by the column. */
type Put = (change: Change) => void;

/**
 * Saves `change` of the entry `reference` after the saves before it, its new words a version made by `made`, and
 * reads the lorebook anew. Why it failed stands over the editor; the answer fails then too.
 */
export function saveEntry(b: Book, reference: string, change: Change, made?: string): Promise<void> {
  const done = b.queue.then(async () => {
    const asked = typeof change === "function" ? change(entryAt(b, reference)) : change;
    await changeEntry(b.of, reference, asked, made);
    await b.reload();
  });
  b.queue = done.catch((error) => void b.notice.replaceChildren(failure(reason(error))));
  return done;
}

/** What shows the entry read anew in the parts of the column drawn for the editor, in place. */
const updates = new WeakMap<Book, () => void>();

/** Which column the entry in view is drawn as: its entry's, a new entry's, or none (the address naming one or not). */
function shapeOf(b: Book): string {
  if (b.at === NEW) return NEW;
  return current(b)?.reference ?? `none ${b.at === null}`;
}

/**
 * Shows the entry as read now, once the saves on their way are done: in the column's parts in place, each part in
 * use kept (`drawEntry`). A column of another shape (the entry gone) is drawn anew only once nothing of it is in use
 * (a field written in, a menu open, Content's tools at work or their change waiting) and no pointer is pressed; then when
 * that ends (views/lorebook.ts's focusout, Content's `idle`, the pointer's release), the focus given back (`keepingFocus`).
 */
export async function drawIfChanged(b: Book): Promise<void> {
  await b.queue;
  if (b.drawn === undefined) return;
  if (shapeOf(b) === b.drawn) return updates.get(b)?.();
  if (inUse(b.column)) return void (pointerPressed() && afterRelease(() => void drawIfChanged(b)));
  keepingFocus(b.column, () => drawEntry(b));
}

/**
 * Draws the column of the entry in view: anew (`replaceChildren`) only for another entry, a new one or none; the
 * entry it shows is updated in place, once the saves on their way are done (`drawIfChanged`).
 */
export function drawEntry(b: Book): void {
  if (!b.book) return;
  b.column.hidden = false;
  const shape = shapeOf(b);
  if (shape === b.drawn) return void drawIfChanged(b);
  b.drawn = shape;
  updates.delete(b);
  const given = current(b);
  if (!given) {
    b.column.replaceChildren(el("p", { className: "meta" }, b.at === null ? wording("lorebook-entry-this-lorebook-has-no") : wording("lorebook-entry-this-lorebook-has-no-2")));
    return;
  }
  if (b.at === NEW) return drawNew(b);
  const reference = given.reference;
  const entry = structuredClone(given);
  const put: Put = (change) => void saveEntry(b, reference, change).catch(() => undefined);
  const keywords = keys(wording("lorebook-entry-keywords"), wording("lorebook-entry-add-a-keyword"), entry.keywords, (key, added) =>
    put((now) => ({ keywords: edited(now?.keywords ?? entry.keywords, key, added) })),
  );
  // Keywords are what an entry is used by, but for one that is always used.
  // The hint is of "By meaning" alone: the other two say what they do by their names.
  const meaningHint = el("p", { className: "meta" }, wording("lorebook-entry-by-meaning-used-when"));
  const usedBy = (trigger: Trigger) => {
    keywords.node.hidden = trigger === "always";
    meaningHint.hidden = trigger !== "vector";
  };
  const used = segmented(wording("lorebook-entry-used-when"), triggers(), entry.trigger, (trigger) => {
    usedBy(trigger);
    put({ trigger });
  });
  usedBy(entry.trigger);
  const head = entryHead(b, given);
  // Keep and Undo stay where they are while the change and the words it is shown against are the same.
  const proposal = part(
    () => JSON.stringify([b.proposed.get(reference) ?? null, ...(({ content, keywords, secondary }) => [content, keywords, secondary])(entryAt(b, reference) ?? given)]),
    () => [proposalBox(b, entryAt(b, reference) ?? given) ?? []].flat(),
  );
  const more = morePart(b, entry, put);
  b.column.replaceChildren(
    head.node,
    ...proposal.nodes,
    el("div", { className: "fld" }, el("span", { className: "label" }, wording("lorebook-entry-used-when")), used, meaningHint),
    keywords.node,
    contentBlock(b, reference),
    ...more.nodes,
  );
  updates.set(b, () => {
    const now = entryAt(b, reference);
    if (!now) return;
    head.update();
    proposal.update();
    markChosen(used, triggers(), now.trigger);
    usedBy(now.trigger);
    keywords.update(now.keywords);
    // Content, unless it is written in or its own tools are open (card-block.ts `free`).
    redrawTexts(b.column);
    more.update(now);
  });
}

/** The entry's name, written where it stands, and its "…": Rename and Delete entry; with what shows its name read anew. */
function entryHead(b: Book, given: EditEntry): { node: HTMLElement; update(): void } {
  const name = fitText(el("h2", { className: "entry-name m0 fs-title semi" }));
  /** The name shown while its save waits: the entry read has it only once saved. */
  let held: string | null = null;
  const box = plainBox({
    label: wording("lorebook-entry-entry-name"),
    value: () => held ?? (entryAt(b, given.reference)?.name || given.label),
    line: true,
    fit: true,
    limit: MAX_NAME,
    // An entry keeps a name: one emptied is not saved.
    commit: (text) => {
      if (!text.trim()) return box.redraw();
      held = text.trim();
      void saveEntry(b, given.reference, { name: held })
        .catch(() => undefined)
        .then(() => {
          held = null;
          box.redraw();
        });
    },
  });
  name.replaceChildren(box.node);
  const rename = () => {
    box.field.focus();
    box.field.select();
  };
  const items = [
    { label: wording("voices-rename"), shape: "edit" as const, action: rename },
    { label: wording("lorebook-entry-delete-entry"), shape: "trash" as const, danger: true, action: () => void b.attempt(() => drop(b, entryAt(b, given.reference) ?? given)) },
  ];
  // The name read anew shows unless it is being written (`plainBox`).
  return { node: el("div", { className: "edit-head flex ai-c g-4" }, name, menu(wording("lorebook-entry-entry-menu"), items)), update: box.redraw };
}

/** The entry's Content: a text block with its AI tools and versions, saved as it is left. */
function contentBlock(b: Book, reference: string): HTMLElement {
  const page: CardPage<EntryChange> = {
    card: () => 0,
    unsaved: (text) => `lorebook.${JSON.stringify(b.of)}.${text}`,
    save: async (change, made) => {
      const asked: EntryChange = {};
      change(asked);
      // Why it failed stands over the editor, and the block shows the words as they are kept.
      return saveEntry(b, reference, asked, made).then(
        () => true,
        () => false,
      );
    },
    drafts: (of) => entryDrafts(b.of, of),
    attempt: b.attempt,
    notice: b.notice,
    gone: b.leaving.signal,
    opened: new Set(),
    plain: true,
    // A change read while its tools were at work is drawn once they are put away.
    idle: () => void drawIfChanged(b),
  };
  return textBlock(page, {
    label: wording("lorebook-entry-content"),
    what: wording("lorebook-entry-what-the-ai-is"),
    about: wording("lorebook-entry-about"),
    read: () => entryAt(b, reference)?.content ?? "",
    write: (change, text) => (change.content = text),
    reference: () => reference,
  });
}

/** The column of a new entry: its name, written in the heading's place as a made entry's is, with which it is kept; a name that could not be kept is written there again, to be tried anew. */
function drawNew(b: Book): void {
  const heading = fitText(el("h2", { className: "entry-name m0 fs-title semi" }));
  let adding = false;
  // Answers whether the entry was added: the name box saves again only after one that was not.
  const add = (text: string): Promise<boolean> | void => {
    const name = text.trim();
    if (!name || adding) return;
    adding = true;
    return b.attempt(async () => {
      const added = await addEntry(b.of, { name });
      await b.reload();
      announce(wording("lorebook-entry-entry-added"));
      place(b, added.reference);
      // The name's field is gone with its column (a Tab from it left for the list's button): typing goes on in "Used when".
      b.column.querySelector<HTMLElement>("[role=group] button[aria-pressed=true]")?.focus();
    }).then((done) => {
      adding = done;
      if (done || !heading.isConnected) return done;
      // Written again, to be tried anew.
      setText(box.field, text);
      box.field.dispatchEvent(new Event("input"));
      box.field.focus();
      return false;
    });
  };
  const box = plainBox({
    label: wording("lorebook-entry-entry-name"),
    placeholder: wording("lorebook-entry-name-the-entry"),
    value: () => "",
    line: true,
    fit: true,
    limit: MAX_NAME,
    commit: add,
  });
  heading.replaceChildren(box.node);
  b.column.replaceChildren(el("div", { className: "edit-head flex ai-c g-4" }, heading), el("p", { className: "hint" }, wording("lorebook-entry-the-entry-is-kept")));
  box.field.focus();
}

/**
 * "More settings": its opener, and position, depth, order, secondary keywords, "Known by" (known-by.ts), probability,
 * scan depth and matching, each saved as it is left; with what shows an entry read anew in them in place, a field
 * written in (focused, or left wrong) kept as it is, and "Known by" drawn anew only while nothing of it is in use.
 */
function morePart(b: Book, entry: EditEntry, put: Put): { nodes: HTMLElement[]; update(now: EditEntry): void } {
  /** What shows the entry read anew in each control. */
  const anew: ((now: EditEntry) => void)[] = [];
  /** A field for a number, saved when it is left with a right one; a wrong one is red with its range (`count`). */
  const number = <K extends "depth" | "order" | "probability" | "scan_depth">(what: K, value: (of: EditEntry) => number | null, limits: Parameters<typeof count>[2]) => {
    let typed: number | null = null;
    const node = count(value(entry), (now) => (typed = now), limits);
    node.onchange = () => {
      if (!node.validity.valid) return;
      if (typed !== null) put({ [what]: typed });
      typed = null;
    };
    anew.push((now) => {
      if (document.activeElement !== node && !node.classList.contains("wrong")) node.value = String(value(now) ?? "");
    });
    return node;
  };
  const deep = number("depth", (of) => of.depth, { least: 0 });
  const depth = field(wording("prompt-depth"), deep, [], wording("lorebook-entry-how-many-messages-before"));
  depth.hidden = !entry.at_depth;
  const places: [boolean, string][] = [
    [false, wording("lorebook-entry-with-the-character")],
    [true, wording("lorebook-entry-at-depth-in-the")],
  ];
  const position = segmented<boolean>(wording("lorebook-entry-position"), places, entry.at_depth, (at_depth) => {
    depth.hidden = !at_depth;
    put({ at_depth });
  });
  const logic = segmented(wording("lorebook-entry-secondary-count"), logics(), entry.logic, (logic) => put({ logic }));
  // Without secondary keywords there is nothing to choose.
  const secondHint = el("p", { className: "meta" }, wording("lorebook-entry-a-keyword-alone-is"));
  const second = keys(
    wording("lorebook-entry-secondary-keywords"),
    wording("lorebook-entry-add-a-keyword"),
    entry.secondary,
    (key, added) => {
      logic.hidden = secondHint.hidden = entry.secondary.length === 0;
      put((now) => ({ secondary: edited(now?.secondary ?? entry.secondary, key, added) }));
    },
    logic,
    secondHint,
  );
  // The hint names the choice above it: both are there only with secondary keywords.
  logic.hidden = secondHint.hidden = entry.secondary.length === 0;
  // "Known by" as read when it was drawn, its names changed in place by the field.
  let known = structuredClone(entry.known_by);
  const knownPart = part(
    () => JSON.stringify(known),
    () => [knownBy(known, b.characters, "card" in b.of, (name, added) => put((now) => ({ known_by: edited(now?.known_by.names ?? known.names, name, added) }))) ?? []].flat(),
  );
  const flags = [flag(wording("lorebook-entry-case-sensitive"), entry.case_sensitive, (case_sensitive) => put({ case_sensitive })), flag(wording("lorebook-entry-whole-words"), entry.whole_words, (whole_words) => put({ whole_words }))];
  anew.push((now) => {
    markChosen(position, places, now.at_depth);
    depth.hidden = !now.at_depth;
    second.update(now.secondary);
    markChosen(logic, logics(), now.logic);
    logic.hidden = secondHint.hidden = now.secondary.length === 0;
    if (!knownPart.nodes.some((node) => node.contains(document.activeElement))) {
      known = structuredClone(now.known_by);
      knownPart.update();
    }
    [now.case_sensitive, now.whole_words].forEach((on, at) => (flags[at].querySelector("input")!.checked = on));
  });
  const rest = el(
    "div",
    { className: "flex f-col g-20", id: "entry-more", hidden: !b.more },
    choice(wording("lorebook-entry-position"), position, wording("lorebook-entry-where-the-ai-reads")),
    depth,
    field(wording("lorebook-entry-order"), number("order", (of) => of.order, {}), [], wording("lorebook-entry-entries-with-a-higher")),
    second.node,
    ...knownPart.nodes,
    field(wording("lorebook-entry-chance"), number("probability", (of) => of.probability, { least: 0, most: 100 }), [], wording("lorebook-entry-the-chance-that-the")),
    field(wording("lorebook-dialog-messages-searched"), number("scan_depth", (of) => of.scan_depth || null, { least: 1, empty: 0 }), [], wording("lorebook-entry-how-many-of-the")),
    ...flags,
  );
  return {
    nodes: [moreOpener(wording("lorebook-entry-more-settings"), rest, b.more, (open) => (b.more = open)), rest],
    update: (now) => anew.forEach((step) => step(now)),
  };
}

/** Takes an entry out of the lorebook, and says so with the way back. */
async function drop(b: Book, entry: EditEntry): Promise<void> {
  const index = b.book?.entries.findIndex((other) => other.reference === entry.reference) ?? 0;
  await b.queue;
  const removed = await removeEntry(b.of, entry.reference);
  b.proposed.delete(entry.reference);
  await b.reload();
  // The entry that took its place is in view, or the last; the list, where that is a screen of its own.
  const next = b.book?.entries[Math.min(index, b.book.entries.length - 1)];
  const after = NARROW.matches ? null : (next?.reference ?? null);
  place(b, after);
  announce(wording("lorebook-entry-entry-deleted", { label: entry.label }), async () => {
    const back = await restoreEntry(b.of, removed);
    await b.reload();
    const to = NARROW.matches ? null : back.reference;
    // Where the deletion left the screen, the entry put back takes that place in the history; from where the
    // user has gone on to since, it is a step of its own, and the way back leads there again.
    if (b.at === after || location.hash === address(b, to)) place(b, to);
    else location.hash = address(b, to);
  });
}
