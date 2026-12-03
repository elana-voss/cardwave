// The dialog "Picture": one picture as large as the window lets it be, with Save in its foot; a chat's picture
// (chat/pictures.ts) and a picture of a character's chats (card/chat-pictures.ts, whose foot holds more) open in it; `savePicture` names the saved file by the picture's type.
import { pictureType, pictureUrl } from "./api/client";
import { dialog } from "./dialogs";
import { el } from "./dom";
import { wording } from "./language/language";
import { saveFrom } from "./storage";

/** The ending of a file by the type of the picture it holds. */
const ENDINGS: Record<string, string> = { "image/png": "png", "image/jpeg": "jpg", "image/webp": "webp", "image/gif": "gif" };

/** Has the browser save the picture of message `id` under a name that ends as its type does; where the type cannot be read, under the server's name. */
export async function savePicture(id: number): Promise<void> {
  const type = await pictureType(id).catch(() => "");
  const ending = ENDINGS[type.split(";")[0].trim().toLowerCase()];
  saveFrom(pictureUrl(id), ending ? `picture-${id}.${ending}` : "");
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
