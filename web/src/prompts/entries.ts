// A prompt's entries as its editor changes them: move, add, delete, the
// counts its panel shows and the grey line under each entry. Pure: no DOM,
// no server; every change returns a new list.
// Traps: the order among "In the chat" entries at one depth is their place
// in the list (`numbered` writes order = index before a save); the two
// special entries are never deleted, only emptied and switched off. A new
// entry holds a local ID below 0 until a save gives it the server's; it goes
// out as ID 0 (`numbered`). An entry is of one of three kinds (`kind`): text,
// slot (no text) or special.

import type { PromptEntry } from "../api/generated/PromptEntry";
import type { Role } from "../api/generated/Role";
import type { Slot } from "../api/generated/Slot";
import { wording } from "../language/language";

export type TextEntry = Extract<PromptEntry, { kind: "text" }>;
export type SpecialEntry = Extract<PromptEntry, { kind: "special" }>;

/**
 * What the editor changes of an entry: what every kind holds, or with `kind` the fields of that kind alone. A change
 * without `kind` may not name a kind's field (`withChange` would drop it without a trace).
 */
export type EntryChange =
  | (Common & { kind?: undefined; text?: never; depth?: never; card_may_replace?: never })
  | (Common & { kind: "text" } & Partial<Pick<TextEntry, "text" | "depth">>)
  | (Common & { kind: "special" } & Partial<Pick<SpecialEntry, "text" | "card_may_replace">>);
type Common = { name?: string; on?: boolean; role?: Role };

/** An entry's own text; a slot's is none (""). */
export function textOf(entry: PromptEntry | undefined): string {
  return entry && entry.kind !== "slot" ? entry.text : "";
}

/** The list with the entry at `from` put at `to`; unchanged where either is outside it. */
export function moved(entries: PromptEntry[], from: number, to: number): PromptEntry[] {
  if (from < 0 || from >= entries.length || to < 0 || to >= entries.length || from === to) return entries;
  const next = entries.slice();
  const [entry] = next.splice(from, 1);
  next.splice(to, 0, entry);
  return next;
}

/** The last local ID handed to a new entry, counting down from 0. */
let local = 0;

/** The list with a new text entry after `after` (at the end where -1), switched on, said by System in its place. */
export function added(entries: PromptEntry[], name: string, after = -1): PromptEntry[] {
  const entry: PromptEntry = { id: --local, name, on: true, role: "system", order: 0, kind: "text", text: "", depth: null };
  const at = after < 0 || after >= entries.length ? entries.length : after + 1;
  const next = entries.slice();
  next.splice(at, 0, entry);
  return next;
}

/** The list without `index`; a special or slot entry stays (only text entries are deleted). */
export function deleted(entries: PromptEntry[], index: number): PromptEntry[] {
  const entry = entries[index];
  if (!entry || !deletable(entry)) return entries;
  return entries.filter((_, i) => i !== index);
}

/** Whether the user may delete the entry: a text entry of its own. */
export function deletable(entry: PromptEntry): boolean {
  return entry.kind === "text";
}

/** The list with one entry changed; a change of another kind's fields leaves those of the entry as they are. */
export function changed(entries: PromptEntry[], index: number, change: EntryChange): PromptEntry[] {
  return entries.map((entry, i) => (i === index ? withChange(entry, change) : entry));
}

function withChange(entry: PromptEntry, change: EntryChange): PromptEntry {
  const { name = entry.name, on = entry.on, role = entry.role } = change;
  if (entry.kind === "text" && "kind" in change && change.kind === "text") {
    const { text = entry.text, depth = entry.depth } = change;
    return { ...entry, name, on, role, text, depth };
  }
  if (entry.kind === "special" && "kind" in change && change.kind === "special") {
    const { text = entry.text, card_may_replace = entry.card_may_replace } = change;
    return { ...entry, name, on, role, text, card_may_replace };
  }
  return { ...entry, name, on, role };
}

/** The list as it is saved: each entry's order its place in the list. */
export function numbered(entries: PromptEntry[]): PromptEntry[] {
  return entries.map((entry, order) => ({ ...entry, id: Math.max(entry.id, 0), order }));
}

/**
 * The entries with the IDs the server gave the new ones of a save: `sent` the entries as they were when it went out
 * (before `numbered`), `saved` as they came back in the same order; each new one takes the ID by its local ID, so its
 * earlier texts are found and one added meanwhile takes none.
 */
export function withIds(entries: PromptEntry[], sent: PromptEntry[], saved: PromptEntry[]): PromptEntry[] {
  const given = new Map(sent.flatMap((entry, at) => (entry.id < 0 && saved[at] ? [[entry.id, saved[at].id] as const] : [])));
  return entries.map((entry) => (given.has(entry.id) ? { ...entry, id: given.get(entry.id)! } : entry));
}

/** How many entries are on, of how many. */
export function counts(entries: PromptEntry[]): { on: number; all: number } {
  return { on: entries.filter((e) => e.on).length, all: entries.length };
}

/** Each slot's words (where they come from, the sentence about it, its name), a call each, so the build's check of the words (language/keys.ts) sees every key. */
const SLOTS: Record<Slot, { source: () => string; about: () => string; name: () => string }> = {
  description: { source: () => wording("prompt-from-card"), about: () => wording("prompt-slot-description-about"), name: () => wording("prompt-slot-description") },
  personality: { source: () => wording("prompt-from-card"), about: () => wording("prompt-slot-personality-about"), name: () => wording("prompt-slot-personality") },
  scenario: { source: () => wording("prompt-from-card"), about: () => wording("prompt-slot-scenario-about"), name: () => wording("prompt-slot-scenario") },
  examples: { source: () => wording("prompt-from-card"), about: () => wording("prompt-slot-examples-about"), name: () => wording("prompt-slot-examples") },
  persona: { source: () => wording("prompt-from-persona"), about: () => wording("prompt-slot-persona-about"), name: () => wording("prompt-slot-persona") },
  lorebook: { source: () => wording("prompt-from-lorebooks"), about: () => wording("prompt-slot-lorebook-about"), name: () => wording("prompt-slot-lorebook") },
  chat: { source: () => wording("prompt-from-chat"), about: () => wording("prompt-slot-chat-about"), name: () => wording("prompt-slot-chat") },
};

/** The sentence under a slot's name in the editor: where its words come from. */
export function slotAbout(slot: Slot): string {
  return SLOTS[slot].about();
}

/** The name an entry is shown by: a slot's and the special entries' fixed in the user's language (a file's or the
 * default's own name for them is not shown), a text entry's its own. */
export function entryName(entry: PromptEntry): string {
  if (entry.kind === "special") return entry.special === "main" ? wording("prompt-main") : wording("prompt-post-history");
  return entry.kind === "slot" ? SLOTS[entry.slot].name() : entry.name;
}

/** Who says an entry, in the user's language: System, You or AI. */
export function roleWords(role: PromptEntry["role"]): string {
  if (role === "user") return wording("prompt-role-user");
  return role === "assistant" ? wording("prompt-role-assistant") : wording("prompt-role-system");
}

/** The grey line under an entry in the list: where a slot's words come from, else who says it and where. */
export function entryLine(entry: PromptEntry): string {
  if (entry.kind === "slot") return SLOTS[entry.slot].source();
  const role = roleWords(entry.role);
  if (entry.kind === "special") return wording("prompt-line-special", { role });
  if (entry.depth === null) return wording("prompt-line-in-place", { role });
  return wording("prompt-line-back", { role, count: entry.depth });
}
