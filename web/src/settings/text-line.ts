// A setting that is a text, written in place: its name, what it says under it, and a field as wide as the box,
// saved on leaving it. Its users: "What the AI is told" (views/advanced.ts), "Excluded names" (tools.ts).
// `wholeLine`, a whole number's field at the line's right instead ("Names per reply", tools.ts): one out of its
// range, or none, is red with its range in red under the line (../edit-form.ts `count`) and not sent; a right one
// is sent as typed. Both save and read by `saved`.
//
// Each save goes after the one before, so a change left while one is on its way is not lost. A reading of the
// settings changes neither text that is not saved yet nor what a save that came in between kept: `reading`
// is called as it is sent and what it answers with, as the settings come.
import { changeSettings } from "../api/client";
import type { ChangeSettings } from "../api/generated/ChangeSettings";
import type { Settings } from "../api/generated/Settings";
import { el, failure, item, reason } from "../dom";
import { count, describes } from "../edit-form";
import { setFieldOff } from "../off";
import { fitField, fitText, setText } from "../text-fit";

/** A line whose field is saved on leaving it. */
export type SavedLine = {
  node: HTMLElement;
  reading(): (settings: Settings) => void;
  save(): void;
};

/** A text's line: its field grows and shrinks with its words (text-fit.ts). */
export type TextLine = SavedLine;

/**
 * The line; `of` is its text in the settings, `to` the change that keeps it; `notice` says why it was not kept.
 */
export function textLine(
  words: { label: string; says: string; placeholder?: string },
  of: (settings: Settings) => string,
  to: (text: string) => ChangeSettings,
  notice: HTMLElement,
): TextLine {
  const field = el("textarea", { className: "field on-box w100 bb", ariaLabel: words.label, placeholder: words.placeholder ?? "" });
  const node = el(
    "div",
    { className: "item text-line f-col ai-st g-10" },
    fitText(el("div", { className: "item-text" }, el("span", { className: "item-label" }, words.label), el("span", { className: "meta" }, words.says))),
    fitField(field),
  );
  return { node, ...saved(field, of, to, notice) };
}

/** A whole number's line, its field taking one within `least` to `most`; the rest as `textLine`. */
export function wholeLine(
  words: { label: string; says: string },
  range: { least: number; most: number },
  of: (settings: Settings) => string,
  to: (text: string) => ChangeSettings,
  notice: HTMLElement,
): SavedLine {
  // `saved` sends what the field holds, so the number `count` tells is not needed.
  const field = Object.assign(count(null, () => {}, range), { ariaLabel: words.label });
  // The red line with the range, under the line, shown only while the number is wrong.
  const node = item(words.label, words.says, field);
  node.append(describes(el("p", { className: "hint item-wrong", hidden: true }), field));
  return { node, ...saved(field, of, to, notice) };
}

/** Saves `field` on leaving it and reads it from the settings. */
function saved(
  field: HTMLTextAreaElement | HTMLInputElement,
  of: (settings: Settings) => string,
  to: (text: string) => ChangeSettings,
  notice: HTMLElement,
): Omit<SavedLine, "node"> {
  setFieldOff(field, true);
  let kept = "";
  // The starts and ends of saves: a reading that spans one is dropped.
  let saves = 0;
  let failed: HTMLElement | null = null;
  // The text with the line ends a field gives back.
  const held = (settings: Settings) => of(settings).replace(/\r\n?/g, "\n");
  let saving = Promise.resolve();
  const save = () => {
    // A wrong number is not sent: `count` shows it red with its range.
    if (field instanceof HTMLInputElement && !field.validity.valid) return;
    const text = field.value;
    saving = saving.then(async () => {
      failed?.remove();
      if (text === kept) return;
      saves += 1;
      try {
        kept = held(await changeSettings(to(text)));
        if (field.value === text) setText(field, kept);
      } catch (error) {
        failed = failure(reason(error));
        notice.append(failed);
      }
      saves += 1;
    });
  };
  field.onblur = save;
  const reading = () => {
    const at = saves;
    return (settings: Settings) => {
      if (at !== saves) return;
      const typed = field.value !== kept;
      kept = held(settings);
      if (!typed) setText(field, kept);
      setFieldOff(field, false);
    };
  };
  return { reading, save };
}
