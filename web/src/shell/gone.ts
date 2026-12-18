// Is the page at an address gone, for the back and forward arrows to skip it (tabs.ts `gone`): a chat or a card the
// server answers 404 for, or answers with `trashed` set (the Trash's items are still read), and a prompt it answers
// 404 for (a deleted prompt is not read). Any other answer or failure, and every other page, counts as there.
import { ApiError, getCard, getChat, getPrompt } from "../api/client";
import { addressOf, chatOf, numberOf } from "../address";

export async function pageGone(address: string): Promise<boolean> {
  const chat = chatOf(address);
  const { current, id, part } = addressOf(address);
  const card = current === "library" ? numberOf(id) : null;
  const prompt = current === "library" && id === "prompts" ? numberOf(part) : null;
  if (chat === null && card === null && prompt === null) return false;
  try {
    if (prompt !== null) return (await getPrompt(prompt), false);
    return chat !== null ? (await getChat(chat)).chat.trashed : (await getCard(card!)).card.trashed;
  } catch (error) {
    return error instanceof ApiError && error.status === 404;
  }
}
