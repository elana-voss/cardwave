// Cards, their pictures, expressions, figures, import and export, and the Trash: a part of client.ts. Imported by ../client.ts, account.ts (`figures`) and lore.ts (`rewrite`) alone; client.ts gives it to the screens.
import type { Interview } from "../generated/Interview";
import type { InterviewMove } from "../generated/InterviewMove";
import type { InterviewStart } from "../generated/InterviewStart";
import type { InterviewCorrected } from "../generated/InterviewCorrected";
import type { InterviewNotIt } from "../generated/InterviewNotIt";
import type { InterviewReadBack } from "../generated/InterviewReadBack";
import type { InterviewStep } from "../generated/InterviewStep";
import type { InterviewWrite } from "../generated/InterviewWrite";
import type { InterviewWritten } from "../generated/InterviewWritten";
import type { ReadBack } from "../generated/ReadBack";
import type { Unsaved } from "../generated/Unsaved";
import type { CardExpressions } from "../generated/CardExpressions";
import type { Expression } from "../generated/Expression";
import type { ExpressionPack } from "../generated/ExpressionPack";
import type { CardFigureChanged } from "../generated/CardFigureChanged";
import type { CardFigures } from "../generated/CardFigures";
import type { ChangeHeld } from "../generated/ChangeHeld";
import type { Figure } from "../generated/Figure";
import type { NewFigure } from "../generated/NewFigure";
import type { SetCardFigure } from "../generated/SetCardFigure";
import type { NewPack } from "../generated/NewPack";
import type { SetCardExpressions } from "../generated/SetCardExpressions";
import type { CardDetail } from "../generated/CardDetail";
import type { CardEdit } from "../generated/CardEdit";
import type { Language } from "../generated/Language";
import type { LoreText } from "../generated/LoreText";
import type { LoreTranslation } from "../generated/LoreTranslation";
import type { Translation } from "../generated/Translation";
import type { TranslationOffer } from "../generated/TranslationOffer";
import type { NewSummary } from "../generated/NewSummary";
import type { TextDrafts } from "../generated/TextDrafts";
import type { CardQuery } from "../generated/CardQuery";
import type { CardSummary } from "../generated/CardSummary";
import type { CardVersion } from "../generated/CardVersion";
import type { ChatCharacter } from "../generated/ChatCharacter";
import type { ChatPicture } from "../generated/ChatPicture";
import type { Chat } from "../generated/Chat";
import type { Flags } from "../generated/Flags";
import type { Imported } from "../generated/Imported";
import type { NewCard } from "../generated/NewCard";
import type { GeneratorPicks } from "../generated/GeneratorPicks";
import type { TagCount } from "../generated/TagCount";
import type { ThumbnailSize } from "../generated/ThumbnailSize";
import type { Trash } from "../generated/Trash";
import type { Rewrite } from "../generated/Rewrite";
import type { Rewritten } from "../generated/Rewritten";
import type { CardPicture } from "../generated/CardPicture";
import type { MakeCardPicture } from "../generated/MakeCardPicture";
import type { PictureChanged } from "../generated/PictureChanged";
import type { PictureWords } from "../generated/PictureWords";
import type { UsePicture } from "../generated/UsePicture";
import { language } from "../../language/language";
import { send, request, withQuery, download } from "./core";

/** The cards the library shows: all of them, or those `query` asks for. */
export const listCards = (query: CardQuery = {}) => request<CardSummary[]>("GET", withQuery("/api/cards", query));
/** The tags the library's list can be narrowed by, as `query` asks for it, each with how many of the cards listed have it. */
export const cardTags = (query: CardQuery = {}) => request<TagCount[]>("GET", withQuery("/api/cards/tags", query));
/** The library's characters by their whole names, each once, the archived cards' too ("Known by"). */
export const characterNames = () => request<string[]>("GET", "/api/cards/names");
/** A card as its page shows it. */
export const getCard = (id: number) => request<CardDetail>("GET", `/api/cards/${id}`);
/** A card's texts as they are written, in `language` where the card has it (else in its first). */
export const getCardEdit = (id: number, language?: string | null) =>
  request<CardEdit>("GET", `/api/cards/${id}/edit${language ? `?language=${encodeURIComponent(language)}` : ""}`);
