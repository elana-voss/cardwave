// The state a prompt's editor (../views/prompt.ts) shares with its list of entries (entry-list.ts) and the form of
// the entry shown (prompt-entry.ts): the prompt, its entries, which is shown, and the editor's actions on them,
// each of which saves (by the entry's ID, one call each) and draws what it changed.
// Traps: the entries are replaced, never changed in place (./entries.ts), and a reading of another window's change
// replaces them too, so a part reads `entries` anew each time and holds an entry's ID, never its index or the entry.
import type { PromptEntry } from "../api/generated/PromptEntry";
import type { PromptPreset } from "../api/generated/PromptPreset";
import type { Settings } from "../api/generated/Settings";
import type { EntryChange } from "./entries";

export interface PromptEditor {
  /** The prompt's ID; none for Default, which is read-only. */
  readonly id: number | null;
  readonly readOnly: boolean;
  /** The prompt's address, `…/{id}/{index}` naming an entry of it. */
  readonly base: string;
  preset: PromptPreset | null;
  entries: PromptEntry[];
  /** The account's settings: "Prefer the card's …" greys "Card may replace this". */
  settings: Settings | null;
  /** The index of the entry shown. */
  at: number;
  /** The IDs of the entries with a change not yet saved ("Messages back" typed, saved when its field is left, or a
   * change whose save failed): leaving saves them, and a reading of the prompt keeps their fields. */
  unsaved: Set<number>;
  /** Starts writing the shown text entry's name; none for a slot, a special entry and Default. */
  renameEntry: (() => void) | null;
  /** Saves the entry `id` as `entries` holds it, after the saves before it; `made`: what made a changed text
   * ("restored"), none the user. */
  saveEntry(id: number, made?: string): Promise<void>;
  /** Changes the entry `id`, saves it, and draws the list and, with `redraw` where it is the one shown, the entry. */
  change(id: number, what: EntryChange, redraw?: boolean): void;
  /** Moves the entry `id` to the place `to`, the one shown staying shown. */
  move(id: number, to: number): void;
  /** Deletes the entry `id`; from 960 px down the list shows again. */
  remove(id: number): void;
  /** Opens the entry at `index` by the address. */
  choose(index: number): void;
  /** Draws the list of entries anew. */
  drawLines(): void;
}
