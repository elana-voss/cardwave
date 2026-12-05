// Providers, models, sampling and presets: the part of client.ts that stores the provider. Imported by ../client.ts alone, which gives it to the screens.
import type { Catalog } from "../generated/Catalog";
import type { ChangeEntry } from "../generated/ChangeEntry";
import type { EntryView } from "../generated/EntryView";
import type { Kind } from "../generated/Kind";
import type { NewEntry } from "../generated/NewEntry";
import type { PickModel } from "../generated/PickModel";
import type { ProvidersView } from "../generated/ProvidersView";
import type { SetThinking } from "../generated/SetThinking";
import type { FitView } from "../generated/FitView";
import type { Sampling } from "../generated/Sampling";
import type { ChangePreset } from "../generated/ChangePreset";
import type { Chat } from "../generated/Chat";
import type { Code } from "../generated/Code";
import type { NewPreset } from "../generated/NewPreset";
import type { PresetView } from "../generated/PresetView";
import type { ChatPromptPreset } from "../generated/ChatPromptPreset";
import type { ChatReply } from "../generated/ChatReply";
import type { ChatTalk } from "../generated/ChatTalk";
import type { CopiedDefault } from "../generated/CopiedDefault";
import type { EditPromptPreset } from "../generated/EditPromptPreset";
import type { PromptPreset } from "../generated/PromptPreset";
import type { FindProvider } from "../generated/FindProvider";
import type { FoundProvider } from "../generated/FoundProvider";
import type { KnownProvider } from "../generated/KnownProvider";
import type { ListModels } from "../generated/ListModels";
import type { NamedModels } from "../generated/NamedModels";
import type { NamedPicks } from "../generated/NamedPicks";
import type { ProviderView } from "../generated/ProviderView";
import type { UsedPreset } from "../generated/UsedPreset";
import type { SetProvider } from "../generated/SetProvider";
import type { Settings } from "../generated/Settings";
import type { TestModel } from "../generated/TestModel";
import { wording } from "../../language/language";
import { request, download, store, storing, copied } from "./core";

/**
 * The user's provider, or `null` when none is set up yet: as it is stored after a store on its way, so that a
 * screen opened while another's store is still going shows what that one stored, and stores nothing older over it.
 * A screen stores only when it has read, so no two stores are on their way at once.
 */
export const getProvider = () => storing.then(() => request<ProviderView | null>("GET", "/api/provider"));

export const setProvider = (provider: SetProvider) => store(request<ProviderView>("PUT", "/api/provider", provider));

/** The account's providers (Settings › Providers) and the model of each kind, at one of them. */
export const getProviderList = () => storing.then(() => request<ProvidersView>("GET", "/api/provider-list"));
/** Adds a provider, or answers the account's one at that address with that key. */
export const addProvider = (entry: NewEntry) => request<EntryView>("POST", "/api/provider-list", entry);
/** Gives a provider another address, key or name; a key left out stays only while the address does. */
export const changeProviderEntry = (id: number, entry: ChangeEntry) => request<EntryView>("PATCH", `/api/provider-list/${id}`, entry);
/** Removes a provider, and the models of each kind at it. */
export const removeProvider = (id: number) => store(request<void>("DELETE", `/api/provider-list/${id}`));
/** The models a provider offers, with their kinds. Nothing is stored. */
export const providerModels = (id: number) => request<Catalog>("GET", `/api/provider-list/${id}/models`);
/** Puts a kind of model at a provider's model; it moves there from where it was. */
export const pickModel = (kind: Kind, pick: PickModel) => store(request<ProvidersView>("PUT", `/api/kinds/${kind}`, pick));
/** Takes search or voice back to this computer's download. */
export const unpickKind = (kind: Kind) => store(request<ProvidersView>("DELETE", `/api/kinds/${kind}`));
/** Has a ComfyUI's pictures made by its saved workflow `name` (the background model finding where the words go), or by its default one. */
export const setWorkflow = (id: number, name: string | null) => request<ProvidersView>("PUT", `/api/provider-list/${id}/workflow`, name === null ? {} : { name });
/** Has This computer's models be the GGUF files of `folder` (this computer's account alone). */
export const setThisComputer = (folder: string) => request<ProvidersView>("PUT", "/api/this-computer", { folder });
/** This computer's models: Cardwave's list and the folder's own GGUF files, with whether each fits its memory. */
export const getFitModels = () => request<FitView>("GET", "/api/this-computer/models");
/** Starts the download of a model of Cardwave's list into This computer's folder. */
export const downloadFitModel = (file: string) => request<FitView>("POST", `/api/this-computer/models/${encodeURIComponent(file)}`);
/** Cancels a model's download. */
export const cancelFitModel = (file: string) => request<FitView>("DELETE", `/api/this-computer/models/${encodeURIComponent(file)}/download`);
/** Removes a model of Cardwave's list from This computer's folder. */
export const removeFitModel = (file: string) => request<FitView>("DELETE", `/api/this-computer/models/${encodeURIComponent(file)}`);
/** Sets a kind's model's thinking: a step it offers, or the switch on or off; Off is the first form its provider takes (a small question each). */
export const setThinking = (kind: Kind, set: SetThinking) => request<ProvidersView>("PUT", `/api/kinds/${kind}/thinking`, set);
/** The account's values for a reply. */
export const getSampling = () => request<Sampling>("GET", "/api/sampling");
/** Keeps the account's values for a reply; refused where one is out of its range. */
export const setSampling = (sampling: Sampling) => store(request<Sampling>("PUT", "/api/sampling", sampling));

