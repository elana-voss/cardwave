// The dialog "Picture": one picture as large as the window lets it be, with Save in its foot; a chat's picture
// (chat/pictures.ts) and a picture of a character's chats (card/chat-pictures.ts, whose foot holds more) open in it.
import { dialog } from "./dialogs";
import { el } from "./dom";
import { wording } from "./language/language";

/** The dialog "Picture" over `home`, showing `shown`, its foot holding `before` and then Save, which does `save`. */
export function pictureDialog(home: HTMLElement, shown: HTMLImageElement, save: () => void, ...before: HTMLElement[]): HTMLDialogElement {
  const box = dialog(
    home,
    wording("label-profile-picture"),
    el("div", { className: "picture-whole" }, shown),
    el("div", { className: "dfoot" }, ...before, el("button", { type: "button", className: "btn btn-primary", onclick: save }, wording("common-save"))),
  );
  box.classList.add("picture-dialog");
  return box;
}
