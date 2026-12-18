// A prompt's editor (`#/library/prompts/{id|default}`, path "Prompts / [name]"): at the right the list of its
// entries in the order the AI reads them (../prompts/entry-list.ts), in the middle the form of the entry chosen
// (../prompts/prompt-entry.ts), sharing the editor's state (../prompts/prompt-editor.ts). Here: the head (name,
// "Used by", "…"), the saves, the entry's text as a card's text block, and the address. Each change is saved at
// once, a text's when its field is left, as its own call by the entry's ID, one after the other (`send`), so
// another window's changes of other entries stay. Default is read-only, "Duplicate" making a copy. The entry shown
// is in the address (`…/{id}/{index}`, as a lorebook's, ../entry-address.ts): from 960 px down list and entry are
// screens of their own, "‹ [name]" going back. An address past the last entry shows the list.
// Traps: change, delete and move show at once; a new entry and Undo show with the server's answer, which gives the
// entry its ID. The answer of the last call waiting is taken (`refresh`); so is another window's change (the events
// `prompt`, `card` and `trash`, read once nothing waits; a reading a save began during is dropped). A refresh keeps
// what is in use: unsaved changes (an entry gone meanwhile said and let go), the name being written, the head while
// its name and cards stay, the column while in use (../in-use.ts: drawn when left or the pointer released, focus
// kept); a failed call has the prompt read anew, a failing reading is said in the notice until one does not; one
// answering the prompt gone shows the page as a first load of a gone prompt, until a reading finds it put back.
import { addPromptEntry, changePromptEntry, deletePromptEntry, getPrompt, getSettings, isGone, movePromptEntry, promptEntryDrafts, renamePrompt, restorePromptEntry } from "../api/client";
import { announce, crumbs, el, failure, noticeBox, oneAtATime, reason, titled, type View } from "../dom";
import { menu, menuDeleting, type MenuItem } from "../dialogs";
import { readBlock, textBlock, type CardPage } from "../card/card-block";
import { keyed } from "../card/card-parts";
import { afterRelease, inUse, keepingFocus, pointerPressed } from "../in-use";
import { markdown } from "../card/card-text";
import { icon } from "../icons";
import { capital } from "../format";
import { inPlace } from "../in-place";
import { wording } from "../language/language";
import { atEntry, entryMoved, entryOf, inEditor } from "../entry-address";
import { changed, deletable, deleted, moved, textOf, type EntryChange, type SpecialEntry, type TextEntry } from "../prompts/entries";
import { entryList } from "../prompts/entry-list";
import { drawEntry } from "../prompts/prompt-entry";
import type { PromptEditor } from "../prompts/prompt-editor";
import type { PromptEntry } from "../api/generated/PromptEntry";
import type { PromptPreset } from "../api/generated/PromptPreset";
import { copyPrompt, deletePromptWithUndo, deleteQuestion, promptAddress, promptName } from "../prompts/prompt-actions";
import { fitText } from "../text-fit";

/** The index of the entry an address's part names (`…/{id}/{index}`); none. */
const indexOf = (entry: string | null): number | null => (entry !== null && /^\d+$/.test(entry) ? Number(entry) : null);

/** The editor's page and what its parts share beside the editor's state (../prompts/prompt-editor.ts). */
interface Screen {
  e: PromptEditor;
  node: HTMLElement;
  head: HTMLElement;
  /** Draws the head anew where the prompt's name or its cards changed, so an open "…" menu stays otherwise. */
  heading: () => void;
  /** The line under the head: Default's "Duplicate". */
  under: HTMLElement;
  column: HTMLElement;
  notice: HTMLElement;
  attempt: ReturnType<typeof oneAtATime>;
  leaving: AbortController;
  list: ReturnType<typeof entryList>;
  /** The calls run one after the other; a new promise at each, so a reading of the prompt tells whether one was
   * queued since it began. */
  queue: Promise<void>;
  /** The calls queued and not yet answered. */
  waiting: number;
  /** The name the server holds, put back where a rename is refused (a name taken). */
  stored: string;
  /** A call but a change failed: the prompt is read anew once none waits. */
  astray: boolean;
  /** Why the last reading of the prompt failed, shown in the notice until a reading does not fail. */
  unread: HTMLElement | null;
  /** The column shows an entry older than `entries`, drawn anew once it is no longer in use. */
  behind: boolean;
  /** A reading answered that the prompt is gone (deleted elsewhere): the page shows as the first load's of a prompt
   * gone, until a reading finds it put back. */
  gone: boolean;
}

