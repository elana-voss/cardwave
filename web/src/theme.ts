// How the app looks by the user's choice, which is kept in the browser for the
// next start: the theme (the system's, light, dark, or one of the five looks of app/looks.css, each its own colour
// scheme; Cyberpunk is left out, the owner, 2026-11-06), the chat's layout (bubbles or plain), the message pictures (on or off; Settings alone sets them, so no `LOOK`), Compact (every size about a fifth smaller)
// and the chat's message colours (`textSet`, Grey until chosen, set only in the view menu; a character's chat and the companion's page
// show it as `data-text-set`, `showTextSet`). The title bar's view menu (view-menu.ts) and Settings › Appearance set the same choices; each choice tells the
// page by the event `LOOK` on the document, so what shows a choice is drawn anew.
//
// `theme`, `setTheme` and `themes` (their words in the language in use) are the theme; index.html sets it and Compact before the page is drawn, under
// the same names. `chatLayout`, `setChatLayout`, `showChatLayout` and `chatLayouts` are the chat's layout,
// which the root says as `data-chat` and styles.css draws a chat's messages by; main.ts has it shown at the
// start, as `showMessagePictures` the root's `data-msg-pictures`.
import type { PageViews } from "./dom";
import { remember, remembered } from "./storage";
import { wording } from "./language/language";

/** The event on the document that tells of a choice of the look. */
export const LOOK = "look";
const told = () => document.dispatchEvent(new Event(LOOK));

/** System, light, dark and the five looks (app/looks.css): the source tools/looks.py writes those and public/early.js's list from. */
export type Theme = "system" | "light" | "dark" | "downtempo" | "outrun" | "retrowave" | "neonwave-dark" | "neonwave-light";

/** The themes to choose from, each with its words in the language in use. */
export const themes = (): [Theme, string][] => [
  ["system", wording("theme-system")],
  ["light", wording("theme-light")],
  ["dark", wording("theme-dark")],
  ["downtempo", wording("theme-downtempo")],
  ["outrun", wording("theme-outrun")],
  ["retrowave", wording("theme-retrowave")],
  ["neonwave-dark", wording("theme-neonwave-dark")],
  ["neonwave-light", wording("theme-neonwave-light")],
];

/** The choice is kept under this name. index.html reads it too, to set the theme before the page is drawn. */
const THEME = "theme";

/** The theme chosen; the system's while none was. */
export const theme = (): Theme => themes().find(([name]) => name === remembered(THEME))?.[0] ?? "system";

/** Sets the theme at once and keeps the choice. The root's `data-theme` names it; without it the system's light or dark counts. */
export function setTheme(to: Theme): void {
  remember(THEME, to);
  if (to === "system") delete document.documentElement.dataset.theme;
  else document.documentElement.dataset.theme = to;
  told();
}

/** How a chat draws its messages: each a bubble, the user's at the right, or each as text under its name. */
export type ChatLayout = "bubbles" | "plain";

export const chatLayouts = (): [ChatLayout, string][] => [
  ["bubbles", wording("layout-bubbles")],
  ["plain", wording("layout-plain")],
];

/** The layout is kept under this name. */
const CHAT_LAYOUT = "chat-layout";

/** The chat's layout chosen; bubbles while none was. */
export const chatLayout = (): ChatLayout => chatLayouts().find(([name]) => name === remembered(CHAT_LAYOUT))?.[0] ?? "bubbles";

/** Has the page draw chats in the layout `to`: the root's `data-chat` says which. */
export function showChatLayout(to: ChatLayout = chatLayout()): void {
  document.documentElement.dataset.chat = to;
}

/** Sets the chat's layout at once and keeps the choice. */
export function setChatLayout(to: ChatLayout): void {
  remember(CHAT_LAYOUT, to);
  showChatLayout(to);
  told();
}

/** The small pictures beside each message's name are kept on or off under this name. */
const MESSAGE_PICTURES = "message-pictures";

/** Are the message pictures on: on until switched off (the owner, 2026-11-17). */
export const messagePictures = (): boolean => remembered(MESSAGE_PICTURES) !== "off";

/** Has the page draw the message pictures or not: the root's `data-msg-pictures` is "off" while they are off. */
export function showMessagePictures(on: boolean = messagePictures()): void {
  if (on) delete document.documentElement.dataset.msgPictures;
  else document.documentElement.dataset.msgPictures = "off";
}

/** Switches the message pictures on or off at once, in every chat, and keeps the choice. */
export function setMessagePictures(on: boolean): void {
  remember(MESSAGE_PICTURES, on ? "on" : "off");
  showMessagePictures(on);
}

/** A chat's views in the view menu: its layouts, the same choice as Settings' Chat layout. */
export const CHAT_VIEWS: PageViews = { heading: () => wording("view-page-chat"), get list() {
    return chatLayouts();
  }, now: () => chatLayout(), choose: (to) => setChatLayout(to as ChatLayout) };

/** Compact is kept under this name. index.html reads it too, to set it before the page is drawn. */
const DENSITY = "density";

/** Whether Compact is on; off while it was never chosen. */
export const compact = (): boolean => remembered(DENSITY) === "compact";

/** Turns Compact on or off at once and keeps the choice: the root's `data-density="compact"`, whose sizes cardwave.css has. */
export function setCompact(on: boolean): void {
  remember(DENSITY, on ? "compact" : "regular");
  if (on) document.documentElement.dataset.density = "compact";
  else delete document.documentElement.dataset.density;
  told();
}

/**
 * The chat's message colours: one soft grey matched to the theme and the bubbles (Grey, what a user who chose none gets),
 * none of their own (Off, the theme's), or the set for light or for dark themes (174b draws them).
 */
const TEXT_SETS = ["grey", "off", "light", "dark"] as const;
export type TextSet = (typeof TEXT_SETS)[number];

/** The sets to choose from, each with its words and its grey line under them in the language in use. */
export const textSets = (): [TextSet, string, string][] => [
  ["grey", wording("text-set-grey"), wording("text-set-grey-note")],
  ["off", wording("text-set-off"), wording("text-set-off-note")],
  ["light", wording("text-set-light"), wording("text-set-light-note")],
  ["dark", wording("text-set-dark"), wording("text-set-dark-note")],
];

/** The set is kept under this name, which another window of the app hears of by the `storage` event. */
const TEXT_SET = "text-set";

/** The set chosen; Grey while none was (Off, once chosen, is kept as "off"). */
export const textSet = (): TextSet => TEXT_SETS.find((name) => name === remembered(TEXT_SET)) ?? "grey";

/** Sets the chat's message colours at once and keeps the choice, Off too. */
export function setTextSet(to: TextSet): void {
  remember(TEXT_SET, to);
  told();
}

/**
 * Has `root` (a character's chat, the companion's page) draw its messages in the set chosen, while `applies()`:
 * `data-text-set` names it, absent for Off. Followed as it is chosen anew in this window or another; `show` draws it
 * again where `applies` may answer otherwise now (a character added to the chat), `stop` ends following.
 */
export function showTextSet(root: HTMLElement, applies: () => boolean = () => true): { show(): void; stop(): void } {
  const show = () => {
    const now = textSet();
    if (applies() && now !== "off") root.dataset.textSet = now;
    else delete root.dataset.textSet;
  };
  show();
  const stop = new AbortController();
  document.addEventListener(LOOK, show, { signal: stop.signal });
  window.addEventListener("storage", (event) => event.key === TEXT_SET && show(), { signal: stop.signal });
  return { show, stop: () => stop.abort() };
}
