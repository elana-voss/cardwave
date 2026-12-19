// A card's page, where it is written, and a new card, the same page empty: `#/library/{id}` (`characterView`)
// and `#/library/new` (`newCardView`). A card holds one character, the first of the server's list.
// Everything shown is edited where it stands (`inPlace`, its tooltip "Click to edit"): a text (card-texts.ts, which the chat's split view
// shares), the title, summary, tags and the creator (`creatorBox`, two lines until clicked); leaving saves. The state and the saves are
// card-page.ts's, the modes card-modes.ts's (mode bar, mode tags, "Add a way to chat…", "Modes…"), the languages
// card-languages.ts's (language bar, "Translate the character…" and the translation shown until Keep all or Undo all), the
// picture card-picture.ts's (a file, "Make a picture", "Earlier pictures"), the box of chats and lorebooks
// card-box.ts's, the new card's other ways (generator, interview) card-ways.ts's, the AI tools for the whole card (the sparkle beside the card menu, and the line under the
// buttons) card-tools.ts's, "Play as this character" play-as.ts's; this file makes the page and draws it (`render`); a card read anew updates its values in the elements there (`update`,
// card-page.ts `show`), keyed parts drawn anew only where what they show changed (card-parts.ts). A new card is made at
// the first letter of its title. At 600 px the side column is one grey line (`.fold-line`). Its two views, chosen in
// the view menu and remembered (`VIEW`): Showcase, and Details (board CardDetails), the texts each on a soft fill. The panel
// "Fields" at the right is card-fields.ts's; the view's node holds page and panel, scrolling as one above 960 px (app/card.css),
// and passes the page's `titled` on. The side column stays in view where it fits the window (`fit`).
import { cardThumbnailUrl, changeCard, deleteCard, setSummary } from "../api/client";
import { setOff } from "../off";
import { cardItems, starButton } from "../library/library-actions";
import type { CardEdit } from "../api/generated/CardEdit";
import { addLines, drawBox } from "../card/card-box";
import { freshPicture, heroPicture, watchDrags } from "../card/card-picture";
import { playAsItem } from "../card/play-as";
import { languageBar, translateDialog, translationView } from "../card/card-languages";
import { addMode, askMode, modeBar, modesDialog } from "../card/card-modes";
import { otherWays } from "../card/card-ways";
import { after, load, modes, newCard, person, save, scroller, SHOWN, written, type Card } from "../card/card-page";
import { begin, firstMessage, reading } from "../card/card-texts";
import { tagList } from "../card/card-tags";
import { fieldsPanel } from "../card/card-fields";
import { keyed, part } from "../card/card-parts";
import { redrawTexts } from "../card/card-block";
import { tagWord } from "../content-level";
import { wholeCard, type CardTools } from "../card/card-tools";
import { announce, crumbs, el, noticeBox, titled, type Child, type View } from "../dom";
import { plainBox, type Plain, type PlainBox } from "../in-place";
import { focusBack } from "../in-use";
import { menu, type MenuItem } from "../dialogs";
import { comma, count as grouped, day } from "../format";
import { icon } from "../icons";
import { remember, remembered } from "../storage";
import { wording } from "../language/language";
import { cardTitle } from "../card-title";
import { fitText } from "../text-fit";

/** The page's views, for the view menu, and where the one in use is kept. */
const views = (): [string, string][] => ([
  ["showcase", wording("character-showcase")],
  ["details", wording("character-details")],
]);
const VIEW = "card-view";

/** The page of the card `cardId`. */
export const characterView = (cardId: number): View => cardPage(cardId);

/** A new card: the card's page, empty, its title to be written first. */
export const newCardView = (): View => cardPage(null);

