// A card's languages on its page: the language bar over the texts (`languageBar`), which picks whose texts show,
// and the card menu's "Translate the character…" (`translateDialog`), run by translate-texts.ts as the chat's offer runs
// it (its title too where the character has a nickname); meanwhile and after, the texts
// show the original and the translation side by side (`translationView`), kept or undone as a whole with Keep all
// and Undo all. A kept language is a card of that language in the same file (the server's ccv4/languages.rs).
// What a text of another language offers, "Translate from [first]", is card-block.ts's (`source`).
// A translation that failed keeps its texts for the next one into the same language at the same version (`failed`).
// Trap: the translation is of the first language's texts, also while another is in view (`c.original`).
import { getSettings, keepTranslation, listLanguages } from "../api/client";
import { setOff } from "../off";
import type { CardEdit } from "../api/generated/CardEdit";
import type { Language } from "../api/generated/Language";
import { after, languageKey, load, type Card } from "./card-page";
import { markdown } from "./card-text";
import { readBlock } from "./card-block";
import { ownLore } from "./lore-own";
import { kept, progress, startOrResume, translateAll, type Run, type Stopped } from "./translate-texts";
import { changesBar, el, failure, reason, segmented, selectField, switchBox } from "../dom";
import { formDialog } from "../dialogs";
import { remember } from "../storage";
import { languageName, wording } from "../language/language";

/** A translation of the whole card on its way, or waiting for Keep all or Undo all. */
export interface Translating extends Run {
  /** The card's first language, as its page names it. */
  from: string;
}

/** The card's edit in its first language, whatever language is in view. */
const firstEdit = (c: Card): CardEdit | null => (c.language ? c.original : c.edit);

/** The name of the card's first language in the language in use (`inSentence`: inside a sentence); "Original" where the server cannot tell it. */
export const firstName = (c: Card, inSentence = false) => {
  const first = c.edit.languages?.[0];
  return first ? languageName(first.code, first.name, inSentence) : wording("card-languages-original");
};

/** The language bar over the texts: the switch of the card's languages, which picks whose texts show. None for a card in one. */
export function languageBar(c: Card): HTMLElement | null {
  const all = c.edit.languages ?? [];
  if (all.length < 2 || c.id === null || c.translating) return null;
  const card = c.id;
  const pick = (code: string) =>
    void after(c, async () => {
      c.language = code === all[0].code ? null : code;
      remember(languageKey(card), c.language ?? "");
      await load(c);
    });
  const now = c.language ?? all[0].code;
  return el(
    "div",
    { className: "flex f-col ai-e g-4 mode-bar" },
    el("div", { className: "flex ai-c g-8" }, el("span", { className: "meta" }, wording("settings-language")), segmented(wording("settings-language"), all.map((one): [string, string] => [one.code, languageName(one.code, one.name)]), now, pick, true)),
  );
}

/**
 * "Translate the character": the language (the one the AI writes in first, the card's own languages left out) and,
 * where the card has its own lorebook, "Its lorebook too", on; Translate starts it.
 */
export function translateDialog(c: Card): void {
  const notice = el("div", { className: "note" });
  const has = (c.edit.languages ?? []).map((one) => one.code);
  let offered: Language[] = [];
  const field = selectField([], "", () => {}, { id: "translate-language", ariaLabel: wording("settings-language") });
  setOff(field.field, wording("off-wait"));
  const lorebook = switchBox({ checked: true, id: "translate-lore" });
  const hasLore = ownLore(c.lorebooks).length > 0;
  const box = formDialog(
    c.node,
    wording("card-languages-translate-the-card"),
    [
      el("label", { className: "label", htmlFor: "translate-language" }, wording("settings-language")),
      field.node,
      hasLore && el("label", { className: "flex ai-c jc-sb g-12" }, el("span", null, wording("card-languages-its-lorebook-too")), lorebook),
      notice,
    ],
    async () => {
      const language = offered.find((one) => one.code === field.value);
      if (!language) throw new Error(wording("card-languages-choose-a-language"));
      box.close();
      void translate(c, language, hasLore && lorebook.checked);
    },
    wording("card-languages-translate"),
  );
  void Promise.all([listLanguages(), getSettings()]).then(
    ([languages, settings]) => {
      offered = languages.filter((one) => !has.includes(one.code));
      field.offer(offered.map((one) => ({ value: one.code, label: languageName(one.code, one.name) })));
      field.value = offered.some((one) => one.code === settings.language) ? settings.language : (offered[0]?.code ?? "");
      setOff(field.field, null);
      field.field.focus();
    },
    (error: unknown) => notice.replaceChildren(failure(reason(error))),
  );
}

