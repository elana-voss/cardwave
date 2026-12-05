// A lorebook entry's field "Known by" (in its "More settings"): the characters whose replies get the entry,
// SillyTavern's character filter. It edits the names alone, as pills taken from the library's characters
// (`pickKeys` of entry.ts), archived ones too (`libraryNames`); a name no character has (imported, or its card
// renamed) stays, greyed. The filter's tags are shown in a grey line under it, not edited; an excluding filter is
// named "Not known by", and nothing turns it round, but emptied it is no filter, so named "Known by" again (as the
// server saves it). In a card's own lorebook it is there only where the entry has a filter already: a card holds
// one character, so there it could only switch the entry off.
// Trap: the library lists a name cut to 64 signs; one of 64 is not offered, as a cut one would match no character,
// and a pill that begins with one is not greyed.
import { listCards } from "../api/client";
import type { KnownBy } from "../api/generated/KnownBy";
import { el } from "../dom";
import { comma } from "../format";
import { wording } from "../language/language";
import { pickKeys } from "./entry";

/** How many signs of a name the library lists (the server's `MAX_LISTED_CHARS`): one this long may be cut. */
const LISTED_SIGNS = 64;

/** The names of the library's characters, the archived cards' too; `null` where the list could not be read. */
export async function libraryNames(): Promise<string[] | null> {
  try {
    const lists = await Promise.all([listCards(), listCards({ show: "archived" })]);
    return lists.flat().flatMap((card) => card.names);
  } catch {
    // The editor opens without the names: nothing is offered and no pill is greyed.
    return null;
  }
}

/**
 * The field of `known`, whose names are changed in place and `changed` told;
 * `characters` are the names of the library's characters (`null`: not known),
 * `own` whether the lorebook is a card's own. `null` where it is not shown.
 */
export function knownBy(known: KnownBy, characters: string[] | null, own: boolean, changed: () => void): HTMLElement | null {
  if (own && !known.names.length && !known.tags.length) return null;
  const library = [...new Set(characters ?? [])].filter((name) => [...name].length < LISTED_SIGNS);
  const choices = {
    offer: (typed: string) => {
      const asked = typed.trim().toLowerCase();
      return library.filter((name) => !known.names.includes(name) && name.toLowerCase().includes(asked));
    },
    // A name listed at full length may be one cut: a pill that begins with it is that character's.
    gone: (name: string) => characters !== null && !characters.some((listed) => listed === name || ([...listed].length === LISTED_SIGNS && name.startsWith(listed))),
    goneTitle: wording("lorebook-entry-not-in-your-library"),
  };
  const hint = el("p", { className: "hint" }, wording("lorebook-entry-known-by-hint"));
  const tags = known.tags.length ? [el("p", { className: "meta" }, wording("lorebook-entry-also-by-tag", { tags: known.tags.join(comma()) }))] : [];
  const named = () => (known.exclude ? wording("lorebook-entry-not-known-by") : wording("lorebook-entry-known-by"));
  const node = pickKeys(named(), wording("lorebook-entry-add-a-character"), known.names, () => {
    // Emptied, the filter is gone (the server removes it); a name picked then makes it an including one.
    if (!known.names.length && !known.tags.length && known.exclude) {
      known.exclude = false;
      node.querySelector("label")!.textContent = named();
    }
    changed();
  }, choices, ...tags, hint);
  return node;
}
