// Chats, their messages, personas and what a chat takes along: a part of client.ts. Imported by ../client.ts alone, which gives it to the screens.
import type { ChatTitle } from "../generated/ChatTitle";
import type { Attachment } from "../generated/Attachment";
import type { ChangePersonality } from "../generated/ChangePersonality";
import type { Personality } from "../generated/Personality";
import type { SetMode } from "../generated/SetMode";
import type { AddCharacter } from "../generated/AddCharacter";
import type { AddLorebook } from "../generated/AddLorebook";
import type { ChangePersona } from "../generated/ChangePersona";
import type { ChatLorebook } from "../generated/ChatLorebook";
import type { ChatQuery } from "../generated/ChatQuery";
import type { ChatSummary } from "../generated/ChatSummary";
import type { Chat } from "../generated/Chat";
import type { ChatView } from "../generated/ChatView";
import type { Flags } from "../generated/Flags";
import type { MessageText } from "../generated/MessageText";
import type { MessageView } from "../generated/MessageView";
import type { MoveHead } from "../generated/MoveHead";
import type { MoveCharacter } from "../generated/MoveCharacter";
import type { NewPersona } from "../generated/NewPersona";
import type { Persona } from "../generated/Persona";
import type { PersonaQuery } from "../generated/PersonaQuery";
import type { SendMessage } from "../generated/SendMessage";
import type { SetLore } from "../generated/SetLore";
import type { StartChat } from "../generated/StartChat";
import type { Turn } from "../generated/Turn";
import type { NodesPart } from "../generated/NodesPart";
import type { ChangeNodes } from "../generated/ChangeNodes";
import { request, withQuery, download } from "./core";

/** The chats the list of chats shows: all but the archived ones, or those `query` asks for. */
export const listChats = (query: ChatQuery = {}) => request<ChatSummary[]>("GET", withQuery("/api/chats", query));
export const startChat = (chat: StartChat) => request<ChatView>("POST", "/api/chats", chat);
export const getChat = (id: number) => request<ChatView>("GET", `/api/chats/${id}`);
/** The user has the chat in view: its unread reply is read (activity.ts). */
export const seeChat = (id: number) => request<void>("POST", `/api/chats/${id}/seen`);
export const changeChat = (id: number, flags: Flags) => request<Chat>("PATCH", `/api/chats/${id}`, flags);
/** Gives a chat the user's title ("Rename"). */
export const renameChat = (id: number, to: ChatTitle) => request<Chat>("PUT", `/api/chats/${id}/title`, to);
/** Starts a new chat with a chat's characters, in their order, and its settings ("New chat with these characters"). */
export const chatAgain = (id: number) => request<ChatView>("POST", `/api/chats/${id}/again`);
/** A chat as a file to save, of the kind SillyTavern keeps a chat in: its branch in view. */
export const exportChat = (id: number) => download(`/api/chats/${id}/export`, "chat.jsonl");
/** Switches to another swipe or branch (`follow`), or ends the view at a message. */
export const moveHead = (chatId: number, to: MoveHead) => request<ChatView>("PUT", `/api/chats/${chatId}/head`, to);
export const sendMessage = (chatId: number, message: SendMessage) =>
  request<MessageView>("POST", `/api/chats/${chatId}/messages`, message);
/** Attaches a picture or a document to the chat's next message; a picture only where the chat model sees. */
export const attach = (chatId: number, file: File) =>
  request<Attachment>("POST", withQuery(`/api/chats/${chatId}/attachments`, { name: file.name }), file);
/** What waits attached in a chat for its next message, kept across leaving it. */
export const waitingAttachments = (chatId: number) => request<Attachment[]>("GET", `/api/chats/${chatId}/attachments`);
/** Takes off an attachment that waits for the next message, with its document. */
export const removeAttachment = (id: number) => request<void>("DELETE", `/api/attachments/${id}`);
/** Where an attached picture is. */
export const attachmentUrl = (id: number) => `/api/attachments/${id}`;
export const editMessage = (id: number, text: MessageText) => request<MessageView>("PATCH", `/api/messages/${id}`, text);
/** Deletes a message in view with its versions and all that follows them. Returns the chat, which goes on from the message before. */
export const deleteMessage = (id: number) => request<ChatView>("DELETE", `/api/messages/${id}`);
/** Deletes only the version shown of a message in view, with all that follows it. Returns the chat, which shows the version before it, else the one after; a message with no other version goes whole. */
export const deleteVersion = (id: number) => request<ChatView>("DELETE", `/api/messages/${id}/version`);
/** Puts back the deletion that took the message, and the chat's view where it was. Returns the chat. */
export const restoreMessages = (id: number) => request<ChatView>("POST", `/api/messages/${id}/restore`);
/** Adds a character of a card of the library to a chat. Returns the chat, of which it is the last character. */
export const addCharacter = (chatId: number, character: AddCharacter) =>
  request<ChatView>("POST", `/api/chats/${chatId}/characters`, character);
