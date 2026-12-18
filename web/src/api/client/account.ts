// The account, lock, settings, backup, companion, searching, describing, dictation, voice and About: a part of client.ts. Imported by ../client.ts alone, which gives it to the screens.
import type { NeedsOverview } from "../generated/NeedsOverview";
import type { Account } from "../generated/Account";
import type { Status } from "../generated/Status";
import type { CompanionMoves } from "../generated/CompanionMoves";
import type { CompanionPlan } from "../generated/CompanionPlan";
import type { CompanionState } from "../generated/CompanionState";
import type { CompanionAct } from "../generated/CompanionAct";
import type { CompanionFigure } from "../generated/CompanionFigure";
import type { AppScreen } from "../generated/AppScreen";
import type { AccountLine } from "../generated/AccountLine";
import type { NetworkState } from "../generated/NetworkState";
import type { ChangeMcp } from "../generated/ChangeMcp";
import type { McpSettings } from "../generated/McpSettings";
import type { SignIn } from "../generated/SignIn";
import type { SignInWith } from "../generated/SignInWith";
import type { ChangePassword } from "../generated/ChangePassword";
import type { ChangeSettings } from "../generated/ChangeSettings";
import type { Companion } from "../generated/Companion";
import type { ChangeExperimental } from "../generated/ChangeExperimental";
import type { LockState } from "../generated/LockState";
import type { RenameAccount } from "../generated/RenameAccount";
import type { Settings } from "../generated/Settings";
import type { FolderImport } from "../generated/FolderImport";
import type { Describing } from "../generated/Describing";
import type { DescribingAgain } from "../generated/DescribingAgain";
import type { DictationModel } from "../generated/DictationModel";
import type { Heard } from "../generated/Heard";
import type { SearchModel } from "../generated/SearchModel";
import type { SpeakText } from "../generated/SpeakText";
import type { CharacterVoice } from "../generated/CharacterVoice";
import type { VoiceChoice } from "../generated/VoiceChoice";
import type { VoiceModel } from "../generated/VoiceModel";
import type { Trash } from "../generated/Trash";
import { language, wording } from "../../language/language";
import { send, request, withQuery, download } from "./core";
import { type Answered, errorWords } from "../../language/errors";
import { figures } from "./cards";

/** The account the page acts for: what its user is called. A screen asks account.ts, which asks here once. */
export const getAccount = () => request<Account>("GET", "/api/account");
/** Gives the account another name. Returns the account as it is then. */
export const renameAccount = (to: RenameAccount) => request<Account>("PUT", "/api/account", to);
export const getSettings = () => request<Settings>("GET", "/api/settings");
/** Whether the server waits for the password, whether one is on, and while it waits the account's name. */
export const getLock = () => request<LockState>("GET", "/api/lock");
/** Whether the page is to sign in, and the accounts it can sign in to. */
export const getSignIn = () => request<SignIn>("GET", "/api/sign-in");
/** Signs the page in to `account`, with its `password` where it asks for one; the page starts anew then. */
export const signIn = (account: number, password?: string) => request<void>("POST", "/api/sign-in", { account, password } satisfies SignInWith);
export const signOut = () => request<void>("POST", "/api/sign-out", {});
/** The accounts the page can switch to, the one it is signed in to `current`. */
export const listAccounts = () => request<AccountLine[]>("GET", "/api/accounts");
/** Adds an account for someone else (this computer's account alone). */
export const addAccount = (name: string, password: string) => request<AccountLine>("POST", "/api/accounts", { name, password });
export const resetPassword = (id: number, password: string) => request<void>("PUT", `/api/accounts/${id}/password`, { password });
/** Deletes an account with all it holds, for good. */
export const deleteAccount = (id: number) => request<void>("DELETE", `/api/accounts/${id}`);
/** Gives the account the picture `file` (a PNG or a JPEG), which the server makes small, or takes it away (`null`). */
export const setPicture = (file: Blob | null) => (file ? request<Account>("PUT", "/api/account/picture", file) : request<Account>("DELETE", "/api/account/picture"));
/** Whether other devices of the home network reach Cardwave, and where; switched on and off. */
export const getNetwork = () => request<NetworkState>("GET", "/api/network");
export const setNetwork = (on: boolean) => request<NetworkState>("PUT", "/api/network", { on });
/** Has Windows let other devices of the network through its firewall, which asks the user; answers once they did. */
export const allowInFirewall = () => request<NetworkState>("POST", "/api/network/firewall");
export const getMcp = () => request<McpSettings>("GET", "/api/mcp/settings");
export const changeMcp = (change: ChangeMcp) => request<McpSettings>("PUT", "/api/mcp/settings", change);
/** Gives the server the password it waits for; a wrong one is refused (401). */
export const unlock = (password: string) => request<void>("POST", "/api/unlock", { password });
/** Switches the password on (`password`), changes it (`current` and `password`) or switches it off (`current`). */
export const setPassword = (change: ChangePassword) => request<LockState>("PUT", "/api/password", change);
/** Has the app wait for the password again ("Lock"). */
export const lockApp = () => request<void>("POST", "/api/password/lock");
/**
 * Has the browser save all the server holds, with its key sealed by `password` (where no password is on; else by
 * the one that is), as it comes, never held in the page: a form's post into a hidden frame, so the page stays. A
 * file saved loads nothing into the frame; what the server refuses does, and is given to `failed`.
 */
