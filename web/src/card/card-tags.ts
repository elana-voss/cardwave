// A card's tags as a list written where it stands: each tag is a plain line box (in-place.ts plainBox) saved on
// leaving it, a small x (shown on hover and focus) removes it, "+ Add tag" at the end adds one. Traps: a tag is found
// in the card by its words, not its place, as a save in between may have moved it; a tag emptied is removed, a
// duplicate (any case) is not added, a typed comma ends the tag (words pasted with commas become several), and
// Backspace in an empty tag removes it, so the keyboard needs no x. A card read anew updates the list in place
// (`update`, `showAnew` of card-parts.ts): each chip is kept by its tag's words, so one in use stays; a chip begun is kept by its first word.
// More than six tags: five shown, the rest behind "+N more" (`.tag-more`, before "Add tag"), which expands and collapses them;
// "Add tag" expands them, and a tag in use is never hidden. Trap: a tag added goes before `.tag-more`, not before "Add tag".
import { el } from "../dom";
import { setText } from "../text-fit";
import { icon } from "../icons";
import { wording } from "../language/language";
import { plainBox } from "../in-place";
import { save, type Card } from "./card-page";
import { showAnew, type Chips } from "./card-parts";

/** The tags in `text`, told apart by commas, empty ones left out. */
const words = (text: string) => text.split(",").map((tag) => tag.trim()).filter((tag) => tag !== "");
/** How many tags show before "+N more"; one more than this shows whole, as "+1 more" would hide nothing worth it. */
const SHOWN_TAGS = 5;
const has = (list: string[], tag: string) => list.some((other) => other.toLowerCase() === tag.toLowerCase());

/** A card's tags as a list, and what shows the card's tags in it anew. */
export interface TagList {
  node: HTMLElement;
  update(tags: string[]): void;
}

/** `tags` as a list in a div of `className`, written in the card `c`. */
export function tagList(c: Card, tags: string[], className: string): TagList {
  const list = el("div", { className: `tag-list ${className}` });
  const add = el("button", { type: "button", className: "textbtn tag-add" }, icon("plus", 16), wording("character-add-tag"));
  /** Saves the card's tags as `change` makes them from those it has now. */
  const store = (change: (all: string[]) => string[]) => void save(c, (card) => (card.tags = change(card.tags)));
  /** The chips by their tag; a chip in use whose tag went elsewhere is left until it is left. */
  const chips: Chips = new Map();
  const { more, limit, expand } = moreButton(list);

  /** One tag: `tag` as saved, or null for one not begun. */
  const item = (from: string | null): HTMLElement => {
    let tag = from;
    let gone = false;
    const node = el("span", { className: "tag-item" });
    const box = plainBox({
      label: wording("character-tag"),
      value: () => tag ?? "",
      line: true,
      fit: true,
      commit: (text) => {
        if (gone) return;
        const typed = words(text);
        // A duplicate leaves the tag as it was.
        if (!typed.length && tag === null) return;
        if (typed.length && typed.every((word, at) => has(c.edit.tags.filter((other) => other !== tag), word) || typed.indexOf(word) !== at)) {
          setText(box.field, tag ?? "");
          box.redraw();
          return;
        }
        // The chip is its first new word now, which the card read anew finds it by.
        const first = typed.find((word) => !has(c.edit.tags.filter((other) => other !== tag), word));
        if (tag !== null) chips.delete(tag);
        const was = tag;
        if (first !== undefined) {
          tag = first;
          chips.set(first, chip);
          x.ariaLabel = wording("character-remove-tag", { tag: first });
        } else {
          // Emptied, the tag goes.
          gone = true;
          node.remove();
        }
        store((all) => {
          const at = was === null ? all.length : all.indexOf(was);
          if (at < 0) return all;
          const rest = all.filter((_, place) => place !== at);
          const fresh = typed.filter((word, place) => typed.indexOf(word) === place && !has(rest, word));
          return [...rest.slice(0, at), ...fresh, ...rest.slice(at)];
        });
      },
    });
    const remove = (focusAfter: boolean) => {
      gone = true;
      if (tag !== null) chips.delete(tag);
      const before = node.previousElementSibling?.querySelector<HTMLElement>("textarea") ?? add;
      node.remove();
      if (focusAfter) before.focus();
      if (tag !== null) store((all) => all.filter((other) => other !== tag));
    };
    const kept = box.field.onkeydown;
    box.field.onkeydown = (event) => {
      if (event.key === ",") {
        event.preventDefault();
        box.field.blur();
      } else if (event.key === "Backspace" && box.field.value === "") {
        event.preventDefault();
        remove(true);
      } else kept?.call(box.field, event);
    };
    // A tag begun and left empty goes away; one written stays until the page is drawn anew.
    if (tag === null) box.field.addEventListener("blur", () => !gone && !box.field.value.trim() && queueMicrotask(() => ((gone = true), node.remove())));
    const x = el("button", { type: "button", className: "tag-x", ariaLabel: wording("character-remove-tag", { tag: tag ?? "" }), onclick: () => remove(true) }, icon("close", 12));
    node.append(box.node, x);
    const chip = { node, redraw: box.redraw };
    if (tag !== null) chips.set(tag, chip);
    return node;
  };

  add.onclick = () => {
    const fresh = item(null);
    more.before(fresh);
    expand();
    fresh.querySelector("textarea")?.focus();
  };
  list.append(...tags.map(item), more, add);
  limit();
  // A tag removed or come anew moves the cut.
  new MutationObserver(limit).observe(list, { childList: true });
  const update = (fresh: string[]) => showAnew(list, more, chips, fresh, item);
  return { node: list, update };
}

/** The button "+N more" / "Show fewer" of the tag list `list`; `limit` hides the tags past the fifth unless expanded and words the button as they are now, `expand` shows them all. */
function moreButton(list: HTMLElement): { more: HTMLButtonElement; limit: () => void; expand: () => void } {
  const more = el("button", { type: "button", className: "textbtn tag-more" });
  let expanded = false;
  const limit = () => {
    const items = [...list.querySelectorAll<HTMLElement>(":scope > .tag-item")];
    const cut = !expanded && items.length > SHOWN_TAGS + 1;
    items.forEach((node, at) => (node.hidden = cut && at >= SHOWN_TAGS && !node.contains(document.activeElement)));
    more.hidden = items.length <= SHOWN_TAGS + 1;
    more.ariaExpanded = String(expanded);
    more.textContent = expanded ? wording("panel-show-fewer") : wording("character-tags-more", { count: items.length - SHOWN_TAGS });
  };
  more.onclick = () => {
    expanded = !expanded;
    limit();
  };
  return {
    more,
    limit,
    expand: () => {
      expanded = true;
      limit();
    },
  };
}
