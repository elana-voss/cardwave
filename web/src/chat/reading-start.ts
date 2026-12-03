// The line where the AI's reading begins (design.md, Chat; `.reading-start`): over the oldest message the newest
// reply's prompt held, where its prompt left older ones out. Only while the side panel shows (`Screen.panelShown`);
// drawMessages places it, and the screen again when the panel opens or closes. Not a control; a note, not a live
// region. Where it goes is `readingStart`, a reply's `history_start` as the server keeps it.
import type { MessageView } from "../api/generated/MessageView";
import { el } from "../dom";
import { wording } from "../language/language";
import type { Screen } from "./screen";

/**
 * The message the line stands over: the one named by the newest message with a prompt of its own (`context`; a
 * picture the model made, a greeting and a coding task's card have none), where that prompt left older ones out
 * and the message is in `messages`; else null.
 */
export function readingStart(messages: readonly MessageView[]): number | null {
  const start = [...messages].reverse().find((message) => message.context !== null)?.history_start ?? null;
  return start !== null && messages.some((message) => message.id === start) ? start : null;
}

/** Takes the line out of the list and puts it back over its message where the side panel shows. */
export function placeReadingLine(s: Screen): void {
  s.list.querySelector(":scope > .reading-start")?.remove();
  const start = s.panelShown ? readingStart(s.view?.messages ?? []) : null;
  if (start === null) return;
  const line = el("div", { className: "reading-start", role: "note" }, wording("chat-reading-start"));
  s.list.querySelector(`:scope > [data-id="${start}"]`)?.before(line);
}
