// A card's texts as its page shows them, each written where it stands (`textBlock` of card-block.ts): First message
// with its greetings one at a time (`firstMessage`), and the texts under it in the card page's order (`reading`):
// Description to Closing instructions, the notes some messages back, the group chat greetings, Creator notes,
// the name in the chat (one line) and Talkativeness. The card's page (views/character.ts) and the chat's split view (chat/split.ts) draw them from a
// card's state (card-page.ts); `begin` starts a chat with the character in view. Each text is given its place
// (`place` of card-tools.ts), by which the whole card's AI tools have its change wait. Trap: a text reads, saves,
// translates from and sets modes of the part it was drawn for by its block (`partOf` of card-tools.ts), never by
// its index alone, as a card read anew while the page waits to be drawn anew (card-page.ts `show`) may have its
// parts in other places.
import type { DepthText } from "../api/generated/DepthText";
import type { EditCharacter } from "../api/generated/EditCharacter";
import type { EditText } from "../api/generated/EditText";
import { readBlock, redrawsWith, textBlock, type Source } from "./card-block";
import { firstName } from "./card-languages";
import { modeTagOf } from "./card-modes";
import { partOf, place, standing } from "./card-tools";
import { after, inMode, person, save, show, SHOWN, textKinds, type Card, type Kind } from "./card-page";
import { announce, el } from "../dom";
import { plainBox } from "../in-place";
import { icon, type IconName } from "../icons";
import { beginChat } from "../library/library-actions";
import { groupGreetingName, noteName, textName, usedIn } from "./modes";
import { wording } from "../language/language";
import { fitText } from "../text-fit";

/** What a new card shows before "More texts", after First message. */
const FIRST: readonly Kind[] = ["description", "personality", "scenario"];

/** A talkativeness, from 0 to 1, as the whole percentage it shows. */
const percent = (talkativeness: number) => Math.round(talkativeness * 100);

/** Starts a chat with the character in view, opening with its greeting `greeting`. */
export const begin = (c: Card, greeting: number) =>
  c.attempt(async () => {
    await c.queue;
    const character = c.detail?.characters[SHOWN];
    if (c.detail && character) await beginChat([{ version_id: c.detail.card.version_id, character: character.id }], greeting);
  });

/** First message's head: the arrows through the greetings, which of them is in view, and "+" for one more; neither while no greeting has words. */
function flipper(c: Card, one: EditCharacter, at: number, count: number): HTMLElement {
  const flip = (by: number) =>
    after(c, () => {
      // After the last greeting comes the first again.
      c.greetingAt = (at + by + count) % count;
      c.render(by < 0 ? wording("card-texts-previous-greeting") : wording("card-texts-next-greeting"));
    });
  const step = (by: number, label: string, shape: IconName) =>
    el("button", { type: "button", className: "btn btn-quiet btn-icon btn-sm", ariaLabel: label, title: label, onclick: () => void flip(by) }, icon(shape, 16));
  const add = () =>
    after(c, () => {
      c.adding = true;
      c.greetingAt = one.greetings.length;
      c.render();
    });
  const written = one.greetings.some((greeting) => greeting.text.trim());
  return el(
    "div",
    { className: "flex ai-c g-2 ml-8" },
    ...(count > 1 ? [step(-1, wording("card-texts-previous-greeting"), "left"), el("span", { className: "meta count" }, wording("card-texts-greeting-at", { at: at + 1, count })), step(1, wording("card-texts-next-greeting"), "right")] : written ? [el("span", { className: "meta count" }, "1 / 1")] : []),
    !c.adding && written && el("button", { type: "button", className: "btn btn-quiet btn-icon btn-sm", ariaLabel: wording("card-texts-add-greeting"), title: wording("card-texts-add-greeting"), onclick: () => void add() }, icon("plus", 16)),
  );
}

