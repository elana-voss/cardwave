// The pictures a model drew in a character's chats (boards "Card page · pictures of its chats", "Card page · a
// picture full screen"): `picturesPart`, the part "Pictures from chats" of the card's box, one row of the newest, as
// many as fit; its chevron opens the dialog of all of them, with a filter by chat; a picture opens in the dialog
// "Picture", whose arrows go through what it was opened from (`openPicture`).
//
// Traps: the row and the grid draw small copies, "Picture" and Save take the whole file. The dialog of all stays open,
// unseen (`covered`), under a picture opened from it: it holds its filter, and comes back scrolled to the picture last
// shown. What the row holds is known once it is laid out. tabs.ts stops a click for a new tab on the document, so the
// link to the chat is heard on the window, first.
import { pictureUrl, smallPictureUrl } from "../api/client";
import type { ChatPicture } from "../api/generated/ChatPicture";
import { chatTitle } from "../chat-title";
import { dialog } from "../dialogs";
import { el, selectField, type Choice } from "../dom";
import { ago, count, moment } from "../format";
import { icon, type IconName } from "../icons";
import { wording } from "../language/language";
import { setOff } from "../off";
import { pictureDialog, savePicture } from "../picture-dialog";
import { showMessage } from "../reveal";
import { fitText } from "../text-fit";

/** A row's picture is at least this wide, and this far from the next, in pixels (`.box-pics`). */
const LEAST = 88;
const APART = 8;

/** How many whole pictures a row `width` pixels wide holds. */
export const fitting = (width: number) => Math.max(1, Math.floor((width + APART) / (LEAST + APART)));

/** What the filter offers: all chats, then each chat of the `pictures`, the newest first, with how many it has. */
export function chatChoices(pictures: ChatPicture[]): Choice[] {
  const chats = new Map<number, ChatPicture[]>();
  for (const one of pictures) chats.set(one.chat_id, [...(chats.get(one.chat_id) ?? []), one]);
  return [
    { value: "", label: wording("card-pictures-all-chats") },
    ...[...chats].map(([id, its]): Choice => ({ value: String(id), label: chatTitle(its[0].chat_title), sub: count(its.length) })),
  ];
}

/** The pictures of the chat the filter has picked (`chatChoices`' value). */
export const ofChat = (pictures: ChatPicture[], chat: string) => (chat ? pictures.filter((one) => String(one.chat_id) === chat) : pictures);

/** When a picture was made, as the list of chats says it, its moment while pointed at. */
const when = (picture: ChatPicture, className: string) =>
  el("span", { className, title: moment(picture.created_at) }, wording("card-box-chat-ago", { ago: ago(picture.created_at) }));

const named = (picture: ChatPicture) => wording("card-pictures-picture-from", { chat: chatTitle(picture.chat_title), when: ago(picture.created_at) });

/** A picture's button in the row or the grid, its small copy in it, then `more`. */
function tile(picture: ChatPicture, className: string, open: () => void, ...more: HTMLElement[]): HTMLButtonElement {
  const small = el("img", { loading: "lazy", src: smallPictureUrl(picture.message_id, picture.created_at), alt: "" });
  return el("button", { type: "button", className, ariaLabel: named(picture), onclick: open }, small, ...more);
}

/** The part "Pictures from chats" of the card's box; none where its chats have no pictures. Its dialogs open over `home`. */
export function picturesPart(home: HTMLElement, pictures: ChatPicture[]): HTMLElement | null {
  if (!pictures.length) return null;
  const title = el("h2", null, wording("card-pictures"));
  title.dataset.part = "pictures";
  const label = wording("card-pictures-show-all");
  const all = el("button", { type: "button", className: "btn btn-quiet btn-icon btn-sm", hidden: true, ariaLabel: label, title: label, onclick: () => openAll(home, pictures) }, icon("down", 16));
  const row = el("div", { className: "box-pics" });
  new ResizeObserver(() => {
    if (!row.clientWidth) return;
    const room = Math.min(fitting(row.clientWidth), pictures.length);
    all.hidden = room === pictures.length;
    // Those that stay are left as they are, so that one keeps its focus.
    while (row.childElementCount > room) row.lastElementChild!.remove();
    for (let at = row.childElementCount; at < room; at++) row.append(tile(pictures[at], "box-pic", () => openPicture(home, pictures, at)));
  }).observe(row);
  return el("div", { className: "part" }, el("div", { className: "bhead" }, title, all), row);
}

