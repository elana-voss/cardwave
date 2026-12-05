// The dialog "Picture": one picture as large as the window lets it be, with Save in its foot; a chat's picture
// (chat/pictures.ts) and a picture of a character's chats (card/chat-pictures.ts, whose foot holds more) open in it; `savePicture` saves it under the server's name.
import { pictureUrl } from "./api/client";
import { dialog } from "./dialogs";
import { el } from "./dom";
import { wording } from "./language/language";
import { saveFrom } from "./storage";

/** Has the browser save the picture of message `id` under the name the server gives it (`picture-<id>.<ending of its type>`). */
export function savePicture(id: number): void {
  saveFrom(pictureUrl(id));
}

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
