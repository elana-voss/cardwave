// A prompt's editor (`#/library/prompts/{id|default}`, path "Prompts / [name]"): at the right the list of its
// entries in the order the AI reads them (../prompts/entry-list.ts), in the middle the form of the entry chosen
// (../prompts/prompt-entry.ts), sharing the editor's state (../prompts/prompt-editor.ts). Here: the head (name,
// "Used by", "…"), the saves, the entry's text as a card's text block, and the address. Each change is saved at
// once, a text's when its field is left, the whole prompt with each entry's order its place (../prompts/entries.ts).
// Default is read-only, "Duplicate" making a copy. The entry shown is in the address (`…/{id}/{index}`, as a
// lorebook's, ../entry-address.ts): from 960 px down list and entry are screens of their own, "‹ [name]" going back.
// An address naming an entry past the last shows the list. Traps: no server event tells of a prompt changed
// elsewhere, so it is read when shown (one prompt, `getPrompt`; a 404, or an address naming no prompt by its
// number, words it gone) and again when the tab shows again with nothing unsaved, on its way or being written, as
// each save sends the whole prompt; a reading a save began during is dropped. A save's answer is not drawn: what
// is typed meanwhile stays. An entry deleted from its menu is said in the notice with Undo (`remove`).
import { changePrompt, getPrompt, getSettings, isGone, promptEntryDrafts } from "../api/client";
import { announce, crumbs, el, failure, noticeBox, oneAtATime, reason, titled, type View } from "../dom";
import { menu, menuDeleting, type MenuItem } from "../dialogs";
import { readBlock, textBlock, type CardPage } from "../card/card-block";
import { markdown } from "../card/card-text";
import { icon } from "../icons";
import { capital } from "../format";
import { inPlace } from "../in-place";
import { wording } from "../language/language";
import { atEntry, entryMoved, entryOf, inEditor } from "../entry-address";
import { added, changed, deleted, moved, numbered, textOf, withIds, type EntryChange, type SpecialEntry, type TextEntry } from "../prompts/entries";
import { entryList } from "../prompts/entry-list";
import { drawEntry } from "../prompts/prompt-entry";
import type { PromptEditor } from "../prompts/prompt-editor";
import type { PromptPreset } from "../api/generated/PromptPreset";
import { copyPrompt, deletePromptWithUndo, deleteQuestion, promptAddress, promptName } from "../prompts/prompt-actions";

/** The index of the entry an address's part names (`…/{id}/{index}`); none. */
const indexOf = (entry: string | null): number | null => (entry !== null && /^\d+$/.test(entry) ? Number(entry) : null);

/** The editor's page and what its parts share beside the editor's state (../prompts/prompt-editor.ts). */
interface Screen {
  e: PromptEditor;
  node: HTMLElement;
  head: HTMLElement;
  /** The line under the head: Default's "Duplicate". */
  under: HTMLElement;
  column: HTMLElement;
  notice: HTMLElement;
  attempt: ReturnType<typeof oneAtATime>;
  leaving: AbortController;
  list: ReturnType<typeof entryList>;
  /** The saves run one after the other, each storing the entries as they are when it runs; a new promise at each
   * save, so a reading of the prompt tells whether one was queued since it began. */
  queue: Promise<void>;
  /** The saves queued and not yet answered. */
  waiting: number;
  /** The name the server holds, put back where a save is refused (a name taken), so the saves after it are not
   * refused too. */
  stored: string;
}

