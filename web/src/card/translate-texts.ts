// A card's translation into another language, as the card page's "Translate the character…" and the chat's offer
// (chat/translate-offer.ts) both run it: the texts of the card's first language with words, one by one by the
// background model (`/api/rewrite`), its title where the character has a nickname (`CardEdit.title_translates`),
// then its own lorebook where asked; `kept` makes of it what `POST /api/cards/{id}/languages` keeps.
// Trap: a run started again after a stop or a failure (`startOrResume`) asks only for the texts not yet translated (`translateAll`).
import { rewrite, translateLore } from "../api/client";
import type { CardEdit } from "../api/generated/CardEdit";
import type { Language } from "../api/generated/Language";
import type { LoreText } from "../api/generated/LoreText";
import type { Translation } from "../api/generated/Translation";
import { textKinds } from "./card-page";
import { groupGreetingName, noteName } from "./modes";
import { wording } from "../language/language";

/** One text being translated: its name on the page, its block, its words and, once there, the translation. */
export interface Pair {
  label: string;
  /** None for the creator notes and the title, which the page has without their block. */
  reference: string | null;
  /** The card's title, kept apart from the texts. */
  title?: true;
  text: string;
  translated: string | null;
}

/** A translation of the whole card on its way, or done. */
export interface Run {
  language: Language;
  pairs: Pair[];
  /** Whether its own lorebook is translated too, and its entries once they are. */
  lorebook: boolean;
  lore: LoreText[] | null;
  stop: AbortController;
  done: boolean;
}

/** The texts of the card's first language (`first`, its edit in it) a translation translates, those with words, each named as the page names it. */
export function pairsOf(first: CardEdit): Pair[] {
  const one = first.characters[0];
  const pairs: Pair[] = [];
  const add = (label: string, reference: string | null, text: string, title?: true) => {
    if (text.trim()) pairs.push({ label, reference, text, translated: null, ...(title ? { title } : {}) });
  };
  if (first.title_translates) add(wording("character-title"), null, first.title, true);
  if (!one) return pairs;
  one.greetings.forEach((greeting, at) => add(one.greetings.length > 1 ? wording("card-languages-first-message", { at: at + 1 }) : wording("card-texts-first-message"), greeting.reference, greeting.text));
  for (const [kind, name] of textKinds()) one[kind].forEach((part, at) => add(one[kind].length > 1 ? wording("card-languages-numbered", { name, at: at + 1 }) : name, part.reference, part.text));
  for (const part of one.depth_prompts) add(noteName(part.depth), part.reference, part.text);
  one.group_greetings.forEach((greeting, at) => add(groupGreetingName(at, one.group_greetings.length > 1), greeting.reference, greeting.text));
  add(wording("card-texts-creator-notes"), null, one.creator_notes);
  return pairs;
}

/** A new run into `language`; `pairs` from an earlier one that stopped keeps what it translated. */
export const startRun = (language: Language, pairs: Pair[], lorebook: boolean): Run => ({ language, pairs, lorebook, lore: null, stop: new AbortController(), done: false });

/** The run that stopped or failed, and the card's version it was of. */
export interface Stopped {
  run: Run;
  version: number;
}

/**
 * A run into `language` of the card's first-language edit `first` (version `version`): one that stopped (`last`) into the same
 * language at the same version goes on from its translated texts and lorebook, any other starts anew. `stop` is the run's own where the caller has one.
 */
export function startOrResume(language: Language, first: CardEdit, lorebook: boolean, version: number, last: Stopped | null, stop?: AbortController): Run {
  const again = last && last.version === version && last.run.language.code === language.code ? last.run : null;
  return Object.assign(startRun(language, again?.pairs ?? pairsOf(first), lorebook), { lore: again?.lore ?? null }, stop ? { stop } : {});
}

/**
 * Translates the texts of `run` not yet translated one by one, then the card's lorebook where asked; `shown` is
 * called after each. Throws what failed, an abort by `run.stop` too.
 */
export async function translateAll(card: number, run: Run, shown: () => void): Promise<void> {
  for (const pair of run.pairs) {
    if (pair.translated !== null) continue;
    pair.translated = (await rewrite({ text: pair.text, tool: "translate", what: pair.label, given: run.language.name }, run.stop.signal)).text;
    shown();
  }
  if (run.lorebook && run.lore === null) run.lore = await translateLore(card, run.language.code, run.stop.signal);
  run.done = true;
  shown();
}

/** What keeps the run's translation as the card's language, translated from the card's version `version`. */
export function kept(run: Run, version: number): Translation {
  const free = (pair: Pair) => pair.reference === null && !pair.title;
  return {
    version,
    language: run.language.code,
    texts: run.pairs.flatMap((pair) => (pair.reference && pair.translated !== null ? [{ reference: pair.reference, text: pair.translated }] : [])),
    creator_notes: run.pairs.find(free)?.translated ?? undefined,
    title: run.pairs.find((pair) => pair.title)?.translated ?? undefined,
    lore: run.lore ?? [],
  };
}

/** How far the run is: "[n] of [m] texts", then "its lorebook". */
export function progress(run: Run): string {
  const count = run.pairs.length;
  const ready = run.pairs.filter((pair) => pair.translated !== null).length;
  return ready < count ? wording("card-languages-of", { ready, texts: wording("card-languages-texts", { count }) }) : wording("card-languages-its-lorebook");
}
