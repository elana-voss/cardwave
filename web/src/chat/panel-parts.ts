// What the chat's side panel (panel.ts) and its parts Used and Memorized (used-groups.ts) share: what the panel asks
// of its chat (`PanelActions`) and shows (`PanelShown`), a part (`Part`, `part`, `heading`), the × of a line
// (`removeButton`), how lore is told apart (`from`, `keyOf`), the newest reply, and `draw`, which draws a part anew
// only when what it shows changed, keeping the focus.
import type { ChatCharacter } from "../api/generated/ChatCharacter";
import type { ChatView } from "../api/generated/ChatView";
import type { Lore } from "../api/generated/Lore";
import type { Lorebook } from "../api/generated/Lorebook";
import type { LoreSource } from "../api/generated/LoreSource";
import type { Persona } from "../api/generated/Persona";
import type { PromptChoice } from "../api/generated/PromptChoice";
import type { ChatReply } from "../api/generated/ChatReply";
import type { ChatTalk } from "../api/generated/ChatTalk";
import type { ChangePersonality } from "../api/generated/ChangePersonality";
import type { Personality } from "../api/generated/Personality";
import type { PromptName } from "../api/generated/PromptName";
import { el, lineButton } from "../dom";
import { wording } from "../language/language";

/** A lorebook or one of its entries, as its card or its lorebook of the library names it. */
export type LoreRef = LoreSource & Pick<Lore, "reference" | "name">;

/** What the panel asks of its chat. Each answers whether it was done. */
export interface PanelActions {
  /** Closes the panel, where it lies over the chat. */
  close(): void;
  /** Opens "Add a character", whose pick joins the chat. */
  addCharacter(): void;
  /** Takes a character that has written nothing out of the chat again. */
  removeCharacter(character: ChatCharacter): Promise<boolean>;
  /** Moves a character to another place in the chat's speaking order, 0 being the first. */
  moveCharacter(character: ChatCharacter, place: number): Promise<boolean>;
  /** Makes the user this persona in the chat, or nobody in particular. */
  choosePersona(persona: Persona | null): Promise<boolean>;
  /** Has the chat go by a prompt of its own, by Default, or by its card's. */
  choosePrompt(choice: PromptChoice): Promise<boolean>;
  /** Sets the chat's reply length and Code mode. */
  setReply(reply: ChatReply): Promise<boolean>;
  /** Sets the pause between the characters' own replies and how many they write in a row. */
  setTalk(talk: ChatTalk): Promise<boolean>;
  /** Adds a persona and makes the user it in the chat. */
  addPersona(name: string, description: string): Promise<boolean>;
  /** Leaves a lorebook or one of its entries out of the chat, or takes it back in. */
  setLore(lore: LoreRef, on: boolean): Promise<boolean>;
  /** Takes a lorebook of the library along in the chat. */
  addLorebook(lorebook: Lorebook): Promise<boolean>;
  /** Lets a lorebook of the library go from the chat. */
  removeLorebook(lorebookId: number): Promise<boolean>;
  /** Changes the personality of the chat's first character. */
  changePersonality(change: ChangePersonality): Promise<boolean>;
}

/** What the panel shows: the chat as it is now, with what it can be given. */
export interface PanelShown {
  view: ChatView;
  personas: Persona[];
  library: Lorebook[];
  /** The account's prompts, Default first, and the prompt given to the first character's card (`null`: Default). */
  prompts: PromptName[];
  cardPrompt: number | null;
  /** The character's personality, where its mode is personal. */
  personality: Personality | null;
  /** A chat in the Trash is only read. */
  locked: boolean;
  /** The characters keep replying by themselves (talk.ts): only then are their pause and count shown. */
  talking: boolean;
  /** The reply chosen with a click, whose "Used in this reply" shows in place of the newest's. */
  chosen: number | null;
}

/** A part of the panel: its node, and how it draws what the panel shows. */
export interface Part {
  node: HTMLElement;
  show(shown: PanelShown): void;
}

/** Where lore is from, in a word, to tell two apart. */
export const from = (lore: LoreSource) => ("card_id" in lore ? `card ${lore.card_id}` : `lorebook ${lore.lorebook_id}`);
/** What the control of a lorebook or an entry is known by, to be found again when its part is drawn anew. */
export const keyOf = (lore: LoreRef) => `${from(lore)} ${lore.reference}`;

/** A part of the panel's node. */
export const part = (...children: HTMLElement[]) => el("div", { className: "panel-part flex f-col g-6" }, ...children);
/** A part's heading; the label of its field where `htmlFor` names one. */
export const heading = (text: string, htmlFor?: string) => {
  const className = "panel-label fs-small semi m0";
  return htmlFor ? el("label", { className, htmlFor }, text) : el("h2", { className }, text);
};
/** The × that takes something out of the chat. */
export const removeButton = (label: string, action: () => void) => lineButton(label, wording("panel-remove-from-this-chat"), "close", action);
/** The newest reply in view. */
export const lastReply = (view: ChatView) => view.messages.filter((message) => message.role === "assistant").at(-1);

/** What each part was last drawn from: a part is drawn anew only when that changed. */
const drawn = new WeakMap<HTMLElement, string>();
/** Draws a part unless it shows `from` already. A control of it that had the focus has it afterwards. */
export function draw(where: HTMLElement, from: unknown, rows: () => HTMLElement[]): void {
  const now = JSON.stringify(from);
  if (drawn.get(where) === now) return;
  drawn.set(where, now);
  const held = where.contains(document.activeElement) ? (document.activeElement as HTMLElement).dataset.key : undefined;
  where.replaceChildren(...rows());
  if (held !== undefined) [...where.querySelectorAll<HTMLElement>("[data-key]")].find((control) => control.dataset.key === held)?.focus();
}