/** The user's model presets, in the order of their names. Which of them is in use goes by what is stored, so a screen lists them once it has read the provider. */
export const listPresets = () => request<PresetView[]>("GET", "/api/presets");
/** Keeps what a form holds as a preset, under a name no other has. */
export const createPreset = (preset: NewPreset) => request<PresetView>("POST", "/api/presets", preset);
/** Calls a preset otherwise, or has it hold what a form holds, or both. */
export const changePreset = (id: number, change: ChangePreset) => request<PresetView>("PATCH", `/api/presets/${id}`, change);
/** Makes a copy of a preset, with its key, under a name of its own. */
export const duplicatePreset = (id: number) => request<PresetView>("POST", `/api/presets/${id}/duplicate`, copied());
/** Deletes a preset for good. */
export const deletePreset = (id: number) => request<void>("DELETE", `/api/presets/${id}`);
/**
 * Puts a preset in the stored provider's place, which is a store of the provider. The answer names the provider
 * stored until then by a number (`before`), which put in use the same way takes this back.
 */
export const usePreset = (id: number) => store(request<UsedPreset>("POST", `/api/presets/${id}/use`));
/** The user's prompt presets, in the order of their names; none `in_use` is "Default", the card's own prompt. */
export const listPromptPresets = () => request<PromptPreset[]>("GET", "/api/prompt-presets");
/** Keeps a system prompt and an author's note under a name no other preset has. */
export const createPromptPreset = (preset: EditPromptPreset) => request<PromptPreset>("POST", "/api/prompt-presets", preset);
/** Gives a prompt preset another name and what it holds. */
export const changePromptPreset = (id: number, preset: EditPromptPreset) => request<PromptPreset>("PUT", `/api/prompt-presets/${id}`, preset);
/** Makes a copy of a prompt preset under a name of its own. */
export const duplicatePromptPreset = (id: number) => request<PromptPreset>("POST", `/api/prompt-presets/${id}/duplicate`, copied());
/** Makes a copy of Default, the card's own prompt: an empty preset, called after Default in the page's words. */
export const duplicateDefaultPrompt = () =>
  request<PromptPreset>("POST", "/api/prompt-presets/default/duplicate", { name: wording("prompt-default"), ...copied() } satisfies CopiedDefault);
/** Deletes a prompt preset for good. */
export const deletePromptPreset = (id: number) => request<void>("DELETE", `/api/prompt-presets/${id}`);
/** Puts a prompt preset in use for every chat that does not choose its own; `null` is "Default". */
export const usePromptPreset = (id: number | null) => request<void>("PUT", "/api/prompt-presets/in-use", { id });
/** Has a chat go by a prompt preset of its own, the card's own prompt, or the one in use. */
export const setChatPromptPreset = (chatId: number, choice: ChatPromptPreset) => request<Chat>("PUT", `/api/chats/${chatId}/prompt-preset`, choice);
/** Sets the chat's reply length and Code mode, from the next reply on. */
export const setChatReply = (chatId: number, reply: ChatReply) => request<Chat>("PUT", `/api/chats/${chatId}/reply`, reply);
/** Sets the pause in seconds between the characters' own replies and how many they write in a row. */
export const setChatTalk = (chatId: number, talk: ChatTalk) => request<Chat>("PUT", `/api/chats/${chatId}/talk`, talk);
/** The providers the app knows by name, in the order of the names. */
export const getProviders = () => request<KnownProvider[]>("GET", "/api/providers");
/** The address of the API of the provider whose website this is, for the user to take or not; `null` when none was found. */
export const findProvider = (asked: FindProvider) => request<FoundProvider | null>("POST", "/api/provider/find", asked);
/** The models the API at an address lists, asked with the key that would go there with a chat. Nothing is stored. */
export const listModels = (asked: ListModels) => request<NamedModels>("POST", "/api/provider/models", asked);
/** First run's picks of a model of each kind at the address, asked with the key (`crates/cw-provider/src/picks.rs`). */
export const pickModels = (asked: ListModels) => request<NamedPicks>("POST", "/api/provider/picks", asked);
/** Asks a model a small question, at an address and with the key that would go there with a chat: refused with the reason when it does not reply. Nothing is stored. */
export const testModel = (asked: TestModel) => request<void>("POST", "/api/provider/test", asked);
