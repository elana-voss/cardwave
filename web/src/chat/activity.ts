// Activity marks (docs/design.md, Rail, "Activity marks"; board "Chats · activity marks"): a chat's line in the
// list of chats and among the rail's latest chats has a mark while that chat is not in view: the blue dot of an
// unread reply (`ChatSummary.unread`), the three grey dots of a reply being written (`writing`), the dots over
// the dot. The folded rail's round of Chats and the narrow bar's rail button carry the rail's sum (`sumMark`).
// This page alone decides "in view": the chat in the window's current tab (`chatShown`, from main.ts's `drawn`, read by address.ts's `chatOf`);
// it posts "seen" while the window is visible, when the chat is shown, when the window is shown again and when a
// reply ends there (`activityHeard`). The companion window posts its own (companion/chat.ts).
// The one place that sets a line's mark (`fit`): a line drawn is kept with its chat (`lineMark`), and an `activity`
// heard (its `writing` and `unread`, kept in `heard` until the server is heard again) sets every line of its chat in
// the page, the rail's sum following (rail.ts); nothing reads the chats anew for it.
// Traps: a tab out of the page is drawn before it is shown again, so `chatShown` puts every mark in the page right;
// the words for a screen reader stand on the line's link, as the mark is no control and hidden in view.
import { seeChat } from "../api/client";
import type { ChatSummary } from "../api/generated/ChatSummary";
import type { ServerEvent } from "../api/generated/ServerEvent";
import { chatOf } from "../address";
import { el } from "../dom";
import { wording } from "../language/language";

/** What a line's mark says, or none. */
export type Activity = "writing" | "unread" | null;

/** The chat in the current tab, or none. */
let shown: number | null = null;
let watching = false;

/**
 * The activity of each chat heard since the server was heard (`activityHeard`), by its id: it goes before what a
 * list of chats read says, which may have been read before it.
 */
const heard = new Map<number, Pick<ChatSummary, "unread" | "writing">>();

/** Each line drawn, by its link (`[data-activity]`): its chat, its name, its mark as `fit` set it, and where a new mark goes. */
const lines = new WeakMap<HTMLElement, { chat: ChatSummary; name: string; kind: Activity; mark: HTMLElement | null; place: (mark: HTMLElement) => void }>();

/** The chat's mark, as last heard: the dots while written in, over an unread dot. */
function activityOf(chat: Pick<ChatSummary, "id" | "unread" | "writing">): Activity {
  const now = heard.get(chat.id) ?? chat;
  return now.writing ? "writing" : now.unread ? "unread" : null;
}

/** What a screen reader says of a marked line called `name`. */
const said = (kind: Exclude<Activity, null>, name: string) => (kind === "writing" ? wording("activity-writing", { name }) : wording("activity-unread", { name }));

/** The mark itself, hidden from a screen reader (its words are its line's). */
export function mark(kind: Exclude<Activity, null>): HTMLElement {
  const dots = kind === "writing" ? [el("i"), el("i"), el("i")] : [];
  return el("span", { className: `activity ${kind}`, ariaHidden: "true" }, ...dots);
}

/**
 * The mark of a chat's line, or null, for the caller to put in the line: `link` is the line's link, which a screen
 * reader then reads as "[name], unread reply" or "[name], writing a reply". The chat in view keeps it hidden. A mark
 * the line gets later goes by `place`, at the link's end unless told.
 */
export function lineMark(link: HTMLElement, chat: ChatSummary, name: string, place: (made: HTMLElement) => void = (made) => link.append(made)): HTMLElement | null {
  const kind = activityOf(chat);
  const made = kind && mark(kind);
  lines.set(link, { chat, name, kind, mark: made, place });
  link.dataset.activity = String(chat.id);
  fit(link);
  return made;
}

/** The rail's sum, as last heard: the dots while any of its chats is written in, else the dot while any is unread; archived and in view count nowhere. */
export function sumOf(chats: ChatSummary[]): Activity {
  const counted = chats.filter((chat) => !chat.archived && chat.id !== shown).map(activityOf);
  return counted.includes("writing") ? "writing" : counted.includes("unread") ? "unread" : null;
}

/**
 * Puts the sum's mark on `holder` (the folded rail's Chats, the bar's rail button), named `name` there, or takes it
 * off; the name says the mark only `aloud`, where the mark shows (the wide rail's lines say their own).
 */
export function sumMark(holder: HTMLElement, name: string, kind: Activity, aloud = true): void {
  holder.querySelector(":scope > .activity")?.remove();
  if (kind) holder.append(mark(kind));
  holder.ariaLabel = kind && aloud ? said(kind, name) : name;
}

/** Sets a line's mark as its chat's activity was last heard, and shows or hides it as its chat is in view or not. */
function fit(link: HTMLElement): void {
  const line = lines.get(link);
  if (!line) return;
  const kind = activityOf(line.chat);
  if (kind !== line.kind) {
    const made = kind && mark(kind);
    if (line.mark && made) line.mark.replaceWith(made);
    else if (line.mark) line.mark.remove();
    else if (made) line.place(made);
    Object.assign(line, { kind, mark: made });
  }
  link.classList.toggle("has-activity", kind !== null);
  const hidden = line.chat.id === shown;
  if (line.mark) line.mark.hidden = hidden;
  link.ariaLabel = kind && !hidden ? said(kind, line.name) : null;
}

/** Tells the server the chat in view was seen, while the window is visible. */
function see(): void {
  // A failure is let go: the next showing or reply's end posts again.
  if (shown !== null && document.visibilityState === "visible") seeChat(shown).catch(() => {});
}

/** The current tab now shows `address`: its chat, if it is one, is in view, and every mark in the page follows. */
export function chatShown(address: string): void {
  shown = chatOf(address);
  if (!watching) {
    watching = true;
    document.addEventListener("visibilitychange", see);
  }
  for (const link of document.querySelectorAll<HTMLElement>("[data-activity]")) fit(link);
  see();
}

/**
 * A chat's activity sets its lines; the server heard again after a drop lets go of what was heard before, which
 * the lists read anew. A reply that ended in the chat in view is seen there, and so is the chat in view then.
 */
export function activityHeard(event: ServerEvent): void {
  if (event.type === "activity") {
    heard.set(event.chat_id, { writing: event.writing, unread: event.unread });
    for (const link of document.querySelectorAll<HTMLElement>(`[data-activity="${event.chat_id}"]`)) fit(link);
  }
  if (event.type === "hello") heard.clear();
  if ((event.type === "reply_ended" && event.chat_id === shown) || event.type === "hello") see();
}