/** First message: its greetings one at a time, "+" for one more, and, with `start`, the button that starts a chat with it (not in the split view, where the chat stands beside it). */
export function firstMessage(c: Card, one: EditCharacter, start = true): HTMLElement {
  const count = one.greetings.length + (c.adding ? 1 : 0);
  c.greetingAt = Math.min(c.greetingAt, Math.max(0, count - 1));
  const at = c.greetingAt;
  const greeting = one.greetings[at] as EditText | undefined;
  const drawn = greeting?.reference ?? null;
  const remove = () =>
    save(c, (card) => {
      const list = card.characters[SHOWN].greetings;
      const own = partOf(list, drawn, at);
      if (own) list.splice(list.indexOf(own), 1);
    }).then(() =>
      after(c, () => {
        announce(wording("card-texts-greeting-deleted-earlier-versions"));
        c.render(wording("card-texts-add-greeting"));
      }),
    );
  const canStart = start && c.id !== null && !!greeting?.text.trim() && !!c.detail?.characters[SHOWN];
  return textBlock(c.page, {
    label: wording("card-texts-first-message"),
    what: wording("card-texts-the-first-message"),
    empty: wording("card-texts-first-message-empty"),
    read: () => partOf(person(c)?.greetings, drawn, at)?.text ?? "",
    reference: () => partOf(person(c)?.greetings, drawn, at)?.reference ?? null,
    source: sourceOf(c, (first) => first.greetings[standing(person(c)?.greetings, drawn, at)]?.text),
    at: greeting ? place("greetings", at, drawn) : undefined,
    write: (card, text) => {
      const list = card.characters[SHOWN].greetings;
      // One taken away elsewhere meanwhile is a new one. A box drawn without a greeting writes into the one its
      // first save made (the card read back has it at `at`, while the page waits to be drawn anew), else pushes.
      const made = greeting ? undefined : person(c)?.greetings[at]?.reference;
      const own = greeting ? partOf(list, drawn, at) : made ? partOf(list, made, at) : undefined;
      if (own) own.text = text;
      else if (text) list.push({ reference: null, text });
      if (!greeting) c.adding = false;
    },
    greeting: true,
    // "New chat" is ready at the first letter, not only once leaving saves it.
    input: (text) => {
      const typed = !!text.trim();
      if (typed === c.typed) return;
      c.typed = typed;
      c.update(false);
    },
    head: [flipper(c, one, at, count)],
    tools: count > 1 && greeting ? [el("button", { type: "button", className: "btn btn-quiet btn-icon btn-sm", ariaLabel: wording("card-texts-delete-this-greeting"), title: wording("card-texts-delete-this-greeting"), onclick: () => void remove() }, icon("trash", 16))] : [],
    under: canStart && el("div", null, el("button", { type: "button", className: "btn btn-quiet btn-sm", onclick: () => begin(c, at) }, wording("card-texts-start-with-this-greeting"))),
    begun: c.adding && !greeting,
    // A greeting added is one of the others now.
    saved: () => {
      c.typed = null;
      void after(c, () => show(c));
    },
  });
}

/**
 * What "Translate from …" of a text translates while another language than the card's first is in view: `pick`'s
 * text of the first language's character, where it has words; a part's, the one at the place the part drawn
 * stands now (`standing`), as a card's languages stand for each other by their order.
 */
function sourceOf(c: Card, pick: (first: EditCharacter) => string | undefined): () => Source | null {
  return () => {
    const into = c.edit.languages?.find((one) => one.code === c.language)?.name;
    const first = c.original?.characters[SHOWN];
    const text = first && pick(first);
    return into && text?.trim() ? { from: firstName(c, true), text, into } : null;
  };
}

/**
 * The card's texts of `kind` used in the mode in view: mostly one; several where it has a block for each part. A
 * kind without one in view has an empty text to write, used in this mode where texts of it are in others; a note
 * at a depth (`depth_prompts`, named by its depth) has none.
 */
function texts(c: Card, one: EditCharacter, kind: Kind | "depth_prompts", name: string, what: string): HTMLElement[] {
  const now = inMode(c);
  const all: EditText[] = one[kind];
  const inView = all.flatMap((part, at) => (usedIn(part, now) ? [{ part, at }] : []));
  if (!inView.length && kind !== "depth_prompts") inView.push({ part: { reference: null, text: "", modes: all.length && now !== null ? [now] : [] }, at: all.length });
  const several = inView.length > 1;
  return inView.map(({ part, at }) => {
    const label = kind === "depth_prompts" ? noteName((part as DepthText).depth) : textName(name, part, several);
    return textBlock(c.page, {
      label,
      what,
      read: () => partOf(person(c)?.[kind], part.reference, at)?.text ?? "",
      reference: () => partOf(person(c)?.[kind], part.reference, at)?.reference ?? null,
      source: sourceOf(c, (first) => first[kind][standing(person(c)?.[kind], part.reference, at)]?.text),
      at: at < all.length ? place(kind, at, part.reference) : undefined,
      clamp: true,
      head: [modeTagOf(c, kind, part, at, label)],
      // A text written where the kind had none in view is one of the card's now, with its tag.
      saved: at === all.length ? () => void after(c, () => show(c)) : undefined,
      write: (card, text) => {
        const list: EditText[] = card.characters[SHOWN][kind];
        const own = partOf(list, part.reference, at);
        if (own) own.text = text;
        else if (text) list.push({ ...part, reference: null, text });
      },
    });
  });
}