/** The languages the app names, in its menus' order. */
export const listLanguages = () => request<Language[]>("GET", "/api/languages");
/** Has the background model translate the card's own lorebook into `language` (a code); nothing stored. `signal` stops it. */
export const translateLore = (id: number, language: string, signal?: AbortSignal) =>
  request<LoreText[]>("POST", `/api/cards/${id}/lore-translation`, { language } satisfies LoreTranslation, signal);
/** Keeps a card's translation as a whole: the card holds the language beside its first. */
export const keepTranslation = (id: number, translation: Translation) => request<CardVersion>("POST", `/api/cards/${id}/languages`, translation);
/** The translation of its card the chat `chatId` offers, by the languages' codes; none where it offers none. */
export const translationOffer = (chatId: number) => request<TranslationOffer | null>("GET", `/api/chats/${chatId}/translation-offer`);
/** "Not now": the card's translation is not offered again. */
export const declineTranslation = (id: number) => request<void>("POST", `/api/cards/${id}/translation-declined`, {});
/** Saves an edit of a card, each text it changes a draft ("restored" where an earlier draft is gone back to); a chat with it uses it from its next reply on. Returns the card's version: the one it had, when the edit changed nothing. */
export const saveCardEdit = (id: number, edit: CardEdit, made?: string) =>
  request<CardVersion>("PUT", `/api/cards/${id}/edit${made ? `?made=${encodeURIComponent(made)}` : ""}`, edit);
/** Has the background model change a card's text by one of its AI tools; answers the new text, nothing stored. `signal` stops it. */
export const rewrite = (asked: Rewrite, signal?: AbortSignal) => request<Rewritten>("POST", "/api/rewrite", asked, signal);
/** The drafts of a card's text `reference`, the newest first, and for a greeting the greetings taken out of the card. */
export const textDrafts = (id: number, reference: string) =>
  request<TextDrafts>("GET", `/api/cards/${id}/drafts?reference=${encodeURIComponent(reference)}`);
/** Gives a described card the summary the user wrote. */
export const setSummary = (id: number, summary: string) => request<void>("PUT", `/api/cards/${id}/summary`, { summary } satisfies NewSummary);
/** The chats with a card's characters, the one written in last first. */
export const cardChats = (id: number) => request<Chat[]>("GET", `/api/cards/${id}/chats`);
/** Stars, archives or trashes a card, or takes that back. */
export const changeCard = (id: number, flags: Flags) => request<CardSummary>("PATCH", `/api/cards/${id}`, flags);
/** The longest text sent as the page closes in a request that outlives it (at most 64 KB, three bytes a sign). */
const KEEPALIVE_TEXT = 16_000;

/** A field's unsaved text (../unsaved.ts), or null where none is kept. */
export const getUnsaved = (field: string) => request<Unsaved | null>("GET", `/api/unsaved/${encodeURIComponent(field)}`);
/** Keeps a field's unsaved text, an empty one forgetting it; with `closing`, also while the page closes. */
export const keepUnsaved = async (field: string, text: string, closing = false) => {
  // A request that outlives the page carries at most 64 KB, so a longer text goes as any other request.
  await send("PUT", `/api/unsaved/${encodeURIComponent(field)}`, { text } satisfies Unsaved, undefined, {}, closing && text.length <= KEEPALIVE_TEXT);
};
/** Imports a card file (CCV4 or SillyTavern PNG) as a new card, which keeps the file's name for its texts' imported drafts. */
export const importCard = (file: File) => request<Imported>("POST", `/api/cards?name=${encodeURIComponent(file.name)}`, file);
/** Removes the HTML of an imported card's texts, their words kept; each changed text keeps an earlier version. */
export const removeHtml = (id: number) => request<CardVersion>("POST", `/api/cards/${id}/remove-html`);

/** A file's bytes in base64. */
const base64 = (file: Blob) =>
  new Promise<string>((done, failed) => {
    const reader = new FileReader();
    reader.onload = () => done(String(reader.result).split(",")[1] ?? "");
    reader.onerror = () => failed(reader.error);
    reader.readAsDataURL(file);
  });