function cardPage(given: number | null): View {
  const crumb = fitText(el("span"), { lines: 1 });
  // "Saved" after each save, as nothing else says the card is kept.
  const saved = el("span", { className: "meta saved" });
  const notice = noticeBox();
  /** The bar's right end: "Saved", and the Fields panel's button once the panel is made. */
  const barEnd = el("div", { className: "flex ai-c g-12" }, saved);
  const body = el("div", { className: "page-wide" });
  const node = el(
    "section",
    { className: "main main-card" },
    el("header", { className: "pbar" }, crumbs([wording("page-characters"), "#/library"], crumb), barEnd),
    notice,
    given === null && otherWays(),
    body,
  );
  const c = newCard(given, { node, body, crumb, notice });
  // The page and the Fields panel side by side, scrolling as one above 960 px (app/card.css); the tab's name comes
  // from the page (`titled`) through it.
  const screen = el("div", { className: "card-screen f-grow flex minw0" }, node);
  const fields = fieldsPanel(c, screen);
  screen.append(fields.node);
  barEnd.append(fields.toggle);
  node.addEventListener("titled", () => titled(screen, node.dataset.title ?? "", node.dataset.picture || null));
  c.savedLine = saved;
  c.details = remembered(VIEW) === "details";
  const tools = wholeCard(c);
  /** Details' facts line, tags and content level, drawn anew after each save as the side column is. */
  const about = el("div", { className: "cdv-about" });
  c.page.whole = tools.page;
  /** What a card read anew updates in the page drawn (`update`). */
  const drawn: (() => void)[] = [];
  c.draw = (focus = null) => (render(c, tools, sizes, about, drawn, focus), fields.draw());
  c.update = (texts = true) => (update(c, drawn, texts), fields.draw());
  const attempt = c.attempt;
  const sizes = new ResizeObserver(() => fit(c));
  watchDrags(c);
  void attempt(() => load(c));
  return {
    node: screen,
    views: {
      heading: () => wording("view-page-card"),
      list: views(),
      now: () => (c.details ? "details" : "showcase"),
      choose: (chosen) => {
        c.details = chosen === "details";
        remember(VIEW, chosen);
        void after(c, () => c.render());
      },
    },
    // A translation or a tool on its way asks the model no more once the page is left.
    left: () => {
      c.translating?.stop.abort();
      tools.stop();
      c.leaving.abort();
    },
    // The card described by the worker model meanwhile, or changed in another window, or a chat of it (its box): it
    // is read anew, and a text being written stays as it is (`load`).
    onEvent: (event) => {
      if (event.type === "descriptions" && c.id !== null && (event.card_id === null || event.card_id === c.id)) void after(c, () => load(c));
      if (event.type === "card" && event.id === c.id) void after(c, () => load(c));
      if ((event.type === "chat" || event.type === "trash") && c.id !== null) void after(c, () => load(c));
      // A prompt renamed: the card's prompt choice names it anew.
      if (event.type === "prompt" && c.id !== null) void after(c, () => load(c));
    },
    onConnected: () => void (c.id !== null && after(c, () => load(c))),
  };
}

/** The side column stays in view while the page is read where it fits the window; taller, it goes along with the page
 * (`.side.long`, app.css), never scrolling by itself. */
function fit(c: Card): void {
  const side = c.body.querySelector<HTMLElement>(".cols > .side");
  side?.classList.toggle("long", side.offsetHeight + 2 * parseFloat(getComputedStyle(side).top) > scroller(c).clientHeight);
}

/** Whether the card is new and has nothing but its title: it can be discarded; one opened from the library goes to the Trash. */
const onlyTitle = (c: Card) => c.given === null && c.edit.characters.every((one) => !written(one));

/** Discards the new card: it goes for good, as nothing but its title was written. */
const discard = (c: Card) =>
  c.attempt(async () => {
    await c.queue;
    const made = c.id;
    if (made !== null) {
      await changeCard(made, { trashed: true });
      await deleteCard(made);
    }
    location.hash = "#/library";
  });

/** The crumb, the window's title, the short rule, the new card's other ways and the folded side line, as the card is now. */
function state(c: Card): void {
  c.crumb.textContent = c.edit.title || wording("page-new-card");
  titled(c.node, c.crumb.textContent, c.detail ? cardThumbnailUrl(c.detail.card.version_id, "row") : null);
  c.rule.hidden = !c.edit.characters.some(written);
  c.node.querySelector<HTMLElement>(".card-ways")?.toggleAttribute("hidden", c.id !== null);
  c.fold.textContent = [c.edit.creator && wording("character-by-2", { creator: c.edit.creator }), tagsOf(c).join(comma()), editedSaid(c), factsOf(c)].filter(Boolean).join(" · ");
}