export function promptView(part: string): View {
  const s = screen(part === "default" ? null : Number(part));
  const { e, leaving } = s;
  // A prompt changed in another window or on another device while this tab was hidden is read as it shows again.
  document.addEventListener(
    "visibilitychange",
    () => {
      if (document.visibilityState !== "visible" || !e.preset || !idle(s)) return;
      // A save queued since the reading began (each queues anew) makes it old, though the save may have ended.
      // A failure is let go: the prompt shown stays, and the next showing reads again.
      const queued = s.queue;
      getPrompt(e.id).then((one) => void (s.queue === queued && idle(s) && !leaving.signal.aborted && take(s, one)), () => {});
    },
    { signal: leaving.signal },
  );
  void load(s, part);
  return {
    node: s.node,
    left: () => {
      leaving.abort();
      if (e.unsaved) void e.save();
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
    unsaved: false,
    renameEntry: null,
    save: (made) => save(s, made),
    change: (index, what, redraw = false) => change(s, index, what, redraw),
    move: (from, to) => move(s, from, to),
    remove: (index) => remove(s, index),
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
  const s: Screen = { e, node, head, under, column, notice, attempt: oneAtATime(notice), leaving: new AbortController(), list, queue: Promise.resolve(), waiting: 0, stored: "" };
  return s;
}

/** The entry `to`, where the prompt has it. */
const inRange = (s: Screen, to: number | null) => (to !== null && to < s.e.entries.length ? to : null);
/** The entry the address names, where the prompt has it. */
const named = (s: Screen) => (inEditor(s.e.base, location.hash) ? inRange(s, indexOf(entryOf(location.hash))) : null);

/** Saves the prompt after the saves before it (`PromptEditor.save`). */
function save(s: Screen, made?: string): Promise<void> {
  const { e, notice } = s;
  e.unsaved = false;
  const id = e.id;
  const preset = e.preset;
  if (id === null || !preset) return s.queue;
  const name = preset.name;
  s.waiting++;
  s.queue = s.queue.then(async () => {
    try {
      const sent = e.entries;
      const saved = await changePrompt(id, e.preset?.name ?? name, numbered(sent), made);
      e.entries = withIds(e.entries, sent, saved.entries);
      s.stored = saved.name;
      if (e.preset) e.preset.cards = saved.cards;
      notice.replaceChildren();
    } catch (error) {
      notice.replaceChildren(failure(reason(error)));
      // This window's own change, kept to be sent again when the editor is left.
      e.unsaved = true;
      if (e.preset && e.preset.name !== s.stored) {
        e.preset.name = s.stored;
        drawHead(s);
      }
    } finally {
      s.waiting--;
    }
  });
  return s.queue;
}

function change(s: Screen, index: number, what: EntryChange, redraw: boolean) {
  const { e } = s;
  e.entries = changed(e.entries, index, what);
  void e.save();
  s.list.drawLines();
  if (redraw && index === e.at) drawColumn(s);
}

function move(s: Screen, from: number, to: number) {
  const { e } = s;
  const next = moved(e.entries, from, to);
  if (next === e.entries) return;
  e.entries = next;
  const shown = e.at;
  if (e.at === from) e.at = to;
  else if (from < e.at && to >= e.at) e.at--;
  else if (from > e.at && to <= e.at) e.at++;
  void e.save();
  s.list.drawLines();
  // The shown entry's fields hold its index: drawn anew where it changed, the address with it.
  if (e.at !== shown) {
    drawColumn(s);
    if (named(s) !== null && named(s) !== e.at) location.replace(`${e.base}/${e.at}`);
  }
  s.list.focus(to);
}

function remove(s: Screen, index: number) {
  const { e } = s;
  const gone = e.entries[index];
  e.entries = deleted(e.entries, index);
  e.at = Math.max(0, Math.min(index, e.entries.length - 1));
  void e.save();
  draw(s);
  // From 960 px down the list shows again.
  location.hash = e.base;
  if (!gone || e.entries.includes(gone)) return;
  // Undo puts the entry back where it stood, or last where the list has become shorter, and shows it.
  announce(wording("lorebook-entry-entry-deleted", { label: gone.name }), async () => {
    const at = Math.min(index, e.entries.length);
    e.entries = [...e.entries.slice(0, at), gone, ...e.entries.slice(at)];
    e.at = at;
    void e.save();
    draw(s);
    location.hash = `${e.base}/${at}`;
  }, true);
}

function addEntry(s: Screen) {
  const { e } = s;
  e.entries = added(e.entries, wording("prompt-new-entry"), e.at);
  e.at = Math.min(e.at + 1, e.entries.length - 1);
  void e.save();
  draw(s);
  e.renameEntry?.();
  // Opened at once, from 960 px down as a screen of its own.
  location.hash = `${e.base}/${e.at}`;
}

function drawHead(s: Screen) {
  const { e, node, head, under } = s;
  const preset = e.preset;
  if (!preset) return;
  const name = promptName(preset);
  titled(node, name);
  const current = el("span", { className: "here" }, name);
  const path = crumbs([wording("page-prompts"), "#/library/prompts"], current);
  // At 600 px and less "Used by [k] cards" leaves the head for the top of the "…" menu, in grey (board PresetEditorNarrow).
  const usedBy = e.readOnly ? wording("prompt-default-meta") : capital(wording("prompts-used-by", { count: preset.cards }));
  const said = el("span", { className: "meta wide-only" }, usedBy);
  const tools = el("div", { className: "rel flex ai-c g-8" }, said);
  // From 960 px down an entry open has "‹ [name]" for its path, back to the list (board PresetEditorNarrow).
  const back = el("a", { className: "entry-back cut", href: e.base }, "‹ ", name);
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
      void e.save();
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

const drawColumn = (s: Screen) => drawEntry(s.e, s.column, (entry, index) => textField(s, entry, index));

function textField(s: Screen, entry: TextEntry | SpecialEntry, index: number): HTMLElement {
  const { e } = s;
  const label = wording("prompt-text");
  const empty = entry.kind === "special" ? wording("prompt-empty-special") : wording("prompt-empty");
  // Default's text is read, not written: the block's look without its writing.
  if (e.readOnly) {
    const body = textOf(entry).trim() ? el("div", { className: "md" }, ...markdown(textOf(entry))) : el("p", { className: "empty" }, empty);
    return readBlock(label, el("div", { className: "tb-body" }, body));
  }
  // A text block as a card's, written where it stands, its earlier versions those of the entry (by its ID, none
  // before its first save); no AI tools.
  const card: CardPage<{ text: string }> = {
    card: () => e.id,
    noAiTools: true,
    save: async (put, made) => {
      const asked = { text: "" };
      put(asked);
      e.entries = changed(e.entries, index, { kind: entry.kind, text: asked.text });
      s.list.drawLines();
      await e.save(made);
      return !s.notice.childElementCount;
    },
    drafts: () => promptEntryDrafts(e.id!, Math.max(e.entries[index]?.id ?? 0, 0)),
    attempt: s.attempt,
    notice: s.notice,
    gone: s.leaving.signal,
    opened: new Set(),
  };
  const reference = () => ((e.entries[index]?.id ?? 0) > 0 ? label : null);
  return textBlock(card, { label, what: label, empty, reference, read: () => textOf(e.entries[index]), write: (to, text) => (to.text = text) });
}

function draw(s: Screen) {
  drawHead(s);
  s.list.drawLines();
  drawColumn(s);
  atEntry(s.node, named(s));
}

/** Reads the prompt the address's `part` names, and the settings, and shows it. */
async function load(s: Screen, part: string) {
  const id = s.e.id;
  await s.attempt(async () => {
    const gone = (error: unknown) => {
      throw isGone(error) ? new Error(wording("prompt-gone")) : error;
    };
    // An address whose part is no prompt's number names none: the server would refuse it as a bad request.
    const known = id === null || (/^\d+$/.test(part) && Number.isSafeInteger(id));
    const asked = known ? getPrompt(id).catch(gone) : Promise.reject(new Error(wording("prompt-gone")));
    const [one, read] = await Promise.all([asked, getSettings()]);
    s.e.settings = read;
    take(s, one);
  });
}

/** Shows `one`, the prompt as the server holds it, at the entry the address names (the first, where none). */
function take(s: Screen, one: PromptPreset) {
  const { e } = s;
  e.preset = one;
  e.entries = one.entries;
  s.stored = one.name;
  e.at = named(s) ?? Math.min(e.at, Math.max(0, e.entries.length - 1));
  draw(s);
}

/** Whether nothing here would be lost to a reading: no change unsaved or on its way, no field being written. */
const idle = (s: Screen) => !s.e.unsaved && !s.waiting && !s.node.querySelector(".in-place") && !s.node.contains(document.activeElement?.matches("textarea, input:not([type=checkbox])") ? document.activeElement : null);