export function promptView(part: string): View {
  const s = screen(part === "default" ? null : Number(part));
  const { e, leaving } = s;
  // A change made elsewhere while the column was written in shows once it is left.
  s.column.addEventListener(
    "focusout",
    (event) => {
      if (s.behind && !s.column.contains(event.relatedTarget as Node | null)) requestAnimationFrame(() => drawColumnSoon(s));
    },
    { signal: leaving.signal },
  );
  void load(s, part);
  return {
    node: s.node,
    // A change made in another window, and what may have been changed while the server was not heard; a card's
    // change or the Trash's changes how many cards use the prompt (trashed ones left out).
    onEvent: (event) => void (((event.type === "prompt" && event.id === e.id) || event.type === "card" || event.type === "trash") && reread(s)),
    onConnected: () => reread(s),
    left: () => {
      leaving.abort();
      for (const entry of [...e.unsaved]) void e.saveEntry(entry);
    },
    // From one entry of the prompt to the next, and back to its list, the screen stays.
    moved: entryMoved(e.base, (entry) => {
      const to = inRange(s, indexOf(entry));
      if (to !== null && to !== e.at) {
        e.at = to;
        s.list.drawLines();
        drawColumn(s);
      }
      atEntry(s.node, to);
    }),
  };
}

/** Makes the editor's page, state and actions for the prompt `id` (none: Default). */
function screen(id: number | null): Screen {
  const base = promptAddress(id);
  const notice = noticeBox();
  const e: PromptEditor = {
    id,
    readOnly: id === null,
    base,
    preset: null,
    entries: [],
    settings: null,
    at: 0,
    // Only a change not yet saved is saved on leaving, so a copy opened earlier never overwrites what another
    // window saved since.
    unsaved: new Set(),
    renameEntry: null,
    saveEntry: (entry, made) => saveEntry(s, entry, made),
    change: (entry, what, redraw = false) => change(s, entry, what, redraw),
    move: (entry, to) => move(s, entry, to),
    remove: (entry) => remove(s, entry),
    // `moved` draws it.
    choose: (index) => void (location.hash = `${base}/${index}`),
    drawLines: () => s.list.drawLines(),
  };
  const head = el("header", { className: "pbar" });
  const under = el("div", { className: "flex f-col g-8" });
  const column = el("section", { className: "entry-form w100 flex f-col g-20 mt-8", ariaLabel: wording("prompt-entry") });
  const page = el("div", { className: "main main-form rel" }, head, notice, under, column);
  const list = entryList(e, () => addEntry(s));
  const node = el("section", { className: "entry-editor prompt-editor flex" }, page, list.panel);
  const heading = keyed(() => JSON.stringify([e.preset?.name, e.preset?.cards]), () => drawHead(s));
  const s: Screen = { e, node, head, heading, under, column, notice, attempt: oneAtATime(notice), leaving: new AbortController(), list, queue: Promise.resolve(), waiting: 0, stored: "", astray: false, unread: null, behind: false, gone: false };
  return s;
}

/** The entry `to`, where the prompt has it. */
const inRange = (s: Screen, to: number | null) => (to !== null && to < s.e.entries.length ? to : null);
/** The entry the address names, where the prompt has it. */
const named = (s: Screen) => (inEditor(s.e.base, location.hash) ? inRange(s, indexOf(entryOf(location.hash))) : null);
/** The place of the entry `id` in the entries now; -1 where it is gone. */
const placeOf = (s: Screen, id: number) => s.e.entries.findIndex((one) => one.id === id);

/**
 * Sends `call` after the calls before it. Its answer goes to `answered`, and is taken where no other call waits. A
 * failure is said and handed to `failed`; the prompt is read anew once none waits, and a name refused is put back.
 */
function send(s: Screen, call: (id: number) => Promise<PromptPreset>, answered?: (saved: PromptPreset) => void, failed?: () => void): Promise<void> {
  const { e, notice } = s;
  const id = e.id;
  if (id === null || !e.preset) return s.queue;
  s.waiting++;
  s.queue = s.queue.then(async () => {
    try {
      const saved = await call(id);
      s.stored = saved.name;
      notice.replaceChildren();
      answered?.(saved);
      if (s.waiting === 1 && !s.leaving.signal.aborted) refresh(s, saved);
      else if (e.preset) e.preset.cards = saved.cards;
    } catch (error) {
      notice.replaceChildren(failure(reason(error)));
      failed?.();
      s.astray = true;
      // Put back at once: the head's key already holds the stored name.
      if (e.preset && e.preset.name !== s.stored) {
        e.preset.name = s.stored;
        drawHead(s);
      }
    } finally {
      s.waiting--;
      if (!s.waiting && s.astray) {
        s.astray = false;
        reread(s);
      }
    }
  });
  return s.queue;
}