export function saveBackup(password: string | undefined, failed: (reason: string) => void): void {
  const frame = document.querySelector<HTMLIFrameElement>("iframe[name=backup]") ?? document.body.appendChild(Object.assign(document.createElement("iframe"), { name: "backup", hidden: true }));
  frame.onload = () => {
    // The frame's first, empty page loads late in some browsers (Firefox).
    const page = frame.contentDocument;
    if (!page || page.URL === "about:blank") return;
    let answered: Answered = null;
    try {
      answered = JSON.parse(page.body.textContent ?? "");
    } catch {
      // Not the server's JSON: the backup failed, with no more said.
    }
    failed(answered?.code ? errorWords(400, answered) : wording("client-backup-failed"));
  };
  const form = Object.assign(document.createElement("form"), { method: "post", action: "/api/backup/save", target: "backup", hidden: true });
  if (password !== undefined) form.append(Object.assign(document.createElement("input"), { type: "hidden", name: "password", value: password }));
  document.body.append(form);
  form.submit();
  form.remove();
}
/** Puts what the backup `file` holds in the place of all the server holds; `password` is the one it was made with, where it needs one (else 401). */
export const restoreBackup = async (file: Blob, password?: string) => {
  // Percent-encoded, as a header holds ASCII alone.
  await send("POST", "/api/backup", file, undefined, password === undefined ? {} : { "X-Cardwave-Password": encodeURIComponent(password) });
};
export const changeSettings = (change: ChangeSettings) => request<Settings>("PATCH", "/api/settings", change);
/** The page's change of the companion kept whole on its way, so that the next reads what this one stored. */
let wholeChange: Promise<unknown> = Promise.resolve();
/**
 * Changes `patch` of the companion's settings (which the server keeps whole) onto them as read just before, so that
 * nothing else of it is undone; the changes go one after another. Answers the settings then.
 */
export function changeCompanion(patch: Partial<Companion>): Promise<Settings> {
  const sent = wholeChange.then(async () => {
    const held = (await getSettings()).companion;
    return changeSettings({ companion: { ...held, ...patch } });
  });
  wholeChange = sent.catch(() => {});
  return sent;
}
/**
 * Changes the experimental features sent (Settings' Experimental section, the story director's view); the server
 * merges them, so a page that read the others long ago undoes none of them.
 */
export const changeExperimental = (change: ChangeExperimental) => changeSettings({ experimental: change });
/** Starts importing the cards of `folder` and its subfolders, in the background (409 while one goes on). */
export const importCardFolder = (folder: string) => request<FolderImport>("POST", "/api/card-folder/import", { folder });
/** How far the last import of a folder of cards came, `null` before any since the server started. */
export const getCardFolderImport = () => request<FolderImport | null>("GET", "/api/card-folder/import");
/** The folder first run offers as the folder of cards: the one chosen, else the user's Documents folder; `null` for neither. */
export const getOfferedCardFolder = () => request<string | null>("GET", "/api/card-folder/offered");
/** What the companion's figure does next, after a reply in its chat: the worker model's moves. */
export const planMoves = (plan: CompanionPlan) => request<CompanionMoves>("POST", "/api/companion/plan", plan);
/** What the companion knows now: its figure, Cardwave's screen and the companion's chat. */
export const companionState = () => request<CompanionState>("GET", "/api/companion/state");
/** Has the companion's figure do `steps` in place of what it does; answers what it knows once it has begun them. */
export const companionAct = (act: CompanionAct) => request<CompanionState>("POST", "/api/companion/act", act);
/** The companion window says what its figure does. */
export const companionSaid = (figure: CompanionFigure) => request<void>("PUT", "/api/companion/live", figure);
/** Cardwave's window says which screen it shows. */
export const companionApp = (app: AppScreen) => request<void>("PUT", "/api/companion/app", app);
/** How far the worker model has come with describing the characters, and "Describe characters", which queues those not described yet. */
export const getDescribing = () => request<Describing>("GET", "/api/describe");
/** What the view By need shows over its cards: the needs any card has, and how many cards are read. */
export const getNeeds = () => request<NeedsOverview>("GET", "/api/needs");
export const describeCards = () => request<Describing>("POST", "/api/describe");
export const stopDescribing = () => request<Describing>("DELETE", "/api/describe");
/** How far "Describe all again" has come, and how many it describes. */
export const getDescribingAgain = () => request<DescribingAgain>("GET", "/api/describe/again");
/** Describes every character not in the Trash again; each keeps its old description and needs until the new have come. */
export const describeAllAgain = () => request<DescribingAgain>("POST", "/api/describe/again");
/** Stops that after the character in hand; what else is queued goes on. */
export const stopDescribingAgain = () => request<DescribingAgain>("DELETE", "/api/describe/again");
/** The search model's state: not downloaded, downloading or ready, and how many cards it has yet to read. */
export const getSearchModel = () => request<SearchModel>("GET", "/api/search");
/** Starts downloading the search model (605 MB, from Hugging Face). */
export const downloadSearchModel = () => request<SearchModel>("POST", "/api/search/download");
export const cancelSearchDownload = () => request<SearchModel>("DELETE", "/api/search/download");
/** Removes the search model's file; the search goes by words alone again. */
export const removeSearchModel = () => request<SearchModel>("DELETE", "/api/search");
/** Dictation's state: its model not downloaded, downloading or ready. */
export const getDictation = () => request<DictationModel>("GET", "/api/dictation");
/** Starts downloading dictation's model (574 MB, from Hugging Face). */
export const downloadDictation = () => request<DictationModel>("POST", "/api/dictation/download");
export const cancelDictationDownload = () => request<DictationModel>("DELETE", "/api/dictation/download");
/** Removes dictation's model. */
export const removeDictation = () => request<DictationModel>("DELETE", "/api/dictation");
/** The words said in `wav`, a WAV file, as dictation's model hears them on the server's computer. */
export const hear = (wav: Blob, signal?: AbortSignal) => request<Heard>("POST", "/api/dictation/hear", wav, signal);
/** Has the server load dictation's model ahead, so the first recording is heard as fast as the next; answers at once. */
export const loadDictation = () => request<void>("POST", "/api/dictation/load");
/** The voice's state: not downloaded, downloading or ready, with the voices to choose. */
export const getVoice = () => request<VoiceModel>("GET", "/api/voice");
/** The voices Cardwave ships, with their licences, wherever Voice is. */
export const getShippedVoices = () => request<VoiceChoice[]>("GET", "/api/voice/shipped");

