// "Play as this character" in the Character page's menu: a persona of the library made from the character, a copy
// with its name, its Description as written and its picture, linked to nothing. Its traps: the texts are those of
// `c.edit`, as `c.detail` has the macros filled in; and in a persona's description `{{user}}` is the persona and
// `{{char}}` whoever it chats with, so the two are written anew, in one pass.
import { cardImageUrl, changePersona, createPersona, setPersonaPicture } from "../api/client";
import type { EditCharacter } from "../api/generated/EditCharacter";
import { smallPictureAt } from "../art";
import type { MenuItem } from "../dialogs";
import { announce } from "../dom";
import { wording } from "../language/language";
import { SHOWN, type Card } from "./card-page";

/** The macros of the character and the user, in the case, with the spaces and the argument the server takes (cw-prompt's macros.rs, `evaluate`). */
export const NAMES = /\{\{\s*(char|bot|user)(?: [^{}:]*|:[^{}]*)?\}\}/gi;

/** How many signs a persona's name has at most (cw-library's personas.rs); a character's may have more. */
export const MAX_NAME = 64;

/** The character's Description for a persona: its texts of no mode, or else its first, its macros as the persona's. */
export function personaDescription(one: EditCharacter): string {
  const texts = one.description.filter(({ text }) => text.trim());
  const always = texts.filter(({ modes }) => !modes?.length);
  const written = (always.length ? always : texts.slice(0, 1)).map(({ text }) => text.trim()).join("\n\n");
  return written.replace(NAMES, (_, macro: string) => (macro.toLowerCase() === "user" ? "{{char}}" : one.name));
}

/** Makes the persona and says so, with Undo; a refused picture leaves it without one, the failure thrown. */
export async function playAs(one: EditCharacter, avatar: string, version: number): Promise<void> {
  const own = cardImageUrl(version);
  const picture = (await smallPictureAt(avatar)) ?? (avatar === own ? null : await smallPictureAt(own));
  const made = await createPersona({ name: [...one.name.trim()].slice(0, MAX_NAME).join(""), description: personaDescription(one) });
  try {
    if (picture) await setPersonaPicture(made.id, picture);
  } finally {
    announce(wording("play-as-done", { name: made.name }), async () => void (await changePersona(made.id, { trashed: true })));
  }
}

/** The menu's line; what is being saved is waited for, as a save gives the card a new version and its pictures new addresses. */
export const playAsItem = (c: Card): MenuItem => ({
  label: wording("play-as"),
  shape: "persona",
  action: () =>
    c.attempt(async () => {
      await c.queue;
      const character = c.detail?.characters[SHOWN];
      if (c.detail && character) await playAs(c.edit.characters[SHOWN], character.avatar_url, c.detail.card.version_id);
    }),
});