/** Sets who replies next in a chat of several characters: whom a turn order picks, or one of them every time. Returns the chat. */
export const setTurn = (chatId: number, turn: Turn) => request<Chat>("PUT", `/api/chats/${chatId}/turn`, turn);
/** Sets a chat to one of its card's modes, or has it pick by itself (null). Returns the chat. */
export const setChatMode = (chatId: number, mode: string | null) => request<Chat>("PUT", `/api/chats/${chatId}/mode`, { mode } satisfies SetMode);
/** The personality of a chat's first character: the tools it may use as an assistant, and whether it remembers. */
export const getPersonality = (chatId: number) => request<Personality>("GET", `/api/chats/${chatId}/personality`);
/** Changes the personality of a chat's first character. Returns it. */
export const changePersonality = (chatId: number, change: ChangePersonality) => request<Personality>("PATCH", `/api/chats/${chatId}/personality`, change);
/** Moves a character of a chat to another place in its speaking order, 0 being the first. Returns the chat. */
export const moveCharacter = (characterId: number, to: MoveCharacter) => request<ChatView>("PUT", `/api/chat-characters/${characterId}/position`, to);
/** Takes a character that has written nothing out of its chat again. Returns the chat. */
export const removeCharacter = (characterId: number) => request<ChatView>("DELETE", `/api/chat-characters/${characterId}`);

/** The user's personas in plain view, by name, or those `query` asks for. */
export const listPersonas = (query: PersonaQuery = {}) => request<Persona[]>("GET", withQuery("/api/personas", query));
export const createPersona = (persona: NewPersona) => request<Persona>("POST", "/api/personas", persona);
/** Gives a persona the picture `file`, or takes its picture away (`null`). */
export const setPersonaPicture = (id: number, file: Blob | null) =>
  file ? request<Persona>("PUT", `/api/personas/${id}/picture`, file) : request<Persona>("DELETE", `/api/personas/${id}/picture`);
/** Changes a persona's name, description, order or lorebooks, makes it the default, or trashes it or takes that back. */
export const changePersona = (id: number, change: ChangePersona) => request<Persona>("PATCH", `/api/personas/${id}`, change);
/** Makes the user this persona in the chat from the next reply on; `null` takes the persona off. */
export const setPersona = (chatId: number, personaId: number | null) =>
  personaId === null
    ? request<Chat>("DELETE", `/api/chats/${chatId}/persona`)
    : request<Chat>("PUT", `/api/chats/${chatId}/persona`, { persona_id: personaId });
/** Leaves a lorebook or one of its entries out of the chat's prompts, or takes it back in. Returns the chat's lorebooks. */
export const setLore = (chatId: number, lore: SetLore) => request<ChatLorebook[]>("PUT", `/api/chats/${chatId}/lore`, lore);
/** Takes a lorebook of the library along in the chat, from the next reply on. Returns the chat's lorebooks. */
export const addLorebook = (chatId: number, lorebook: AddLorebook) =>
  request<ChatLorebook[]>("POST", `/api/chats/${chatId}/lorebooks`, lorebook);
/** Lets a lorebook of the library go from the chat. Returns the chat's lorebooks. */
export const removeLorebook = (chatId: number, lorebookId: number) =>
  request<ChatLorebook[]>("DELETE", `/api/chats/${chatId}/lorebooks/${lorebookId}`);
/** The story director's part of the chat's side panel: shown or not, dial, rhythm, the testing view of `message` or the newest kept reply. */
export const nodesPart = (chatId: number, message?: number) =>
  request<NodesPart>("GET", withQuery(`/api/chats/${chatId}/nodes`, message === undefined ? {} : { message }));
/** Sets the chat's story director dial (null: Off) and how often it runs, from the next turn. */
export const setNodes = (chatId: number, change: ChangeNodes) => request<void>("PUT", `/api/chats/${chatId}/nodes`, change);
/** Start over: clears the chat's story director state on every branch; the next reply sets it up anew. */
export const startNodesOver = (chatId: number) => request<void>("POST", `/api/chats/${chatId}/nodes/start-over`);
