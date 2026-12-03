// A setting that is a text, written in place: its name, what it says under it, and a field as wide as the box,
// saved on leaving it. Its users: "What the AI is told" (views/advanced.ts), "Excluded names" (tools.ts).
//
// Each save goes after the one before, so a change left while one is on its way is not lost. A reading of the
// settings changes neither text that is not saved yet nor what a save that came in between kept: `reading`
// is called as it is sent and what it answers with, as the settings come.
import { changeSettings } from "../api/client";
import type { ChangeSettings } from "../api/generated/ChangeSettings";
import type { Settings } from "../api/generated/Settings";
import { el, failure, reason } from "../dom";
import { setFieldOff } from "../off";

export type TextLine = {
  node: HTMLElement;
  /** Grows the field to its text, once it shows. */
  grow(): void;
  reading(): (settings: Settings) => void;
  save(): void;
};

/** The line; `of` is its text in the settings, `to` the change that keeps it; `notice` says why it was not kept. */
export function textLine(
  words: { label: string; says: string; placeholder?: string },
  of: (settings: Settings) => string,
  to: (text: string) => ChangeSettings,
  notice: HTMLElement,
): TextLine {
  const field = el("textarea", { className: "field on-box w100 bb", ariaLabel: words.label, rows: 2, placeholder: words.placeholder ?? "" });
  setFieldOff(field, true);
  let kept = "";
  // The starts and ends of saves: a reading that spans one is dropped.
  let saves = 0;
  let failed: HTMLElement | null = null;
  // The text with the line ends a field gives back.
  const held = (settings: Settings) => of(settings).replace(/\r\n?/g, "\n");
  let saving = Promise.resolve();
  const grow = () =>
    void requestAnimationFrame(() => {
      field.style.height = "auto";
      field.style.height = `${field.scrollHeight}px`;
    });
  field.oninput = grow;
  const save = () => {
    const text = field.value;
    saving = saving.then(async () => {
      failed?.remove();
      if (text === kept) return;
      saves += 1;
      try {
        kept = held(await changeSettings(to(text)));
        if (field.value === text) field.value = kept;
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
      if (!typed) field.value = kept;
      setFieldOff(field, false);
      grow();
    };
  };
  const node = el(
    "div",
    { className: "item text-line f-col ai-st g-10" },
    el("div", { className: "item-text" }, el("span", { className: "item-label" }, words.label), el("span", { className: "meta" }, words.says)),
    field,
  );
  return { node, grow, reading, save };
}
