// The state a prompt's editor (../views/prompt.ts) shares with its list of entries (entry-list.ts) and the form of
// the entry shown (prompt-entry.ts): the prompt, its entries, which is shown, and the editor's actions on them,
// each of which saves and draws what it changed.
// Traps: the entries are replaced, never changed in place (./entries.ts), so a part reads `entries` anew each time
// and holds an entry's index, not the entry.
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
  /** A change not yet saved ("Messages back" typed, saved when its field is left): leaving saves it. */
  unsaved: boolean;
  /** Starts writing the shown text entry's name; none for a slot, a special entry and Default. */
  renameEntry: (() => void) | null;
  /** Saves the prompt after the saves before it; `made`: what made a changed text ("restored"), none the user. */
  save(made?: string): Promise<void>;
  /** Changes the entry at `index`, saves, and draws the list and, with `redraw` where it is the one shown, the entry. */
  change(index: number, what: EntryChange, redraw?: boolean): void;
  /** Moves the entry at `from` to `to`, the one shown following its entry. */
  move(from: number, to: number): void;
  /** Deletes the entry at `index`; from 960 px down the list shows again. */
  remove(index: number): void;
  /** Opens the entry at `index` by the address. */
  choose(index: number): void;
  /** Draws the list of entries anew. */
  drawLines(): void;
}