/** Has the chat model write a card of the character generator's picks, and makes it. `signal` stops it, and no card is made. */
export const generateCard = (picks: GeneratorPicks, signal?: AbortSignal) => request<Imported>("POST", "/api/generator", picks, signal);
/** A new "Make a character together" at its opening question, in the style of the settings. It fails where no chat model is set up. */
export const getInterview = () => request<InterviewStart>("GET", "/api/interview");
/** The interview's next state after a move on its question. `signal` stops the model, and nothing of the step is kept. */
export const stepInterview = (interview: Interview, action: InterviewMove, signal?: AbortSignal) =>
  request<Interview>("POST", "/api/interview/step", { interview, action, language: language() } satisfies InterviewStep, signal);
/** The read-back's lines of a finished interview. `signal` stops the model. */
export const readBackInterview = (interview: Interview, signal?: AbortSignal) =>
  request<ReadBack>("POST", "/api/interview/read-back", { interview } satisfies InterviewReadBack, signal);
/** "That's not it": the question at `question` of the log answered anew, and the read-back anew. Nothing is kept on the server. */
export const correctInterview = (asked: InterviewNotIt, signal?: AbortSignal) => request<InterviewCorrected>("POST", "/api/interview/not-it", asked, signal);
/** Writes the character and makes its card; a refusal is the error `model_declined`. `signal` stops it, and no card is made. */
export const writeInterview = (asked: InterviewWrite, signal?: AbortSignal) => request<InterviewWritten>("POST", "/api/interview/write", asked, signal);
/** Makes a card from scratch, of what a new card's page holds, with its `picture` (PNG, JPEG or WebP), or without one. Returns it as an import does. */
export const createCard = async (card: Omit<NewCard, "picture">, picture: Blob | null) =>
  request<Imported>("POST", "/api/cards/new", picture ? { ...card, picture: await base64(picture) } : card);
/**
 * A card as a file to save, in the format chosen in the settings. A SillyTavern
 * card holds one character: `character`, or else the card's first.
 */
export const exportCard = (id: number, character?: string) =>
  download(withQuery(`/api/cards/${id}/export`, { character }), "card.png");
/** Address of a card version's picture, whole: a card's page shows that. */
export const cardImageUrl = (versionId: number) => `/api/card-versions/${versionId}/image`;
/** The expression packs the app holds outside the Trash, by name ("Add expressions"). */
export const expressionPacks = () => request<ExpressionPack[]>("GET", "/api/expressions");
/** Address of a pack's picture of one mood. */
export const expressionUrl = (pack: number, mood: string) => `/api/expressions/${pack}/${mood}`;
/** A card's expression pack, or none. */
export const cardExpressions = (card: number) => request<ExpressionPack | null>("GET", `/api/cards/${card}/expressions`);
/** Gives a card a pack the app holds, or takes its pack off; answers the one it had, for Undo. */
export const setCardExpressions = (card: number, pack: number | null) =>
  request<CardExpressions>("PUT", `/api/cards/${card}/expressions`, { pack } satisfies SetCardExpressions);
/** Keeps a pack of a zip or of pictures named by mood once, called `name` where it is new, and gives it the card. */
export const expressionsFromFiles = async (card: number, name: string, files: File[]) => {
  const pack: NewPack = { name, files: await Promise.all(files.map(async (file) => ({ name: file.name, data: await base64(file) }))) };
  return request<CardExpressions>("POST", `/api/cards/${card}/expressions`, pack);
};
/** Takes a pack out of the Trash (or moves one no card has there). */
export const changeExpressionPack = (id: number, change: ChangeHeld) => request<void>("PATCH", `/api/expressions/${id}`, change);
/** Deletes a pack in the Trash for good. */
export const deleteExpressionPack = (id: number) => request<void>("DELETE", `/api/expressions/${id}`);
/** The 3D figures the app holds outside the Trash, by name ("Add a 3D figure"). */
export const figures = () => request<Figure[]>("GET", "/api/figures");
/** A figure's file, and its still. */
export const figureFileUrl = (figure: number) => `/api/figures/${figure}/file`;
export const figureStillUrl = (figure: number) => `/api/figures/${figure}/still`;
/** A card's figure and its modes'. */
export const cardFigures = (card: number) => request<CardFigures>("GET", `/api/cards/${card}/figures`);
/** Gives a card, or its mode, a figure the app holds, or takes it off; answers the one it had, for Undo. */
export const setCardFigure = (card: number, figure: number | null, mode: string | null) =>
  request<CardFigureChanged>("PUT", `/api/cards/${card}/figures`, { figure, mode } satisfies SetCardFigure);
