// What the prompts' list, a prompt's editor, Create, the card page and the chat share of prompts (prompt
// presets): a prompt's address and its name as the page words it, a new prompt, a copy, deleting one with its Undo,
// and what an import's file came to. Traps: Default has no ID and an empty name; its address is `default`; the server names a new or imported
// prompt "[name] 2" and on where its name is taken, whatever the case.
import { deletePrompt, duplicatePrompt, importPrompts, newPrompt, restorePrompt } from "../api/client";
import type { PromptPreset } from "../api/generated/PromptPreset";
import type { Refusal } from "../api/generated/Refusal";
import { announce } from "../dom";
import type { Came } from "../library/importing";
import { wording } from "../language/language";

/** The editor's address of a prompt; Default's has `default` for its ID. */
export const promptAddress = (id: number | null) => `#/library/prompts/${id ?? "default"}`;

/** A prompt's name as the page shows it: Default's in the user's language. */
export const promptName = (preset: Pick<PromptPreset, "id" | "name">) => (preset.id === null ? wording("prompts-default") : preset.name);

/** Makes a new prompt, "New prompt" or the server's first free name after it, and opens it in its editor. */
export async function makePrompt(): Promise<void> {
  const made = await newPrompt(wording("create-new-prompt"));
  location.hash = promptAddress(made.id);
}

/** Copies a prompt, Default too ("Default (copy)" in the user's language), and answers with the copy. */
export const copyPrompt = (preset: Pick<PromptPreset, "id" | "name">) => duplicatePrompt(preset.id, wording("prompts-default"));

/** The question before deleting a prompt, saying where its cards go then. */
export const deleteQuestion = (preset: Pick<PromptPreset, "name" | "cards">) =>
  preset.cards ? wording("prompts-delete-ask-cards", { name: preset.name, count: preset.cards }) : wording("prompts-delete-ask", { name: preset.name });

/**
 * Deletes the prompt `id` and says so with an Undo, which takes it back, its cards and chats with it, then runs
 * `undone`. `carry` keeps the notice over the next screen, for a caller that leaves its screen next.
 */
export async function deletePromptWithUndo(id: number, name: string, undone: () => Promise<void> | void, carry = false): Promise<void> {
  await deletePrompt(id);
  announce(
    wording("prompts-deleted", { name }),
    async () => {
      await restorePrompt(id);
      await undone();
    },
    carry,
  );
}

/** Why a SillyTavern file did not become a prompt, in the user's language. */
export function refusalWords(refused: Refusal): string {
  if (refused === "text_completion") return wording("prompts-refused-text-completion");
  return refused === "not_a_preset" ? wording("prompts-refused-not-a-preset") : wording("prompts-refused-broken");
}

/** Imports a SillyTavern preset's file: what it came to, or an error saying why it was not taken. */
export async function importPrompt(file: File): Promise<Came> {
  const [came] = await importPrompts([{ name: file.name, text: await file.text() }]);
  if (came?.kind !== "made") throw new Error(refusalWords(came?.kind === "refused" ? came.refused : "broken"));
  const { name, entries, entries_on } = came.preset;
  const counts = wording("prompts-came", { count: entries.length, on: entries_on });
  const said = came.taken ? wording("prompts-renamed", { name, taken: came.taken }) : counts;
  return { title: name, warnings: [], open: promptAddress(came.preset.id), said };
}