/**
 * Saves the entry `entry` as the entries hold it when its call runs (`PromptEditor.saveEntry`). An entry gone
 * (here, or the server's 404) says it was deleted elsewhere and is let go.
 */
function saveEntry(s: Screen, entry: number, made?: string): Promise<void> {
  const { e } = s;
  e.unsaved.delete(entry);
  let lost = false;
  const gone = () => ((lost = true), new Error(wording("prompt-entry-gone")));
  return send(
    s,
    (id) => {
      const now = e.entries[placeOf(s, entry)];
      if (!now) throw gone();
      return changePromptEntry(id, now, made).catch((error: unknown) => {
        throw isGone(error) ? gone() : error;
      });
    },
    undefined,
    // This window's own change, kept to be sent again when the editor is left, and on top of each reading meanwhile.
    () => void (lost || e.unsaved.add(entry)),
  );
}

function change(s: Screen, entry: number, what: EntryChange, redraw: boolean) {
  const { e } = s;
  e.entries = changed(e.entries, entry, what);
  void saveEntry(s, entry);
  s.list.drawLines();
  if (redraw && e.entries[e.at]?.id === entry) drawColumn(s);
}

function move(s: Screen, entry: number, to: number) {
  const { e } = s;
  const next = moved(e.entries, placeOf(s, entry), to);
  if (next === e.entries) return;
  const shown = e.entries[e.at]?.id;
  e.entries = next;
  e.at = Math.max(0, next.findIndex((one) => one.id === shown));
  void send(s, (id) => movePromptEntry(id, entry, to));
  s.list.drawLines();
  // The form holds its entry's ID: only the address follows the place.
  if (named(s) !== null && named(s) !== e.at) location.replace(`${e.base}/${e.at}`);
  s.list.focus(entry);
}

function remove(s: Screen, entry: number) {
  const { e } = s;
  const index = placeOf(s, entry);
  const gone = e.entries[index];
  if (!gone || !deletable(gone)) return;
  e.entries = deleted(e.entries, index);
  e.at = Math.max(0, Math.min(index, e.entries.length - 1));
  void send(s, (id) => deletePromptEntry(id, entry));
  draw(s);
  // From 960 px down the list shows again.
  location.hash = e.base;
  // Undo puts the entry back where it stood, or last where the list has become shorter, and shows it.
  announce(
    wording("lorebook-entry-entry-deleted", { label: gone.name }),
    async () => {
      const at = Math.min(index, e.entries.length);
      await send(s, (id) => restorePromptEntry(id, gone, at), (saved) => shown(s, saved.entries[Math.min(at, saved.entries.length - 1)], at));
    },
    true,
  );
}

function addEntry(s: Screen) {
  const { e } = s;
  const after = e.entries[e.at]?.id;
  void send(
    s,
    (id) => addPromptEntry(id, wording("prompt-new-entry"), after),
    (saved) => {
      const place = (list: PromptEntry[]) => (after === undefined ? -1 : list.findIndex((one) => one.id === after));
      const there = place(saved.entries);
      const local = place(e.entries);
      shown(s, saved.entries[there < 0 ? saved.entries.length - 1 : there + 1], local < 0 ? e.entries.length : local + 1);
      e.renameEntry?.();
    },
  );
}

/** Puts `entry`, which the server has just made, at the place `at` of the entries and shows it (opened at once,
 * from 960 px down as a screen of its own). */
function shown(s: Screen, entry: PromptEntry | undefined, at: number) {
  const { e } = s;
  if (!entry || s.leaving.signal.aborted) return;
  e.entries = [...e.entries.slice(0, at), entry, ...e.entries.slice(at)];
  e.at = at;
  draw(s);
  location.hash = `${e.base}/${at}`;
}