/** Keeps a figure of a file once, with the still drawn of it (a PNG in base64), and gives it the card or its mode. */
export const figureFromFile = async (card: number, file: File, still: string, mode: string | null) => {
  const figure: NewFigure = { file_name: file.name, data: await base64(file), still, mode };
  return request<CardFigureChanged>("POST", `/api/cards/${card}/figures`, figure);
};
/** Takes a figure out of the Trash (or moves one no card has there). */
export const changeFigure = (id: number, change: ChangeHeld) => request<void>("PATCH", `/api/figures/${id}`, change);
/** Deletes a figure in the Trash for good. */
export const deleteFigure = (id: number) => request<void>("DELETE", `/api/figures/${id}`);
/** The figure the companion shows, or none (its robot). */
export const companionFigure = () => request<Figure | null>("GET", "/api/companion/figure");
/** The picture of a reply's mood, which the chat's portrait shows. */
export const messageExpression = (message: number) => request<Expression>("GET", `/api/messages/${message}/expression`);
/** The pictures a card's chat shows from, with the one it shows first. */
export const cardChatPictures = (id: number) => request<ChatPicture[]>("GET", `/api/cards/${id}/chat-pictures`);
/** Every picture a card had, the one it shows first, then the newest first ("Earlier pictures"). */
export const cardPictures = (id: number) => request<CardPicture[]>("GET", `/api/cards/${id}/pictures`);
/** Address of one of a card's pictures, whole. */
export const cardPictureUrl = (id: number, picture: number) => `/api/cards/${id}/pictures/${picture}`;
/** Makes a picture file (PNG, JPEG or WebP) the card's picture; the one before stays among its pictures. */
export const pictureFromFile = (id: number, file: Blob) => request<PictureChanged>("POST", `/api/cards/${id}/pictures`, file);
/** Has the card show one of its pictures. */
export const useCardPicture = (id: number, picture: number) => request<PictureChanged>("PUT", `/api/cards/${id}/picture`, { picture } satisfies UsePicture);
/** Has the background model read the whole card and write what its picture shows, for the image model. */
export const pictureWords = (id: number, signal?: AbortSignal) => request<PictureWords>("POST", `/api/cards/${id}/pictures/words`, undefined, signal);
/** Has the image model draw `words` for the card: the picture joins the card's, not shown until it is used. */
export const makeCardPicture = (id: number, words: string) => request<CardPicture>("POST", `/api/cards/${id}/pictures/made`, { words } satisfies MakeCardPicture);
/** The sizes the server makes a picture small in, by what draws it: a line of a list, or a tile of the Gallery and an entry of Discovery. */
const SMALL = { row: "96x128", tile: "512x768" } as const satisfies Record<string, ThumbnailSize>;
/**
 * Address of a card version's picture made small, for a list. It is the whole
 * picture where the server has no smaller one to give: a picture no larger
 * than that, a card without art.
 */
export const cardThumbnailUrl = (versionId: number, small: keyof typeof SMALL) => withQuery(cardImageUrl(versionId), { size: SMALL[small] });
/**
 * Address of a chat character's picture for the round beside its name, from
 * the address the chat tells for it (`ChatCharacter::avatar_url`): its card's
 * picture is asked for as small as a list's line has it, and an avatar of its
 * own, which the server keeps in one size, as it is.
 */
export const avatarUrl = ({ avatar_url, version_id }: Pick<ChatCharacter, "avatar_url" | "version_id">) =>
  avatar_url === cardImageUrl(version_id) ? cardThumbnailUrl(version_id, "row") : avatar_url;

/** What is in the Trash, and for how many days an item stays there. */
export const getTrash = () => request<Trash>("GET", "/api/trash");
/** Deletes all that is in the Trash for good. */
export const emptyTrash = () => request<void>("DELETE", "/api/trash");
/** Deletes a card for good. It has to be in the Trash. */
export const deleteCard = (id: number) => request<void>("DELETE", `/api/cards/${id}`);
/** Deletes a chat for good. It has to be in the Trash. */
export const deleteChat = (id: number) => request<void>("DELETE", `/api/chats/${id}`);
/** Deletes a persona for good. It has to be in the Trash. */
export const deletePersona = (id: number) => request<void>("DELETE", `/api/personas/${id}`);
/** Deletes a lorebook for good. It has to be in the Trash. */
export const deleteLorebook = (id: number) => request<void>("DELETE", `/api/lorebooks/${id}`);
