// The one rule of whether a part of a screen is in use, which drawing it anew would take away (`inUse`): a field
// written in (dom.ts `writtenIn`) holding the focus, an open menu, a text's own AI tools at work or their change
// waiting for Keep or Undo (`.tb.is-open`, card/card-block.ts), or a pressed pointer (`pointerPressed`), whose click
// would land on what took the element's place. The card page's whole-card change offered in a text (`.offered`) is
// shown in place, so it does not count. Used alike by the card page (card/card-page.ts), the lorebook editor
// (lorebook/lorebook-entry.ts) and a prompt preset's page (views/prompt.ts), which put off drawing anew while it
// holds: till the field is left, or the pointer's release (`afterRelease`). Drawn anew, a page gives the focus back to
// the control that had it, by its text's label and its name (`focusKey`, `focusBack`; `keepingFocus` does both).
import { writtenIn } from "./dom";

/** Whether a pointer is pressed: a page drawn anew meanwhile would take the element it is about to click away. */
let pressed = false;
addEventListener("pointerdown", () => (pressed = true), true);
for (const end of ["pointerup", "pointercancel"]) addEventListener(end, () => (pressed = false), true);

/** Whether a pointer is pressed (`pressed`). */
export const pointerPressed = (): boolean => pressed;

/** Runs `step` soon, after the click a pressed pointer is about to make. */
export function afterRelease(step: () => void): void {
  if (pressed) return void addEventListener("pointerup", () => setTimeout(() => afterRelease(step)), { once: true });
  setTimeout(step);
}

/** Whether something in `node` is in use: a field written in, an open menu, a text's own tools, a pressed pointer. */
export const inUse = (node: HTMLElement): boolean =>
  (node.contains(document.activeElement) && writtenIn(document.activeElement)) ||
  !!node.querySelector("[role=menu]:not([hidden]), .tb.is-open:not(.offered)") ||
  pressed;

/** The name a control is found by again: its own label, else its first `<label>`'s words (an unlabelled `switchBox`), else its words. */
const nameOf = (node: Element): string | null =>
  node.ariaLabel ?? ((node as HTMLInputElement).labels?.[0]?.textContent || null) ?? node.textContent;

/** A control's key for `focusBack`: the label of the text it is in (`.tb`, none outside one) and its own name, as several texts have a "Keep". */
export const focusKey = (node: Element): string => `${node.closest(".tb")?.ariaLabel ?? ""}\t${nameOf(node)}`;

/** Gives the focus back to the control of `key` in `body` drawn anew: a button, link or field; a name alone (no tab) is found in any section. */
export function focusBack(body: HTMLElement, key: string): void {
  const [section, name] = key.includes("\t") ? key.split("\t") : [null, key];
  [...body.querySelectorAll<HTMLElement>("button, a, input, textarea")].find((node) => focusKey(node) === `${section ?? node.closest(".tb")?.ariaLabel ?? ""}\t${name}`)?.focus();
}

/** Draws `node` anew by `draw`, the focus given back to the control of it that had it (`focusBack`). */
export function keepingFocus(node: HTMLElement, draw: () => void): void {
  const at = document.activeElement;
  const key = at && at !== node && node.contains(at) ? focusKey(at) : null;
  draw();
  if (key !== null) focusBack(node, key);
}