/** The greetings of a chat of several, where the card has them: each a text, taken off when emptied. */
function groupGreetings(c: Card, one: EditCharacter): HTMLElement[] {
  const several = one.group_greetings.length > 1;
  return one.group_greetings.map(({ reference }, at) =>
    textBlock(c.page, {
      label: groupGreetingName(at, several),
      what: wording("card-texts-the-greeting"),
      read: () => partOf(person(c)?.group_greetings, reference, at)?.text ?? "",
      reference: () => partOf(person(c)?.group_greetings, reference, at)?.reference ?? null,
      source: sourceOf(c, (first) => first.group_greetings[standing(person(c)?.group_greetings, reference, at)]?.text),
      at: place("group_greetings", at, reference),
      clamp: true,
      write: (card, text) => {
        const list = card.characters[SHOWN].group_greetings;
        const own = partOf(list, reference, at);
        if (own) own.text = text;
        else if (text) list.push({ reference: null, text });
      },
    }),
  );
}

/** The marker that the said text's percent stands at, where the box goes. */
const AT = "\uE000";

/** The character's talkativeness, a whole percentage written where it stands: a plain box among the words that say it. */
function talkativeness(c: Card, one: EditCharacter): HTMLElement {
  const content = el("div", { className: "tb-body" });
  const section = readBlock(wording("card-texts-talkativeness"), content);
  let held: number | null = null;
  const talk = () => person(c)?.talkativeness ?? one.talkativeness;
  const box = plainBox({
    label: wording("card-texts-talkativeness-in-percent-from"),
    value: () => String(percent(held ?? talk())),
    line: true,
    fit: true,
    commit: (text) => {
      const typed = Number(text.trim());
      if (!text.trim() || !Number.isInteger(typed) || typed < 0 || typed > 100) return box.redraw();
      // Typed back to what it was, it is what it was, which may say more than a whole percentage (0.333 is 33).
      const value = percent(talk()) === typed ? talk() : typed / 100;
      held = value;
      void save(c, (card) => (card.characters[SHOWN].talkativeness = value)).then(() => ((held = null), box.redraw()));
    },
  });
  box.field.inputMode = "numeric";
  redrawsWith(section, box.redraw);
  // The text says where its percent goes by the marker, in whatever place the language puts it.
  const [before, after] = wording("card-texts-talkativeness-said", { percent: AT }).split(AT);
  content.append(el("div", { className: "md" }, fitText(el("p", null, before, box.node, after), { breaks: "lines" })));
  return section;
}

/** The character's name in chats, written where it stands: a block of one line among the texts. */
function nameInChat(c: Card): HTMLElement {
  const content = el("div", { className: "tb-body" });
  const section = readBlock(wording("character-name-in-the-chat"), content);
  const box = plainBox({
    label: wording("character-name-in-the-chat"),
    value: () => person(c)?.name ?? "",
    placeholder: wording("character-name"),
    line: true,
    commit: (text) =>
      save(c, (card) => {
        c.named = true;
        card.characters[SHOWN].name = text.trim();
      }),
  });
  redrawsWith(section, box.redraw);
  content.append(box.node);
  return section;
}

/** The texts under First message and the box: those of a new card until "More texts", then all. */
export function reading(c: Card, one: EditCharacter | undefined, whole: boolean): (HTMLElement | null | false | undefined)[] {
  if (!one) return [];
  const shown = textKinds().filter(([kind]) => whole || FIRST.includes(kind)).flatMap(([kind, name, what]) => texts(c, one, kind, name, what));
  // A new card's name is written before "More texts" too: a character is named from the start.
  if (!whole) return [...shown, nameInChat(c)];
  return [
    ...shown,
    ...texts(c, one, "depth_prompts", wording("card-texts-note"), wording("card-texts-the-note")),
    ...groupGreetings(c, one),
    textBlock(c.page, {
      label: wording("card-texts-creator-notes"),
      what: wording("card-texts-notes-for-those-who"),
      read: () => person(c)?.creator_notes ?? "",
      source: sourceOf(c, (first) => first.creator_notes),
      at: place("creator_notes"),
      write: (edited, text) => (edited.characters[SHOWN].creator_notes = text),
    }),
    nameInChat(c),
    talkativeness(c, one),
  ];
}