/** The app's version, and when its server was built. */
export const getStatus = () => request<Status>("GET", "/api/status");

/** A model or list the page "About Cardwave" names: what it is for the app, and its license's text by its place in `texts`. */
export type Licensed = { name: string; what: string; license: string; by: string; text: number };

/** A library the app is built of, or a program it comes with or downloads, with its license texts. */
export type Library = { name: string; version: string; license: string; texts: number[] };

/** What the page "About Cardwave" lists: a file that comes with the UI (tools/licenses.py writes it), not the server's. */
export type Licenses = { models: Licensed[]; figures: Licensed[]; lists: Licensed[]; libraries: Library[]; texts: string[] };

export const getLicenses = () => request<Licenses>("GET", "/licenses.json");
/** A file that comes with the UI: its text, empty where there is none (a missing one is answered with index.html). */
const shipped = (path: string) =>
  fetch(path).then((answer) => (answer.ok && !answer.headers.get("content-type")?.includes("text/html") ? answer.text() : ""));

/**
 * "What's new" (About Cardwave, views/about.ts): its Markdown in the language `code`, `whats-new.<code>.md`, else the
 * English `whats-new.md`; empty where there is none.
 */
export const getWhatsNew = async (code = "en") => (code !== "en" && (await shipped(`/whats-new.${code}.md`))) || shipped("/whats-new.md");
/** Starts downloading the voice (about 192 MB, from Hugging Face and PyPI). */
export const downloadVoice = () => request<VoiceModel>("POST", "/api/voice/download");
export const cancelVoiceDownload = () => request<VoiceModel>("DELETE", "/api/voice/download");
/** Removes the whole voice model, English's and each language's files. */
export const removeVoice = () => request<VoiceModel>("DELETE", "/api/voice");
/** Reads a text aloud: the answer's body is the sound as it is made, 16-bit little-endian samples at the voice's rate. `signal` stops it. */
export const speak = (text: SpeakText, signal: AbortSignal) => send("POST", "/api/voice/speak", text, signal);
/** Starts downloading the voice's language `id` (160 MB or more, from Hugging Face). */
export const downloadVoiceLanguage = (id: string) => request<VoiceModel>("POST", `/api/voice/languages/${id}`);
/** Cancels the language's download where it runs, else removes it. */
export const removeVoiceLanguage = (id: string) => request<VoiceModel>("DELETE", `/api/voice/languages/${id}`);
/** Makes a voice of a recording, a WAV file of 16-bit PCM (wav.ts). */
export const makeVoice = (name: string, wav: Blob) => request<VoiceChoice>("POST", withQuery("/api/voice/own", { name }), wav);
export const renameVoice = (id: string, name: string) => request<VoiceModel>("PATCH", `/api/voice/own/${id}`, { name });
export const deleteVoice = (id: string) => request<VoiceModel>("DELETE", `/api/voice/own/${id}`);
/** The cards whose character reads in a voice of its own. */
export const getCharacterVoices = () => request<CharacterVoice[]>("GET", "/api/voice/characters");
export const setCharacterVoice = (card: number, voice: string) => request<CharacterVoice[]>("PUT", `/api/voice/characters/${card}`, { voice });
export const unsetCharacterVoice = (card: number) => request<CharacterVoice[]>("DELETE", `/api/voice/characters/${card}`);
