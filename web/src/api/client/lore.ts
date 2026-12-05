// Lorebooks and their entries, memories and documents: a part of client.ts. Imported by ../client.ts alone, which gives it to the screens.
import type { AddLorebook } from "../generated/AddLorebook";
import type { LoreRewrite } from "../generated/LoreRewrite";
import type { LoreText } from "../generated/LoreText";
import type { TextDrafts } from "../generated/TextDrafts";
import type { CardLorebook } from "../generated/CardLorebook";
import type { ChangeLorebook } from "../generated/ChangeLorebook";
import type { ChangeMemory } from "../generated/ChangeMemory";
import type { EditEntry } from "../generated/EditEntry";
import type { EntryChange } from "../generated/EntryChange";
import type { Hit } from "../generated/Hit";
import type { ImportedLorebook } from "../generated/ImportedLorebook";
import type { Lorebook } from "../generated/Lorebook";
import type { LorebookEdit } from "../generated/LorebookEdit";
import type { MemoryView } from "../generated/MemoryView";
import type { DocumentView } from "../generated/DocumentView";
import type { LorebookQuery } from "../generated/LorebookQuery";
import type { NewLorebook } from "../generated/NewLorebook";
import type { Reference } from "../generated/Reference";
import type { CopiedReference } from "../generated/CopiedReference";
import type { RemovedEntry } from "../generated/RemovedEntry";
import type { Trash } from "../generated/Trash";
import { request, withQuery, download, copied } from "./core";
import { rewrite } from "./cards";

/** The library's lorebooks in plain view, by name, or those `query` asks for. */
export const listLorebooks = (query: LorebookQuery = {}) => request<Lorebook[]>("GET", withQuery("/api/lorebooks", query));
/** The library's own lorebooks in plain view, without the cards' own that its list shows too: those a chat or a card takes along. */
export const libraryLorebooks = async () => (await listLorebooks()).filter((lorebook) => !lorebook.card);
/** A card's lorebooks: those it brings, then those of the library attached to it. */
export const cardLorebooks = (cardId: number) => request<CardLorebook[]>("GET", `/api/cards/${cardId}/lorebooks`);
/** Attaches a lorebook of the library to a card, for all its chats. Returns the card's lorebooks. */
export const attachLorebook = (cardId: number, lorebook: AddLorebook) =>
  request<CardLorebook[]>("POST", `/api/cards/${cardId}/lorebooks`, lorebook);
/** Detaches a lorebook of the library from a card. Returns the card's lorebooks. */
export const detachLorebook = (cardId: number, lorebookId: number) =>
  request<CardLorebook[]>("DELETE", `/api/cards/${cardId}/lorebooks/${lorebookId}`);
/** Copies a lorebook a card brings into the library. Returns the new lorebook. */
export const copyLorebook = (cardId: number, which: Reference) =>
  request<Lorebook>("POST", `/api/cards/${cardId}/lorebooks/copy`, { ...which, ...copied() } satisfies CopiedReference);
/** Imports a lorebook file (SillyTavern world info, or a card's lorebook saved by itself) as a new lorebook. */
export const importLorebook = (file: File) =>
  request<ImportedLorebook>("POST", withQuery("/api/lorebooks", { name: file.name }), file);
/** Makes a lorebook without entries, under a name and a description. */
export const createLorebook = (lorebook: NewLorebook) => request<Lorebook>("POST", "/api/lorebooks/new", lorebook);
/** Stars, archives or trashes a lorebook, or takes that back, or gives it another name or description. */
export const changeLorebook = (id: number, change: ChangeLorebook) => request<Lorebook>("PATCH", `/api/lorebooks/${id}`, change);
/** What Search Cardwave finds of `q`: by its words, and with `meaning` by its meaning after them where the search model answers. */
export const findAll = (q: string, meaning: boolean, signal?: AbortSignal) => request<Hit[]>("GET", withQuery("/api/find", { q, meaning: meaning ? "true" : "" }), undefined, signal);
/** What the characters of the user's chats remember, as each memory holds now, the newest first (Knowledge › Memories). */
export const listMemories = () => request<MemoryView[]>("GET", "/api/memories");
/** Changes a memory's text, or who of its chat's characters and the user know it. Returns the memory. */
export const changeMemory = (id: string, change: ChangeMemory) => request<MemoryView>("PATCH", `/api/memories/${id}`, change);
/** Deletes a memory, which `restoreMemory` puts back until the server starts again. */
export const deleteMemory = (id: string) => request<void>("DELETE", `/api/memories/${id}`);
export const restoreMemory = (id: string) => request<MemoryView>("POST", `/api/memories/${id}/restore`);
/** The documents of the user's chats and cards, those in the Trash aside, the newest first (Knowledge › Documents). */
export const listDocuments = () => request<DocumentView[]>("GET", "/api/documents");
/** Gives a chat a document: a .txt, .md, .pdf or .docx file. */
export const addChatDocument = (chatId: number, file: File) =>
  request<DocumentView>("POST", withQuery(`/api/chats/${chatId}/documents`, { name: file.name }), file);
