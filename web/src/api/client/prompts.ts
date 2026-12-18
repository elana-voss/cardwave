// Prompts (prompt presets): the list, their names alone (a card's and a chat's choice), one prompt, a new one, its
// changes by entry (rename, an entry changed, added, deleted, put back, moved; the server's whole PUT is the API's alone), a copy, a deletion, the import of SillyTavern presets,
// the prompt given to a card and a chat's choice: a part of client.ts. Imported by ../client.ts alone.
// Traps: Default has no ID and an empty name (the page words it); its copy goes by its own route with that word.
// The import's route takes files in one JSON body (the server reads no multipart); the app sends one file per
// request, each answered on its own (../../prompts/prompt-actions.ts).
import type { ChangePromptEntry } from "../generated/ChangePromptEntry";
import type { Chat } from "../generated/Chat";
import type { MovedPromptEntry } from "../generated/MovedPromptEntry";
import type { NewPromptEntry } from "../generated/NewPromptEntry";
import type { RestoredPromptEntry } from "../generated/RestoredPromptEntry";
import type { ChosenPromptPreset } from "../generated/ChosenPromptPreset";
import type { ImportedPreset } from "../generated/ImportedPreset";
import type { PresetFile } from "../generated/PresetFile";
import type { PromptChoice } from "../generated/PromptChoice";
import type { PromptEntry } from "../generated/PromptEntry";
import type { PromptName } from "../generated/PromptName";
import type { PromptPreset } from "../generated/PromptPreset";
import type { TextDrafts } from "../generated/TextDrafts";
import { request, copied } from "./core";

/** Default first (ID `null`), then the prompts in a person's order of names. */
export const listPrompts = () => request<PromptPreset[]>("GET", "/api/prompt-presets");
/** The prompts' IDs and names alone, in the list's order, Default first (ID `null`). */
export const promptNames = () => request<PromptName[]>("GET", "/api/prompt-presets/names");
/** One prompt with its entries; `null`: Default. 404 where it is gone. */
export const getPrompt = (id: number | null) => request<PromptPreset>("GET", `/api/prompt-presets/${id ?? "default"}`);
/** A new prompt holding Default's entries; 409 where the name is taken. */
export const newPrompt = (name: string) => request<PromptPreset>("POST", "/api/prompt-presets", { name });
/** Renames the prompt; 400 `taken` where another has the name. Each entry call below answers the prompt as stored,
 * changing the one entry (by its ID) against the entries as they are, so another window's changes stay. */
export const renamePrompt = (id: number, name: string) => request<PromptPreset>("PATCH", `/api/prompt-presets/${id}`, { name });
/** Has the entry `entry.id` hold `entry` (its kind kept); `made` what made a changed text ("restored"). */
export const changePromptEntry = (id: number, entry: PromptEntry, made?: string) =>
  request<PromptPreset>("PATCH", `/api/prompt-presets/${id}/entries/${entry.id}`, { entry, made } satisfies ChangePromptEntry);
/** A new text entry named `name` after the entry `after` (its ID; none: at the end). */
export const addPromptEntry = (id: number, name: string, after?: number) =>
  request<PromptPreset>("POST", `/api/prompt-presets/${id}/entries`, { name, after } satisfies NewPromptEntry);
/** Deletes the text entry `entry` (its ID). */
export const deletePromptEntry = (id: number, entry: number) => request<PromptPreset>("DELETE", `/api/prompt-presets/${id}/entries/${entry}`);
/** Puts a deleted text entry back at the place `at` (Undo), under its ID where that is free. */
export const restorePromptEntry = (id: number, entry: PromptEntry, at: number) =>
  request<PromptPreset>("POST", `/api/prompt-presets/${id}/entries/restore`, { entry, at } satisfies RestoredPromptEntry);
/** Moves the entry `entry` (its ID) to the place `to`. */
export const movePromptEntry = (id: number, entry: number, to: number) =>
  request<PromptPreset>("POST", `/api/prompt-presets/${id}/entries/${entry}/move`, { to } satisfies MovedPromptEntry);
/** The earlier texts of the prompt's entry `entry` (its ID), the newest first. */
export const promptEntryDrafts = (id: number, entry: number) =>
  request<TextDrafts>("GET", `/api/prompt-presets/${id}/drafts?entry=${entry}`);
/** A copy of the prompt, "[name] (copy)"; of Default (`id` null) under `defaultName`. */
export const duplicatePrompt = (id: number | null, defaultName: string) =>
  id === null
    ? request<PromptPreset>("POST", "/api/prompt-presets/default/duplicate", { name: defaultName, ...copied() })
    : request<PromptPreset>("POST", `/api/prompt-presets/${id}/duplicate`, copied());
/** Deletes the prompt: its cards go by Default, its chats by their card's. */
export const deletePrompt = (id: number) => request<void>("DELETE", `/api/prompt-presets/${id}`);
/** Takes a deleted prompt back, with its cards and chats (the Undo of a deletion). */
export const restorePrompt = (id: number) => request<PromptPreset>("POST", `/api/prompt-presets/${id}/restore`);
/** Imports SillyTavern presets, each file a prompt or why not, in their order. */
export const importPrompts = (files: PresetFile[]) =>
  request<ImportedPreset[]>("POST", "/api/prompt-presets/import", { files });
/** The prompt given to the card; `null`: Default. */
export const cardPrompt = async (cardId: number) =>
  (await request<ChosenPromptPreset>("GET", `/api/cards/${cardId}/prompt-preset`)).id;
/** Gives the card a prompt; `null`: Default. */
export const giveCardPrompt = (cardId: number, id: number | null) =>
  request<void>("PUT", `/api/cards/${cardId}/prompt-preset`, { id });
/** Has the chat go by a prompt of its own, by Default, or by its card's. Answers with the chat. */
export const chooseChatPrompt = (chatId: number, choice: PromptChoice) => request<Chat>("PUT", `/api/chats/${chatId}/prompt-preset`, choice);
