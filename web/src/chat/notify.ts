// The system's notification (desktop/src/notify.rs, which also shows none while one of the app's windows has the
// focus) that a reply is ready, failed, or that a tool waits for your permission: one each, sent by the desktop app's
// own window alone (`appWindow`), titled with the chat's name as its tab says it (`chatName`), in fixed words, never
// the reply's. The switch "Notifications" in Settings (the setting `notifications`, on at first;
// settings/notify-line.ts) turns them off.
//
// Traps: a reply stopped ends as one ready does, which the focus on the window keeps quiet; so does a continue that
// added no words. A reply ends without its message both when stopped before any text (nothing is said) and when its
// tools made pictures (its message, kept or gone where it had no words, is ready), told apart by the server's `fresh`,
// never by the chat read anew, which gives only the title and the speaker. The title names the first character to
// join, as the chat's tab does; the asking one is the speaker of the reply that asks.
import type { ServerEvent } from "../api/generated/ServerEvent";
import { getChat, getSettings } from "../api/client";
import { appWindow, desktop } from "../desktop";
import { chatName } from "../chat-title";
import { firstJoined, speakerOf } from "./panel";
import { wording } from "../language/language";

/**
 * What `event` tells the user, as a notification's words given the name of the character, or nothing. A reply ended
 * with neither message nor error is ready only where it brought something (`fresh`: its pictures).
 */
function said(event: ServerEvent): ((name: string | undefined) => string) | null {
  if (event.type === "reply_ended") {
    if (event.error) return () => wording("notify-failed");
    return event.message || event.fresh ? () => wording("notify-ready") : null;
  }
  if (event.type === "tool_asks" && event.ask) return (name) => (name ? wording("notify-asks", { name }) : wording("notify-asks-unnamed"));
  return null;
}

/** Has the system say what `event` tells, where it is one of the three and the user is elsewhere with the switch on. */
export async function notifyHeard(event: ServerEvent): Promise<void> {
  const words = said(event);
  if (!words || !("message_id" in event) || !appWindow() || document.hasFocus()) return;
  try {
    if (!(await getSettings()).notifications) return;
  } catch {
    return; // settings not read: nothing is said rather than against a switch turned off
  }
  // The chat's name as its tab says it; a chat that cannot be read is told under the app's.
  const chat = await getChat(event.chat_id).catch(() => null);
  const message = chat?.messages.find((one) => one.id === event.message_id);
  const first = chat ? firstJoined(chat.characters)?.name : undefined;
  const title = chat ? chatName({ names: first ? [first] : [], title: chat.chat.title }) : wording("app-name");
  const name = chat ? speakerOf(chat.characters, message?.speaker_id)?.name : undefined;
  // A refusal of the desktop app's is not the user's to act on; the reply is in the chat all the same.
  await desktop("notify", { title, body: words(name) }).catch(() => {});
}
