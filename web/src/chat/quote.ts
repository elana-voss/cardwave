// A quote (milestone 176): words of a message the next message answers. A message's menu's "Quote" (messages.ts) takes
// the words selected inside that message's text as the menu opens (`selectedIn`), else all its shown text; they wait in
// a strip above the message field inside the box (`drawStrip`, `.quote-strip`) with the × "Remove the quote", one
// quote at a time, and go with the next message, which shows them above its words (`sentQuote`, `.msg-quote`). The
// speaker's name leads the words only where they are not from the message directly before (in the box: the newest).
//
// Traps: the strip stands last in the box's row so that its × follows the field in the tab order; CSS (`order`) puts
// it on top. The waiting quote is kept with the field's unsaved text (`keepQuote`, ../unsaved.ts) and goes with it.
// A waiting quote whose message left the branch the next message goes on is dropped as the strip is drawn.
import type { MessageView } from "../api/generated/MessageView";
import type { Quote } from "../api/generated/Quote";
import { el } from "../dom";
import { icon } from "../icons";
import { wording } from "../language/language";
import { forget, keep, kept } from "../unsaved";
import { newest, type Screen } from "./screen";

/** The name the waiting quote is kept by, beside the field's unsaved text `chat.<id>`. */
const quoteOf = (s: Screen) => `chat.${s.chatId}.quote`;

/** The words selected inside `text`, where the page's selection lies in it; else null. */
export function selectedIn(text: Element | null): string | null {
  const selection = window.getSelection();
  if (!text || !selection || selection.isCollapsed || !selection.rangeCount) return null;
  if (!text.contains(selection.getRangeAt(0).commonAncestorContainer)) return null;
  return selection.toString().trim() || null;
}

/** The names of the quotes kept in this page, which alone are to be forgotten: forgetting is a call to the server. */
const keptNames = new Set<string>();

/** Keeps the waiting quote while the field keeps unsaved text, and forgets it with that text. */
export function keepQuote(s: Screen): void {
  const name = quoteOf(s);
  if (s.quote && s.input.value) {
    keep(name, JSON.stringify(s.quote));
    keptNames.add(name);
  } else if (keptNames.delete(name)) forget(name);
}

/** The quote kept with the field's unsaved text comes back, unless one was quoted meanwhile. */
export async function keptQuote(s: Screen): Promise<void> {
  const text = await kept(quoteOf(s));
  if (text) keptNames.add(quoteOf(s));
  if (!text || s.quote) return;
  try {
    s.quote = JSON.parse(text) as Quote;
  } catch {
    // Not a quote as this screen keeps one: nothing waits.
    return;
  }
  s.render();
}

/** `content` after `quote` as a quotation block, the speaker named, as the model reads it: what Copy takes. */
export function quotedText(content: string, quote: Quote | null): string {
  if (!quote) return content;
  const block = `${quote.name}: ${quote.words}`.split("\n").map((line) => `> ${line}`.trimEnd());
  return content ? `${block.join("\n")}\n\n${content}` : block.join("\n");
}

/** The words, led by the speaker's name in semibold where `named`. */
const words = (quote: Quote, named: boolean): (HTMLElement | string)[] => (named ? [el("span", { className: "semi" }, quote.name), " ", quote.words] : [quote.words]);

/** A cut quote shows its whole words as its tooltip when pointed at. */
function whole(node: HTMLElement, quote: Quote): HTMLElement {
  node.onpointerenter = () => {
    node.title = node.scrollHeight > node.clientHeight ? quote.words : "";
  };
  return node;
}

/** The quote of a sent message above its words, the name where it is not from the message directly before; none without one. */
export function sentQuote(message: MessageView): HTMLElement | null {
  const quote = message.quote;
  if (!quote) return null;
  return whole(el("div", { className: "msg-quote" }, ...words(quote, quote.from !== message.parent_id)), quote);
}

/** The strip of the waiting quote, made once; `drawStrip` fills it. */
export function quoteStrip(s: Screen): HTMLElement {
  const remove = el("button", { type: "button", className: "btn btn-quiet btn-icon btn-sm", ariaLabel: wording("composer-remove-the-quote"), title: wording("composer-remove-the-quote") }, icon("close", 16));
  remove.onclick = () => {
    s.quote = null;
    keepQuote(s);
    s.render();
    s.input.focus();
  };
  return el("div", { className: "quote-strip", hidden: true }, el("div", { className: "quote-words" }), remove);
}

/** Whether message `id` is on the branch the next message goes on: up to the one branched off after, else all shown. */
export function onBranch(s: Screen, id: number): boolean {
  const messages = s.view?.messages ?? [];
  const at = messages.findIndex((message) => message.id === id);
  return at >= 0 && (s.branchAt === null || at <= messages.findIndex((message) => message.id === s.branchAt));
}

/**
 * Shows the waiting quote in `strip`, of the message box `box`, or hides it where none waits. A quote whose message
 * left the branch (deleted, or branched off before it) is dropped: the server refuses to send it.
 */
export function drawStrip(s: Screen, strip: HTMLElement, box: HTMLElement): void {
  if (s.quote && s.view && !onBranch(s, s.quote.from)) {
    s.quote = null;
    keepQuote(s);
  }
  const quote = s.quote;
  strip.hidden = !quote;
  box.classList.toggle("has-quote", quote !== null);
  if (!quote) return;
  const shown = strip.firstElementChild as HTMLElement;
  shown.replaceChildren(...words(quote, quote.from !== newest(s)?.id));
  whole(shown, quote);
}