/** The dialog "Pictures from chats": every picture, or those of the chat picked in the filter, which shows from two chats. */
function openAll(home: HTMLElement, pictures: ChatPicture[]): void {
  const grid = el("div", { className: "thumbs chat-pics" });
  const draw = (chat: string) => {
    const shown = ofChat(pictures, chat);
    const open = (at: number) => {
      box.classList.add("covered");
      openPicture(home, shown, at, {
        left: () => box.close(),
        closed: (last) => {
          box.classList.remove("covered");
          const back = grid.children[last] as HTMLElement | undefined;
          back?.scrollIntoView({ block: "nearest" });
          back?.focus();
        },
      });
    };
    grid.replaceChildren(
      ...shown.map((one, at) => tile(one, "thumb", () => open(at), fitText(el("span", { className: "meta cap" }, fitText(el("span", { className: "cap-t" }, chatTitle(one.chat_title)), { lines: 1 }), when(one, "cap-w")), { breaks: "keep" }))),
    );
  };
  const choices = chatChoices(pictures);
  // "All chats" and two chats.
  const filter = choices.length > 2 ? selectField(choices, "", draw, { ariaLabel: wording("page-chat") }).node : null;
  filter?.classList.add("pics-filter");
  const box = dialog(home, wording("card-pictures"), filter, grid);
  box.classList.add("earlier-dialog");
  draw("");
}

/** What the dialog a picture was opened from does as its chat is opened (`left`), and as the picture is closed, the one last shown (`closed`). */
interface From {
  left(): void;
  closed(last: number): void;
}

/** The dialog "Picture" on the picture `at`, with where it is from and the arrows through `pictures`. */
export function openPicture(home: HTMLElement, pictures: ChatPicture[], at: number, from?: From): HTMLDialogElement {
  const shown = el("img");
  const place = fitText(el("span", { className: "pic-from" }), { breaks: "keep" });
  const of = el("span", { className: "meta" });
  const arrow = (label: string, shape: IconName, by: number) =>
    el("button", { type: "button", className: "btn btn-quiet btn-icon", ariaLabel: label, title: label, onclick: () => go(by) }, icon(shape));
  const newer = arrow(wording("card-pictures-newer"), "left", -1);
  const older = arrow(wording("card-pictures-older"), "right", 1);
  const save = () => void savePicture(pictures[at].message_id);
  const steps = pictures.length > 1 ? [el("span", { className: "pic-step" }, newer, of, older)] : [];
  const box = pictureDialog(home, shown, save, place);
  const foot = box.querySelector(".dfoot")!;
  foot.classList.add("pic-foot");
  foot.append(el("span", { className: "pic-do" }, ...steps, foot.lastElementChild as HTMLElement));

  const leave = (event: MouseEvent) => {
    const link = event.target instanceof Element ? event.target.closest("a") : null;
    if (!link || !place.contains(link) || (event.type === "auxclick" && event.button !== 1)) return;
    box.close();
    from?.left();
    showMessage(`#/chats/${pictures[at].chat_id}`, pictures[at].open_at);
  };
  const gone = new AbortController();
  for (const click of ["click", "auxclick"] as const) window.addEventListener(click, leave, { capture: true, signal: gone.signal });
  const draw = () => {
    const picture = pictures[at];
    shown.src = pictureUrl(picture.message_id);
    shown.alt = named(picture);
    const link = el("a", { href: `#/chats/${picture.chat_id}` }, chatTitle(picture.chat_title));
    const [before, after] = wording("card-pictures-from", { chat: "\n" }).split("\n");
    place.replaceChildren(fitText(el("span", { className: "pic-chat" }, before, link, after), { lines: 1 }), when(picture, "meta"));
    of.textContent = wording("card-picture-of", { at: count(at + 1), count: count(pictures.length) });
    setOff(newer, at > 0 ? null : wording("off-first-one"));
    setOff(older, at < pictures.length - 1 ? null : wording("off-last-one"));
  };
  const go = (by: number) => {
    if (!pictures[at + by]) return;
    at += by;
    draw();
  };
  box.addEventListener("keydown", (event) => {
    if (event.ctrlKey || event.altKey || event.metaKey || event.shiftKey) return;
    const by = { ArrowLeft: -1, ArrowRight: 1 }[event.key];
    if (!by) return;
    event.preventDefault();
    go(by);
  });
  box.addEventListener("close", () => {
    gone.abort();
    from?.closed(at);
  });
  draw();
  return box;
}