function drawHead(s: Screen) {
  const { e, node, head, under } = s;
  const preset = e.preset;
  if (!preset) return;
  const name = promptName(preset);
  titled(node, name);
  const current = fitText(el("span", { className: "here" }, name), { lines: 1 });
  const path = crumbs([wording("page-prompts"), "#/library/prompts"], current);
  // At 600 px and less "Used by [k] cards" leaves the head for the top of the "…" menu, in grey (board PresetEditorNarrow).
  const usedBy = e.readOnly ? wording("prompt-default-meta") : capital(wording("prompts-used-by", { count: preset.cards }));
  const said = el("span", { className: "meta wide-only" }, usedBy);
  const tools = el("div", { className: "rel flex ai-c g-8" }, said);
  // From 960 px down an entry open has "‹ [name]" for its path, back to the list (board PresetEditorNarrow).
  const back = fitText(el("a", { className: "entry-back", href: e.base }, "‹ ", name), { lines: 1 });
  head.replaceChildren(back, path, tools);
  if (e.readOnly) {
    // Default's "…" holds Duplicate alone, as on the list (board PresetDefault).
    tools.append(menu(wording("common-more"), [{ label: wording("common-duplicate"), shape: "copy", group: usedBy, groupNarrow: true, action: () => duplicate(s) }]));
    under.replaceChildren(el("div", { className: "default-line" }, el("span", {}, wording("prompt-default-line")), el("button", { type: "button", className: "btn btn-secondary", onclick: () => duplicate(s) }, icon("copy", 16), wording("common-duplicate"))));
    return;
  }
  const rename = inPlace(current, {
    label: wording("prompt-name"),
    value: () => e.preset?.name ?? "",
    show: () => [e.preset?.name ?? ""],
    commit: (text) => {
      const name = text.trim();
      if (!e.preset || !name) return;
      e.preset.name = name;
      titled(node, name);
      void send(s, (id) => renamePrompt(id, name));
    },
  });
  const items: MenuItem[] = [
    { label: wording("prompt-rename"), shape: "edit", group: usedBy, groupNarrow: true, action: rename },
    { label: wording("common-duplicate"), shape: "copy", action: () => duplicate(s) },
  ];
  tools.append(
    menuDeleting(wording("common-more"), items, {
      label: wording("common-delete"),
      question: () => deleteQuestion(e.preset ?? { name: "", cards: 0 }),
      yes: wording("common-delete"),
      action: () =>
        void s.attempt(async () => {
          await s.queue;
          // Undo opens it again.
          await deletePromptWithUndo(e.id!, e.preset?.name ?? "", () => void (location.hash = promptAddress(e.id)), true);
          location.hash = "#/library/prompts";
        }),
    }),
  );
}

const duplicate = (s: Screen) =>
  void s.attempt(async () => {
    await s.queue;
    location.hash = promptAddress((await copyPrompt(s.e.preset!)).id);
  });

const drawColumn = (s: Screen) => {
  s.behind = false;
  drawEntry(s.e, s.column, (entry) => textField(s, entry));
};

/** Draws the column anew, or once it is no longer in use (`inUse`: once left, or after a pressed pointer's click), its focus kept. */
function drawColumnSoon(s: Screen) {
  if (s.leaving.signal.aborted) return;
  if (inUse(s.column)) return void (pointerPressed() ? afterRelease(() => drawColumnSoon(s)) : (s.behind = true));
  keepingFocus(s.column, () => drawColumn(s));
}

function textField(s: Screen, entry: TextEntry | SpecialEntry): HTMLElement {
  const { e } = s;
  const label = wording("prompt-text");
  const empty = entry.kind === "special" ? wording("prompt-empty-special") : wording("prompt-empty");
  // Default's text is read, not written: the block's look without its writing.
  if (e.readOnly) {
    const body = textOf(entry).trim() ? el("div", { className: "md" }, ...markdown(textOf(entry))) : el("p", { className: "empty" }, empty);
    return readBlock(label, el("div", { className: "tb-body" }, body));
  }
  // A text block as a card's, written where it stands, its earlier versions those of the entry (by its ID); no AI tools.
  const card: CardPage<{ text: string }> = {
    card: () => e.id,
    noAiTools: true,
    save: async (put, made) => {
      const asked = { text: "" };
      put(asked);
      e.entries = changed(e.entries, entry.id, { kind: entry.kind, text: asked.text });
      s.list.drawLines();
      await e.saveEntry(entry.id, made);
      return !s.notice.childElementCount;
    },
    drafts: () => promptEntryDrafts(e.id!, entry.id),
    attempt: s.attempt,
    notice: s.notice,
    gone: s.leaving.signal,
    opened: new Set(),
    plain: true,
  };
  return textBlock(card, { label, what: label, empty, reference: () => label, read: () => textOf(e.entries[placeOf(s, entry.id)]), write: (to, text) => (to.text = text) });
}

function draw(s: Screen) {
  s.heading();
  s.list.drawLines();
  drawColumn(s);
  atEntry(s.node, named(s));
}