/** Each card's run that failed: the next Translate into the same language at the same version goes on from it (`startOrResume`). */
const failed = new WeakMap<Card, Stopped>();

/** Translates the card's texts one by one into `language`, then its lorebook where asked; the page shows each as it comes. */
export async function translate(c: Card, language: Language, lorebook: boolean): Promise<void> {
  const first = firstEdit(c);
  if (!first || c.id === null) return;
  const now: Translating = { ...startOrResume(language, first, lorebook, c.edit.version, failed.get(c) ?? null), from: firstName(c) };
  c.translating = now;
  c.render();
  try {
    await translateAll(c.id, now, () => {
      if (c.translating === now) c.render();
    });
    failed.delete(c);
  } catch (error) {
    if (c.translating !== now) return;
    c.translating = null;
    if (!now.stop.signal.aborted) failed.set(c, { run: now, version: c.edit.version });
    if (!now.stop.signal.aborted) c.notice.replaceChildren(failure(reason(error)));
    c.render();
  }
}

/** Keep all: the card holds the language from now on, and its texts show. */
function keepAll(c: Card, now: Translating): void {
  const card = c.id;
  if (card === null) return;
  void c.attempt(async () => {
    await c.queue;
    await keepTranslation(card, kept(now, c.edit.version));
    c.translating = null;
    c.language = now.language.code;
    remember(languageKey(card), c.language);
    await load(c);
  });
}

/** Undo all, and Stop: the card stays as it was. */
function undoAll(c: Card, now: Translating): void {
  now.stop.abort();
  c.translating = null;
  c.render();
}

/** Words marked new: each part of the Markdown's text inside an `ins`, as the board draws a translation. */
function marked(nodes: HTMLElement[]): HTMLElement[] {
  for (const node of nodes) {
    if (node.tagName === "UL" || node.tagName === "OL") {
      marked([...node.children] as HTMLElement[]);
      continue;
    }
    const ins = el("ins", { className: "ch" });
    ins.append(...node.childNodes);
    node.append(ins);
  }
  return nodes;
}

/** The banner over the texts: how far the translation is, with Stop, then Keep all and Undo all. */
function banner(c: Card, now: Translating): HTMLElement {
  const texts = wording("card-languages-texts", { count: now.pairs.length });
  if (!now.done) {
    const doing = progress(now);
    return el("div", { className: "banner", role: "status" }, el("span", null, wording("card-languages-translating-into", { name: languageName(now.language.code, now.language.name, true), doing })), el("button", { type: "button", className: "btn btn-secondary", onclick: () => undoAll(c, now) }, wording("gen-stop")));
  }
  const entries = now.lore?.length ? wording("card-languages-and-entries", { count: now.lore.length }) : "";
  const said = wording("card-languages-translated-into-keep-the", { name: languageName(now.language.code, now.language.name, true), texts, entries });
  return el("div", { className: "banner", role: "status" }, ...changesBar(said, () => keepAll(c, now), () => undoAll(c, now)));
}

/** The texts while a translation is shown: each its original and its translation side by side, each side's words a `.tb-body` of their own, on the soft fill as a text's (cardwave.css), the latter dimmed until it comes. */
export function translationView(c: Card, now: Translating): HTMLElement[] {
  const side = (name: string, shown: HTMLElement) => el("div", null, el("p", { className: "lang" }, name), el("div", { className: "tb-body" }, shown));
  const blocks = now.pairs.map((pair) =>
    readBlock(
      pair.label,
      el(
        "div",
        { className: "tr" },
        side(now.from, el("div", { className: "md" }, ...markdown(pair.text))),
        side(languageName(now.language.code, now.language.name), pair.translated === null ? el("div", { className: "md working" }, ...markdown(pair.text)) : el("div", { className: "md" }, ...marked(markdown(pair.translated)))),
      ),
    ),
  );
  return [banner(c, now), el("div", { className: "tr-texts" }, ...blocks)];
}
