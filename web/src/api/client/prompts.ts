// Prompts (prompt presets): the list, their names alone (a card's and a chat's choice), one prompt, a new one, a change, a copy, a deletion, the import of SillyTavern presets,
// the prompt given to a card and a chat's choice: a part of client.ts. Imported by ../client.ts alone.
// Traps: Default has no ID and an empty name (the page words it); its copy goes by its own route with that word.
// The import's route takes files in one JSON body (the server reads no multipart); the app sends one file per
// request, each answered on its own (../../prompts/prompt-actions.ts).
import type { Chat } from "../generated/Chat";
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
/** Stores the prompt's name and entries, as its editor holds them; `made` what made the changed texts ("restored"). */
export const changePrompt = (id: number, name: string, entries: PromptEntry[], made?: string) =>
  request<PromptPreset>("PUT", `/api/prompt-presets/${id}`, { name, entries, made });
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