/** Shows the card as it is now in the page drawn: each part `drawn` holds, and the texts where `texts`. */
function update(c: Card, drawn: (() => void)[], texts: boolean): void {
  if (c.detail?.card.trashed) return;
  state(c);
  for (const step of drawn) step();
  if (texts) redrawTexts(c.body);
  fit(c);
}

/** The card's tags, as the page shows them. */
const tagsOf = (c: Card) => c.detail?.tags ?? c.edit.tags;

/** How many tokens the card's texts take, in the words of the language in use. */
const tokensSaid = (count: number) => wording("character-tokens", { count, shown: grouped(count) });

/** How many tokens the card's texts take, once it has texts and they are counted. */
function factsOf(c: Card): string | null {
  const tokens = c.detail?.characters[SHOWN]?.facts.permanent_tokens;
  return tokens !== undefined && c.edit.characters.some(written) ? tokensSaid(tokens) : null;
}

/** When the card was last edited, once it was. */
function editedSaid(c: Card): string | null {
  const at = c.detail?.edited_at;
  return at != null ? wording("character-edited", { day: day(at) }) : null;
}

/** The card's facts as a part of the page: what `facts` says of it (its tokens and when it was edited), those it has, given to `draw` in their order; none, no part. */
const factsPart = (drawn: (() => void)[], facts: () => (string | null)[], draw: (said: string[]) => Node[]) =>
  kept(drawn, () => JSON.stringify(facts()), () => {
    const said = facts().filter((one): one is string => !!one);
    return said.length ? draw(said) : [];
  });

/** The character's name in the chat, where it differs from the card's title. */
function otherName(c: Card): string | null {
  const name = person(c)?.name.trim();
  return name && name !== c.edit.title.trim() ? name : null;
}

/** "Name in the chat: X" under the title, where the character's name differs from it. */
const nameLine = (c: Card, drawn: (() => void)[], className: string) =>
  kept(drawn, () => otherName(c) ?? "", () => {
    const name = otherName(c);
    return name ? [fitText(el("p", { className: `${className} name-line` }, wording("character-name-line", { name })))] : [];
  });

/** A part of the page (`part`) whose updating `drawn` holds. */
function kept(drawn: (() => void)[], key: () => string, draw: () => Node[]): Node[] {
  const one = part(key, draw);
  drawn.push(one.update);
  return one.nodes;
}

/** The side column: Tags, Creator and Facts (tokens · edited), each written where it stands. */
function drawSide(c: Card, drawn: (() => void)[]): void {
  const tags = tagList(c, tagsOf(c), "side-tags");
  drawn.push(() => tags.update(tagsOf(c)));
  // Each fact on a line of its own, never broken at a space nor cut (`unbroken`, text-fit.ts; the column is 150 to 170 px).
  const facts = factsPart(drawn, () => [factsOf(c), editedSaid(c)], (said) => [el("div", { className: "facts" }, el("h3", null, wording("character-facts")), ...said.map((one) => fitText(el("p", null, one), { unbroken: true })))]);
  c.side.replaceChildren(
    el("div", null, el("h3", null, wording("sort-filter-tags")), tags.node),
    el("div", null, el("h3", null, wording("character-creator")), creatorBox(c, drawn)),
    ...facts,
  );
}

/** The card's content level and content terms as chips, a level in words (the server's "sfw" and the like); none when it has none. */
export function contentPills(content: string[]): HTMLElement | false {
  return content.length > 0 && el("div", { className: "pills", ariaLabel: wording("lorebook-entry-content") }, ...content.map((term) => el("span", { className: "pill pill-tag" }, tagWord(term))));
}

/** The card's content chips as a part of the page. */
const pills = (c: Card, drawn: (() => void)[]) =>
  kept(drawn, () => JSON.stringify(c.detail?.content ?? []), () => {
    const chips = contentPills(c.detail?.content ?? []);
    return chips ? [chips] : [];
  });

