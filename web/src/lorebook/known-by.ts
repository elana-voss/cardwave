// A lorebook entry's field "Known by" (in its "More settings"): the characters whose replies get the entry,
// SillyTavern's character filter. It edits the names alone, as pills taken from the library's characters
// (`pickKeys` of entry.ts), archived ones too (`libraryNames`); a name no character has (imported, or its card
// renamed) stays, greyed. The filter's tags are shown in a grey line under it, not edited; an excluding filter is
// named "Not known by", and nothing turns it round, but emptied it is no filter, so named "Known by" again (as the
// server saves it). In a card's own lorebook it is there only where the entry has a filter already: a card holds
// one character, so there it could only switch the entry off. The names come whole from the server's one answer
// (`characterNames`), not from the library's list, which cuts them.
import { characterNames } from "../api/client";
import type { KnownBy } from "../api/generated/KnownBy";
import { el } from "../dom";
import { comma } from "../format";
import { wording } from "../language/language";
import { pickKeys } from "./entry";

/** The names of the library's characters, the archived cards' too; `null` where the list could not be read. */
export async function libraryNames(): Promise<string[] | null> {
  try {
    return await characterNames();
  } catch {
    // The editor opens without the names: nothing is offered and no pill is greyed.
    return null;
  }
}

/**
 * The field of `known`, whose names are changed in place and `changed` told the name and whether it was added;
 * `characters` are the names of the library's characters (`null`: not known),
 * `own` whether the lorebook is a card's own. `null` where it is not shown.
 */
export function knownBy(known: KnownBy, characters: string[] | null, own: boolean, changed: (name: string, added: boolean) => void): HTMLElement | null {
  if (own && !known.names.length && !known.tags.length) return null;
  const library = [...new Set(characters ?? [])];
  const choices = {
    offer: (typed: string) => {
      const asked = typed.trim().toLowerCase();
      return library.filter((name) => !known.names.includes(name) && name.toLowerCase().includes(asked));
    },
    gone: (name: string) => characters !== null && !characters.includes(name),
    goneTitle: wording("lorebook-entry-not-in-your-library"),
  };
  const hint = el("p", { className: "hint" }, wording("lorebook-entry-known-by-hint"));
  const tags = known.tags.length ? [el("p", { className: "meta" }, wording("lorebook-entry-also-by-tag", { tags: known.tags.join(comma()) }))] : [];
  const named = () => (known.exclude ? wording("lorebook-entry-not-known-by") : wording("lorebook-entry-known-by"));
  const node = pickKeys(named(), wording("lorebook-entry-add-a-character"), known.names, (name, added) => {
    // Emptied, the filter is gone (the server removes it); a name picked then makes it an including one.
    if (!known.names.length && !known.tags.length && known.exclude) {
      known.exclude = false;
      node.querySelector("label")!.textContent = named();
    }
    changed(name, added);
  }, choices, ...tags, hint).node;
  return node;
}
