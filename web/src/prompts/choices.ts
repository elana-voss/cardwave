// The choices of the field "Prompt" on a card's page and in a chat's side panel, pure: a choice's value is
// "default" for Default (ID null), "card" for the chat going by its card's prompt, "open" for the card page's line
// that opens the given prompt (boards CardPreset, ChatPreset: a rule over it, and over the chat's other prompts), else the prompt's ID.
// Traps: the server's names (`promptNames`) have Default first; the chat names its card's prompt first and offers Default after it
// where Default is not the card's (a chat's choice is its card's, Default or a prompt: `chatValue`); the chat's
// own choice is offered again where it is the card's, as the chat keeps it when the card's changes.
import type { PromptChoice } from "../api/generated/PromptChoice";
import type { PromptName } from "../api/generated/PromptName";
import type { Choice } from "../dom";
import { promptName } from "./prompt-actions";
import { wording } from "../language/language";

/** A prompt's value in the field. */
export const promptValue = (id: number | null) => (id === null ? "default" : String(id));

/** Each prompt as a choice, in the list's order. */
const each = (prompts: PromptName[]): Choice[] => prompts.map((one) => ({ value: promptValue(one.id), label: promptName(one) }));

/** The card page's choices: Default, then each prompt; under a rule "Open “[name]”" (value "open") for the `given` one, not for Default. */
export function cardChoices(prompts: PromptName[], given: number | null): Choice[] {
  const one = given === null ? undefined : prompts.find((prompt) => prompt.id === given);
  const open: Choice[] = one ? [{ value: "open", label: wording("prompt-open", { name: promptName(one) }), apart: true }] : [];
  return [...each(prompts), ...open];
}

/**
 * The chat's choices: its card's prompt first ("[name] (the card's)"; `card` undefined: a chat of several
 * characters, "Each character's own"), then Default where it is not the card's, then each other prompt; the one
 * `chosen` (`chatValue`) also where it is the card's.
 */
export function chatChoices(prompts: PromptName[], card: number | null | undefined, chosen = "card"): Choice[] {
  const cards = prompts.find((one) => card !== undefined && one.id === card);
  const first =
    card === undefined ? wording("panel-prompt-each-own") : card === null || !cards ? wording("panel-prompt-default-cards") : wording("panel-prompt-cards", { name: cards.name });
  const rest = prompts.filter((one) => promptValue(one.id) === chosen || (one.id === null ? card !== null : one.id !== card));
  return [{ value: "card", label: first }, ...each(rest).map((choice, at) => (at === 0 ? { ...choice, apart: true } : choice))];
}

/** The chat's choice as the field's value. */
export const chatValue = (chosen: PromptChoice) => (chosen.kind === "preset" ? String(chosen.id) : chosen.kind);

/** The chat's choice of the field's value (`chatValue`). */
export const chatChoice = (value: string): PromptChoice =>
  value === "card" || value === "default" ? { kind: value } : { kind: "preset", id: Number(value) };

/** Whether the field shows: with a prompt besides Default, or a choice made (`chose`: a chat's other than its card's, a card's other than Default). */
export const promptShown = (prompts: PromptName[], chose: boolean) => prompts.length > 1 || chose;