/** Details' grey line "edited [day] · [n] tokens", the creator under it, and the tags and content level as chips, each written where it stands. */
function drawAbout(c: Card, about: HTMLElement, drawn: (() => void)[]): void {
  const facts = factsPart(drawn, () => [editedSaid(c), factsOf(c)], (said) => [fitText(el("p", { className: "meta m0 cdv-facts" }, said.join(" · ")))]);
  const chips = tagList(c, tagsOf(c), "cdv-tags");
  drawn.push(() => chips.update(tagsOf(c)));
  about.replaceChildren(
    ...facts,
    el("div", { className: "meta cdv-creator" }, el("span", null, wording("character-creator")), creatorBox(c, drawn)),
    el("div", { className: "cdv-chips" }, fitText(chips.node), ...pills(c, drawn)),
  );
}

/** A box always written in (`plainBox`) of one line, which a card read anew shows anew. */
function plainLine(place: Plain, drawn: (() => void)[]): PlainBox {
  const box = plainBox({ ...place, line: true });
  drawn.push(box.redraw);
  return box;
}

/**
 * The card's creator, written where it stands, whatever was pasted in (a long link breaks anywhere): two lines and
 * "…" while it is not written in, whole once clicked (text-fit.ts, `lines`).
 */
function creatorBox(c: Card, drawn: (() => void)[]): HTMLElement {
  const box = plainBox({
    label: wording("character-creator"),
    value: () => c.edit.creator,
    placeholder: wording("character-add-creator"),
    commit: (text) => save(c, (card) => (card.creator = text.trim())),
    lines: 2,
  });
  drawn.push(box.redraw);
  return el("div", { className: "creator" }, box.node);
}

/** The card menu's items as the card is when it opens. */
function menuItems(c: Card): MenuItem[] {
  const card = c.detail?.card;
  const one = person(c);
  const character = c.detail?.characters[SHOWN];
  let items: MenuItem[] = [];
  if (card) {
    const remove = () =>
      c.attempt(async () => {
        await changeCard(card.id, { trashed: true });
        const back = async () => {
          await changeCard(card.id, { trashed: false });
          location.hash = `#/library/${card.id}`;
        };
        // The notice goes along to the library, where the card no longer is.
        announce(wording("library-actions-done-trashed", { title: cardTitle(card.title) }), back, true);
        location.hash = "#/library";
      });
    items = cardItems(card, c.attempt, () => load(c), remove, character, one && character ? [playAsItem(c)] : []);
    // A mode's line: a card without modes asks the first one's name, one with modes opens them.
    const many = modes(c).length > 0;
    items.unshift({ label: many ? wording("character-modes") : wording("character-add-mode"), shape: many ? "edit" : "modes", sub: many ? undefined : wording("character-add-mode-sub"), action: () => (many ? modesDialog(c) : askMode(c, wording("card-modes-add-mode"), "", (name) => addMode(c, name))) });
    if (character) items.splice(1, 0, { label: wording("character-translate-card"), shape: "globe", action: () => translateDialog(c) });
    // The box's empty parts are left out: their "Add …" is here.
    items.splice(character ? 2 : 1, 0, ...addLines(c));
    if (character && c.chats.length) items.unshift({ label: wording("create-new-chat"), shape: "chat-plus", action: () => begin(c, 0) });
  }
  const discardItem: MenuItem = { label: wording("character-discard-card"), shape: "trash", danger: true, apart: true, action: () => discard(c) };
  if (onlyTitle(c)) items = [...items.slice(0, card ? -1 : 0), discardItem];
  return items;
}

/**
 * "Continue" or "New chat", the AI tools for the whole card, and the card menu, its items made as it opens. A card
 * read anew draws the first button anew only where it changed: it reads the newest chat as it is clicked.
 */