/** Reads the prompt the address's `part` names, and the settings, and shows it. */
async function load(s: Screen, part: string) {
  const id = s.e.id;
  await s.attempt(async () => {
    // An address whose part is no prompt's number names none: the server would refuse it as a bad request.
    const known = id === null || (/^\d+$/.test(part) && Number.isSafeInteger(id));
    const asked = known ? readPrompt(id) : Promise.reject(new Error(wording("prompt-gone")));
    const [one, read] = await Promise.all([asked, getSettings()]);
    s.e.settings = read;
    showRead(s, one);
  });
}

/** Shows `one` read whole, at the entry the address names: the first load's, and a reading after the gone state. */
function showRead(s: Screen, one: PromptPreset) {
  const { e } = s;
  s.gone = false;
  e.preset = one;
  e.entries = one.entries;
  s.stored = one.name;
  e.at = named(s) ?? 0;
  draw(s);
}

/** Shows the prompt as gone, as the first load of a prompt gone does: nothing of it, the notice saying so (until a
 * reading does not fail); changes not yet saved are let go, as the server has nothing to save them to. */
function goneShown(s: Screen) {
  const { e } = s;
  s.gone = true;
  s.behind = false;
  e.preset = null;
  e.entries = [];
  e.unsaved.clear();
  // Its key now that of no prompt, so the head is drawn again when the prompt is put back, even as it was.
  s.heading();
  s.head.replaceChildren();
  s.under.replaceChildren();
  s.column.replaceChildren();
  s.list.drawLines();
  atEntry(s.node, null);
  s.unread = failure(wording("prompt-gone"));
  s.notice.replaceChildren(s.unread);
}

/** The prompt `id` (null: Default) as the server holds it; one that is gone is said so in words. */
const readPrompt = (id: number | null) =>
  getPrompt(id).catch((error) => {
    throw isGone(error) ? new Error(wording("prompt-gone")) : error;
  });

/** Reads the prompt anew once nothing waits (asked while calls wait, it is made after them); a prompt gone shows as
 * gone (`goneShown`), and is shown whole again when a reading finds it; another failure is said in the notice until
 * a reading does not fail (the prompt shown stays). */
function reread(s: Screen) {
  if (!s.e.preset && !s.gone) return;
  if (s.waiting) return void (s.astray = true);
  // A call queued since the reading began (each queues anew) makes it old, though it may have ended.
  const queued = s.queue;
  getPrompt(s.e.id).then(
    (one) => {
      s.unread?.remove();
      s.unread = null;
      if (s.queue !== queued || s.waiting || s.leaving.signal.aborted) return;
      if (s.gone) showRead(s, one);
      else refresh(s, one);
    },
    (error) => {
      if (s.leaving.signal.aborted) return;
      if (isGone(error)) return goneShown(s);
      s.unread = failure(reason(error));
      s.notice.replaceChildren(s.unread);
    },
  );
}

/** An entry as the form shows it: its order, the server's, left out. */
const shownAs = (entry: PromptEntry | undefined) => JSON.stringify(entry && { ...entry, order: 0 });

/**
 * Shows `one`, the prompt as the server holds it, at the entry shown (by its ID), keeping what is in use: an entry
 * with a change not yet saved stays as this window has it, at the server's place; one the server no longer has is
 * let go, and said.
 */
function refresh(s: Screen, one: PromptPreset) {
  const { e } = s;
  const before = e.entries[e.at];
  const mine = new Map(e.entries.filter((entry) => e.unsaved.has(entry.id)).map((entry) => [entry.id, entry]));
  const lost = [...e.unsaved].filter((id) => !one.entries.some((entry) => entry.id === id));
  for (const id of lost) e.unsaved.delete(id);
  if (lost.length) s.notice.replaceChildren(failure(wording("prompt-entry-gone")));
  e.preset = one;
  e.entries = one.entries.map((entry) => {
    const kept = mine.get(entry.id);
    return kept ? { ...kept, order: entry.order } : entry;
  });
  s.stored = one.name;
  const at = before ? placeOf(s, before.id) : -1;
  e.at = at >= 0 ? at : Math.max(0, Math.min(e.at, e.entries.length - 1));
  const column = shownAs(before) !== shownAs(e.entries[e.at]);
  const redraw = () => {
    // The name being written stays as it is.
    if (!s.head.querySelector(".in-place")) s.heading();
    s.list.drawLines();
    if (column) drawColumnSoon(s);
  };
  // A pressed pointer is about to click what a drawing would take away (a grip, a switch).
  if (pointerPressed()) afterRelease(redraw);
  else redraw();
  if (named(s) !== null && named(s) !== e.at) location.replace(`${e.base}/${e.at}`);
}
