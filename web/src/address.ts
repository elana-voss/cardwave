// The app's addresses (`#/chats/12`, `#/settings/advanced`), read in one place: what an address is under, as the
// rail calls it, and its parts after that (`addressOf`); a part that is a number (`numberOf`); the chat or the
// coding task an address shows (`chatOf`, `taskOf`). main.ts's `screen` makes the screen of an address by them and
// names every address; chat/activity.ts tells the chat in view by `chatOf`.

/** The sections the rail calls by their own name; any other address is under "chats". */
const SECTIONS = new Set(["library", "settings", "account", "setup", "knowledge", "generator", "interview"]);

/** An address's parts: `#/chats/12/tasks/3` is under "chats", its `section` "chats", `id` "12", `part` "tasks", `of` "3". */
export interface Address {
  /** What it is under, as the rail calls it. */
  current: string;
  /** The first part as written, or none (`#/`). */
  section: string | undefined;
  id: string | undefined;
  part: string | undefined;
  of: string | undefined;
}

/** Splits an address into its parts. */
export function addressOf(address: string): Address {
  const [, section, id, part, of] = address.split("/");
  return { current: section !== undefined && SECTIONS.has(section) ? section : "chats", section, id, part, of };
}

/** A part that is all digits, as a number; else null. */
export function numberOf(text: string | undefined): number | null {
  return text && /^\d+$/.test(text) ? Number(text) : null;
}

/** The coding task an address shows, `#/chats/12/tasks/3`, with its chat; else null. */
export function taskOf(address: string): { chat: number; task: number } | null {
  const { section, id, part, of } = addressOf(address);
  const [chat, task] = [numberOf(id), numberOf(of)];
  return section === "chats" && chat !== null && part === "tasks" && task !== null ? { chat, task } : null;
}

/** The chat an address shows: `#/chats/12`, with a part after the number too, but not its coding task's; else null. */
export function chatOf(address: string): number | null {
  const { section, id } = addressOf(address);
  return section === "chats" && taskOf(address) === null ? numberOf(id) : null;
}