function drawActions(c: Card, tools: CardTools, drawn: (() => void)[]): void {
  // A new card is chatted with once it has a title and a first message, also one being written (`typed`).
  const ready = () => !!c.detail?.characters[SHOWN] && c.id !== null && (c.typed === true || !!person(c)?.greetings.some((greeting) => greeting.text.trim()));
  // Details' buttons are of the body's size.
  const lg = c.details ? "" : " btn-lg";
  const primary = kept(drawn, () => JSON.stringify([c.chats.length > 0, ready()]), () => [
    c.chats.length
      ? el("button", { type: "button", className: `btn btn-primary${lg}`, onclick: () => c.chats[0] && (location.hash = `#/chats/${c.chats[0].id}`) }, icon("chat", 16), wording("character-continue-chat"))
      : setOff(el("button", { type: "button", className: `${ready() ? "btn btn-primary" : "btn btn-secondary"}${lg}`, onclick: () => begin(c, 0) }, icon("chat-plus", 16), wording("create-new-chat")), ready() ? null : wording("character-new-chat-needs")),
  ]);
  // The whole card's AI tools come with the card made, also while its page waits to be drawn anew (`show`).
  const ai = () => !!person(c) && !!c.detail;
  c.actions.replaceChildren(...primary, ...kept(drawn, () => String(ai()), () => (ai() ? [tools.button()] : [])), menu(wording("character-card-menu"), () => menuItems(c)));
}

/** Gives the card its title, and a new card's character too while its name is not written. */
const retitle = (c: Card, card: CardEdit, title: string) => {
  card.title = title;
  if (!c.named && card.characters[0]) card.characters[0].name = title;
};

/** The title, written where it stands, three lines and "…" while not written in; a new card is made at its first letter. */
function title(c: Card, drawn: (() => void)[], className = "hero-title"): HTMLElement {
  const box = plainLine({
    label: wording("character-title"),
    placeholder: wording("character-name-the-card"),
    value: () => c.edit.title,
    fit: true,
    lines: 3,
    input: (text) => {
      if (c.id === null && !c.waiting && text.trim()) void save(c, (card) => retitle(c, card, text.trim()));
    },
    // A card keeps a title: one taken out is not saved.
    commit: (text) => {
      if (text.trim()) return save(c, (card) => retitle(c, card, text.trim()));
      box.redraw();
    },
  }, drawn);
  // A new card asks for its title first, unless something of it is written in already.
  if (c.id === null && !c.edit.title && !c.body.querySelector("textarea:focus, input:focus")) requestAnimationFrame(() => box.field.focus());
  return fitText(el("h1", { className }, box.node));
}

/** The summary of a described card, written where it stands; one that arrives (the AI's) shows where it goes, the rest of the page kept. */
function summary(c: Card, drawn: (() => void)[], className = "hero-sum logline"): Node[] {
  let shown: PlainBox | null = null;
  const nodes = kept(drawn, () => String(!!c.detail?.summary && c.id !== null), () => {
    shown = c.detail?.summary && c.id !== null ? summaryBox(c, c.id) : null;
    return shown ? [fitText(el("p", { className }, shown.node))] : [];
  });
  drawn.push(() => shown?.redraw());
  return nodes;
}

/** The summary's box, of the card `card`. */
function summaryBox(c: Card, card: number): PlainBox {
  const box = plainBox({
    label: wording("character-summary"),
    value: () => c.detail?.summary ?? "",
    commit: (text) => {
      if (!text.trim()) return box.redraw();
      const words = text.trim();
      // The page shows it before the card is read again, and the box holds it until the save is read back (a card read
      // before the save has the old one).
      if (c.detail) c.detail.summary = words;
      let saved = false;
      return after(c, async () => {
        await setSummary(card, words);
        saved = true;
        await load(c);
      }).then(() => saved);
    },
  });
  return box;
}

/**
 * The lines under the title in both views: archived, being described, the summary (its class `lead`), `between`,
 * "this card has no character", the buttons and the whole card's AI tools' bar; `meta` the class of the plain lines.
 */
function heroLines(c: Card, tools: CardTools, drawn: (() => void)[], meta: string, lead?: string, between: Node[] = []): Child[] {
  const line = (on: () => boolean, words: string) => kept(drawn, () => String(on()), () => (on() ? [el("p", { className: meta }, words)] : []));
  drawActions(c, tools, drawn);
  return [
    ...line(() => !!c.detail?.card.archived, wording("add-character-archived")),
    ...line(() => !!c.detail?.card.describing, wording("character-describing")),
    ...summary(c, drawn, lead),
    ...between,
    !person(c) && el("p", { className: meta }, wording("add-character-holds-no-character")),
    c.actions,
    tools.bar,
  ];
}