/** Gives a card a document, for every reply its character writes. */
export const addCardDocument = (cardId: number, file: File) =>
  request<DocumentView>("POST", withQuery(`/api/cards/${cardId}/documents`, { name: file.name }), file);
/** Deletes a document, which `restoreDocument` puts back until the server starts again. */
export const deleteDocument = (id: number) => request<void>("DELETE", `/api/documents/${id}`);
export const restoreDocument = (id: number) => request<DocumentView>("POST", `/api/documents/${id}/restore`);
/** Which lorebook an editor is of: one of the library, or one a card brings itself (`book`, its reference, where it is not the card's first). */
export type LoreOf = { library: number } | { card: number; book?: string };
/** Where the editor of the lorebook `of` asks, with `path` and `query` behind it. */
const lorePath = (of: LoreOf, path: string, query: object = {}) =>
  "library" in of ? withQuery(`/api/lorebooks/${of.library}${path}`, query) : withQuery(`/api/cards/${of.card}/lorebook${path}`, { book: of.book, ...query });
/** A lorebook as a file to save: Character Card V3's lorebook file. */
export const exportLorebook = (of: LoreOf) => download(lorePath(of, "/export"), "lorebook.json");
/** A lorebook as its editor shows it: its name, its description and its entries. */
export const getLorebookEdit = (of: LoreOf) => request<LorebookEdit>("GET", lorePath(of, "/edit"));
/** Gives a lorebook another name, description, scan depth or token budget ("Lorebook settings"). */
export const describeLorebook = (of: LoreOf, change: ChangeLorebook) => request<unknown>("PATCH", lorePath(of, ""), change);
/** Where an entry of a lorebook is asked for: its reference is one part of the address. */
const entryPath = (of: LoreOf, reference: string, rest = "", query: object = {}) => lorePath(of, `/entries/${encodeURIComponent(reference)}${rest}`, query);
/** Adds an entry to a lorebook, as its last. Returns the entry. */
export const addEntry = (of: LoreOf, entry: EntryChange) => request<EditEntry>("POST", lorePath(of, "/entries"), entry);
/** Changes what `change` names of a lorebook's entry; new words are a version made by `made` ("edited" where none is said). Returns the entry as it then is. */
export const changeEntry = (of: LoreOf, reference: string, change: EntryChange, made?: string) =>
  request<EditEntry>("PATCH", entryPath(of, reference, "", { made }), change);
/** Takes an entry out of a lorebook. Returns what puts it back. */
export const removeEntry = (of: LoreOf, reference: string) => request<RemovedEntry>("DELETE", entryPath(of, reference));
/** Puts an entry that was taken out back where it stood. Returns the entry. */
export const restoreEntry = (of: LoreOf, removed: RemovedEntry) => request<EditEntry>("POST", lorePath(of, "/entries/restore"), removed);
/** The versions of an entry's words, the newest first. */
export const entryDrafts = (of: LoreOf, reference: string) => request<TextDrafts>("GET", entryPath(of, reference, "/drafts"));
/** Moves a lorebook a card brings into the library, which the card then uses ("Move to library"). Returns it as the library lists it. */
export const moveLorebook = (cardId: number, which: Reference) => request<Lorebook>("POST", `/api/cards/${cardId}/lorebook/move`, which);
/** Puts a lorebook moved into the library back into the card (the Undo of "Move to library"). */
export const moveBack = (cardId: number, lorebookId: number) => request<void>("POST", `/api/cards/${cardId}/lorebooks/${lorebookId}/back`);
/** Has the background model change a lorebook's entries by one of the lorebook's AI tools; nothing stored. `signal` stops it. */
export const rewriteLore = (asked: LoreRewrite, signal?: AbortSignal) => request<LoreText[]>("POST", "/api/rewrite/lore", asked, signal);
