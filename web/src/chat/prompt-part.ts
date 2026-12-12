// The chat side panel's part "Prompt" (board ChatPreset): which prompt the chat goes by, its card's first
// ("[name] (the card's)"; in a chat of several characters "Each character's own"), then each other prompt.
// Shown once the account has a prompt besides Default or the chat chose one; a chat without a character has none.
// Traps: Default is offered after the card's where it is not the card's, and sent as its own kind (`chatChoice`); the
// chat's own choice is offered also where it is the card's, else the field would show none.
import { el, selectField } from "../dom";
import { setOff } from "../off";
import { chatChoice, chatChoices, chatValue, promptShown } from "../prompts/choices";
import { wording } from "../language/language";
import { heading, part, type PanelActions, type Part } from "./panel-parts";

export function promptPart(actions: PanelActions): Part {
  let chosen = "card";
  const prompt = selectField([], chosen, (picked) => {
    prompt.value = chosen;
    void actions.choosePrompt(chatChoice(picked));
  }, { id: "chat-prompt" });
  const node = part(heading(wording("page-prompt"), prompt.field.id), el("p", { className: "meta m0" }, wording("panel-prompt-about")), prompt.node);
  return {
    node,
    show({ view, prompts, cardPrompt, locked }) {
      node.hidden = view.characters.length === 0 || !promptShown(prompts, view.chat.prompt.kind !== "card");
      chosen = chatValue(view.chat.prompt);
      prompt.offer(chatChoices(prompts, view.characters.length > 1 ? undefined : cardPrompt, chosen));
      prompt.value = chosen;
      setOff(prompt.field, locked ? wording("panel-in-trash-locked") : null);
    },
  };
}