/** Draws the page anew, the control named `focus` having the focus then; what a card read anew updates goes into `drawn`. */
function render(c: Card, tools: CardTools, sizes: ResizeObserver, about: HTMLElement, drawn: (() => void)[], focus: string | null): void {
  drawn.length = 0;
  const card = c.detail?.card;
  if (card?.trashed) {
    c.crumb.textContent = cardTitle(card.title);
    const restore = () =>
      c.attempt(async () => {
        await changeCard(card.id, { trashed: false });
        await load(c);
      });
    c.body.replaceChildren(el("p", null, wording("character-this-card-is-in"), el("button", { type: "button", className: "btn btn-secondary", onclick: restore }, wording("label-settings-restore"))));
    return;
  }
  const one = person(c);
  // A new card shows its first texts until another has words or "More texts" is pressed.
  const whole = c.given !== null || c.more || written({ ...one!, greetings: [], description: [], personality: [], scenario: [] });
  const moreButton = !whole && el("button", { type: "button", className: "textbtn as-s more-texts" }, icon("plus", 16), wording("character-more-texts"));
  if (moreButton) moreButton.onclick = () => void after(c, () => ((c.more = true), c.render(wording("character-example-dialogue"))));
  // The box is drawn anew only where what it shows changed.
  if (card) {
    const box = keyed(() => JSON.stringify([c.chats, c.pictures, c.lorebooks, c.library, c.prompts, c.prompt, c.expressions, c.figures, c.all, [...c.revealed]]), () => drawBox(c));
    box();
    drawn.push(box);
  }
  const picture = heroPicture(c);
  drawn.push(() => freshPicture(picture, c));
  const star = (size: number) => kept(drawn, () => String(c.detail?.card.favorite), () => (card && c.detail ? [starButton(c.detail.card, (favorite) => changeCard(card.id, { favorite }), c.attempt, size)] : []));
  if (c.details)
    c.body.replaceChildren(
      el(
        "div",
        { className: "cdv" },
        el("div", { className: "cdv-side" }, picture, card && c.box),
        el(
          "div",
          { className: "cdv-main" },
          el(
            "div",
            { className: "cdv-info" },
            el("div", { className: "cdv-title" }, title(c, drawn, "t-display m0"), ...star(18)),
            ...nameLine(c, drawn, "meta m0"),
            about,
            ...heroLines(c, tools, drawn, "meta m0", "t-lead m0 logline"),
          ),
          // A translation being made or kept shows its texts in the texts' place, not as lines (card-languages.ts).
          ...(c.translating ? translationView(c, c.translating) : [languageBar(c), modeBar(c), el("div", { className: "cdv-texts" }, one && firstMessage(c, one), ...reading(c, one, whole)), moreButton]),
        ),
      ),
    );
  else
    c.body.replaceChildren(
      el(
        "div",
        { className: "hero" },
        picture,
        el(
          "div",
          { className: "hero-text" },
          el("div", { className: "hero-name" }, title(c, drawn), ...star(20)),
            ...nameLine(c, drawn, "meta hero-plays"),
          c.rule,
          ...heroLines(c, tools, drawn, "meta", undefined, c.detail ? pills(c, drawn) : []),
          c.fold,
        ),
      ),
      el(
        "div",
        { className: "cols" },
        c.side,
        el(
          "div",
          { className: "reading minw0 flex f-col" },
          // A translation being made or kept shows its texts in the texts' place (card-languages.ts).
          ...(c.translating ? translationView(c, c.translating) : [card && c.box, languageBar(c), modeBar(c), one && firstMessage(c, one), ...reading(c, one, whole), moreButton]),
        ),
      ),
    );
  if (c.details) drawAbout(c, about, drawn);
  else drawSide(c, drawn);
  state(c);
  fit(c);
  sizes.disconnect();
  // What holds the page too: above 960 px the page scrolls in it (`scroller`), and only its height follows the window's.
  for (const watched of [c.node, c.side, c.node.parentElement]) if (watched) sizes.observe(watched);
  if (focus) focusBack(c.body, focus);
}
