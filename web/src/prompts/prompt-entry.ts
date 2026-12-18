// The form of the entry a prompt's editor (../views/prompt.ts) shows: a text entry's name, written where it stands,
// and its menu (Move up, Move down, Rename, Delete), "Said as", "Where" with "Messages back" and its text; a slot's
// name and where its words come from; the two special entries' fixed names and "Card may replace this", greyed
// while the account's setting "Prefer the card's …" is off. Default's is read-only, each control off.
// Traps: the text's field is given by the editor (`text`), as it is a card's text block (../card/, an area above
// this one); each part holds the ID of the entry it was drawn for and finds its place when used, so a move or
// another window's change leaves the form as it is.
import { el, segmented, switchBox, switchLine } from "../dom";
import { menu, type MenuItem } from "../dialogs";
import { count, field, labelled } from "../edit-form";
import { plainBox } from "../in-place";
import { setFieldOff, setOff } from "../off";
import { wording } from "../language/language";
import { changed, deletable, entryName, roleWords, slotAbout, type SpecialEntry, type TextEntry } from "./entries";
import type { PromptEntry } from "../api/generated/PromptEntry";
import type { PromptEditor } from "./prompt-editor";
import { fitText } from "../text-fit";

/** Where an entry put into the chat goes at first: four messages back, as SillyTavern's (Claude). */
const FIRST_DEPTH = 4;

/** Draws into `column` the form of `e`'s entry shown; `text` makes its text's field. */
export function drawEntry(e: PromptEditor, column: HTMLElement, text: (entry: TextEntry | SpecialEntry) => HTMLElement): void {
  const entry = e.entries[e.at];
  if (!entry) return column.replaceChildren();
  const parts: HTMLElement[] = [entryHead(e, entry)];
  if (entry.kind === "slot") parts.push(el("p", { className: "meta m0" }, slotAbout(entry.slot)));
  else {
    parts.push(saidAs(e, entry));
    if (entry.kind === "special") parts.push(mayReplace(e, entry));
    else parts.push(...where(e, entry));
    parts.push(text(entry));
  }
  column.replaceChildren(...parts);
  if (!e.readOnly) return;
  column.querySelectorAll<HTMLButtonElement>("button").forEach((one) => setOff(one, wording("prompt-default-line")));
  column.querySelectorAll<HTMLInputElement | HTMLTextAreaElement>("input, textarea").forEach((one) => setFieldOff(one, true));
}

/** The place of the entry `id` in `e`'s entries now. */
const placeOf = (e: PromptEditor, id: number) => e.entries.findIndex((one) => one.id === id);

function entryHead(e: PromptEditor, entry: PromptEntry): HTMLElement {
  const own = entry.kind === "text" && !e.readOnly;
  const name = fitText(el("h2", { className: "entry-name m0 fs-title semi" }, entryName(entry)));
  // A text entry's name is a plain box, as a lorebook entry's; one emptied keeps the name it had.
  let field: HTMLInputElement | HTMLTextAreaElement | null = null;
  if (own) {
    const box = plainBox({
      label: wording("prompt-entry-name"),
      value: () => e.entries[placeOf(e, entry.id)]?.name ?? entry.name,
      line: true,
      fit: true,
      commit: (text) => (text.trim() ? e.change(entry.id, { name: text.trim() }) : box.redraw()),
    });
    name.replaceChildren(box.node);
    field = box.field;
  }
  e.renameEntry = field && (() => (field.focus(), field.select()));
  const top = el("div", { className: "edit-head flex ai-c g-4" }, name);
  if (!e.readOnly) {
    const items: MenuItem[] = [
      { label: wording("panel-move-up"), shape: "up", action: () => e.move(entry.id, placeOf(e, entry.id) - 1) },
      { label: wording("panel-move-down"), shape: "down", action: () => e.move(entry.id, placeOf(e, entry.id) + 1) },
    ];
    if (e.renameEntry) items.push({ label: wording("prompt-rename"), shape: "edit", action: e.renameEntry });
    if (deletable(entry)) items.push({ label: wording("prompt-delete-entry"), shape: "trash", danger: true, apart: true, action: () => e.remove(entry.id) });
    top.append(menu(wording("prompt-entry-menu"), items));
  }
  const box = el("div", { className: "flex f-col g-4" }, top);
  if (entry.kind === "special") box.append(el("p", { className: "meta m0" }, wording("prompt-special-about")));
  return box;
}

function saidAs(e: PromptEditor, entry: PromptEntry): HTMLElement {
  const roles = (["system", "user", "assistant"] as const).map((role) => [role, roleWords(role)] as [typeof role, string]);
  const seg = segmented(wording("prompt-said-as"), roles, entry.role, (role) => e.change(entry.id, { role }));
  return labelled(wording("prompt-said-as"), seg, null, true);
}

function where(e: PromptEditor, entry: TextEntry): HTMLElement[] {
  const seg = segmented(
    wording("prompt-where"),
    [
      ["place", wording("prompt-in-place")],
      ["chat", wording("prompt-in-chat")],
    ],
    entry.depth === null ? "place" : "chat",
    (to) => e.change(entry.id, { kind: "text", depth: to === "place" ? null : FIRST_DEPTH }, true),
  );
  const parts = [labelled(wording("prompt-where"), seg, el("p", { className: "meta m0" }, wording("prompt-where-hint")), true)];
  if (entry.depth !== null) {
    const back = count(
      entry.depth,
      (depth) => {
        e.entries = changed(e.entries, entry.id, { kind: "text", depth });
        e.unsaved.add(entry.id);
      },
      { least: 0, most: 999 },
    );
    back.addEventListener("change", () => {
      void e.saveEntry(entry.id);
      e.drawLines();
    });
    parts.push(el("div", { className: "fld-short" }, field(wording("prompt-messages-back"), back, [], wording("prompt-messages-back-hint"))));
  }
  return parts;
}

function mayReplace(e: PromptEditor, entry: SpecialEntry): HTMLElement {
  const main = entry.special === "main";
  const allowed = main ? e.settings?.prefer_card_prompt !== false : e.settings?.prefer_card_instructions !== false;
  const toggle = setFieldOff(switchBox({ checked: entry.card_may_replace, onchange: () => e.change(entry.id, { kind: "special", card_may_replace: toggle.checked }) }), !allowed);
  const about = allowed
    ? [main ? wording("prompt-may-replace-main") : wording("prompt-may-replace-post")]
    : [main ? wording("prompt-off-main") : wording("prompt-off-post"), " ", el("a", { className: "ink-link", href: "#/library/prompts" }, wording("page-prompts"))];
  const item = switchLine(wording("prompt-card-may-replace"), about, toggle, `may-replace${allowed ? "" : " greyed"}`);
  return el("div", { className: "group" }, item);
}
