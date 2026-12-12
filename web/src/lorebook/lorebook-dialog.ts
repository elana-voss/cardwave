// The dialogs of a lorebook's name and description: `aboutDialog`, which the editor (views/lorebook.ts) opens
// as "Lorebook settings" with the lorebook's own numbers and, of one of the library, "Use in every chat", and `newLorebook`, the window "New lorebook" (without
// the numbers), which the list of lorebooks and Create open. A number below 0 is red with its range under its field
// (../edit-form.ts `count`, design.md A17), never the browser's message; empty is none.
import { createLorebook } from "../api/client";
import { atMost, el, moreOpener, switchBox } from "../dom";
import { count, describes } from "../edit-form";
import { formDialog } from "../dialogs";
import { NEW } from "./entry";
import { wording } from "../language/language";

/** How many signs a lorebook's and an entry's name may have. */
export const MAX_NAME = 64;

/** A lorebook's own numbers, as "Lorebook settings" changes them, 0 for none; and of one of the library whether every chat has it. */
type Numbers = { scan_depth: number; token_budget: number; everywhere?: boolean };

/**
 * Opens a dialog of a lorebook's name and description, `title`, over `home`, which begins with `name` and
 * `description`, and with `numbers` the fields of its scan depth and token budget; "Save" hands what is typed
 * to `save`, which closes the dialog once it has saved.
 */
export function aboutDialog(
  home: HTMLElement,
  title: string,
  name: string,
  description: string,
  save: (name: string, description: string, box: HTMLDialogElement, numbers?: Numbers) => Promise<void>,
  numbers?: { scan_depth: number | null; token_budget: number | null; everywhere?: boolean },
): void {
  const called = el("input", { id: "lorebook-name", className: "field", value: name, required: true });
  atMost(called, MAX_NAME);
  const described = el("textarea", { id: "lorebook-description", className: "field", rows: 5, value: description });
  // `count` tells each right number as it is typed (empty is 0); Save sends those.
  const typed = { scan_depth: numbers?.scan_depth ?? 0, token_budget: numbers?.token_budget ?? 0 };
  const number = (id: string, of: keyof typeof typed) => Object.assign(count(typed[of] || null, (now) => (typed[of] = now), { least: 0, empty: 0 }), { id });
  const depth = number("lorebook-scan-depth", "scan_depth");
  const budget = number("lorebook-token-budget", "token_budget");
  // The token limit stands behind "More settings", open where one is set (Claude, 2026-11-15).
  const more = el(
    "div",
    { className: "flex f-col g-20", id: "lorebook-more" },
    el("div", { className: "fld" }, el("label", { htmlFor: budget.id }, wording("lorebook-dialog-token-limit")), budget, describes(el("p", { className: "meta" }, wording("lorebook-dialog-the-most-tokens-its")), budget)),
  );
  const everywhere = switchBox({ id: "lorebook-everywhere", checked: numbers?.everywhere ?? false });
  const fields = [
    el("div", { className: "fld" }, el("label", { htmlFor: called.id }, wording("common-name")), called),
    el("div", { className: "fld" }, el("label", { htmlFor: described.id }, wording("persona-form-description")), described),
    ...(numbers
      ? [
          el("div", { className: "fld" }, el("label", { htmlFor: depth.id }, wording("lorebook-dialog-messages-searched")), depth, describes(el("p", { className: "meta" }, wording("lorebook-dialog-how-many-of-the")), depth)),
          moreOpener(wording("lorebook-entry-more-settings"), more, Boolean(numbers.token_budget)),
          more,
        ]
      : []),
    ...(numbers?.everywhere !== undefined
      ? [
          el(
            "div",
            { className: "fld" },
            el("label", { className: "switch-line flex ai-c g-10" }, el("span", { className: "f-grow" }, wording("lorebook-dialog-use-in-every-chat")), everywhere),
            el("p", { className: "meta" }, wording("lorebook-dialog-every-chat-with-a")),
          ),
        ]
      : []),
  ];
  const box = formDialog(home, title, fields, () =>
    save(called.value, described.value, box, numbers && {
        scan_depth: typed.scan_depth,
        token_budget: typed.token_budget,
        ...(numbers.everywhere !== undefined && { everywhere: everywhere.checked }),
      },
    ),
  );
}

/** Opens the window "New lorebook" over `home`: the lorebook named there is made without entries, and its editor shows a new entry. */
export function newLorebook(home: HTMLElement): void {
  aboutDialog(home, wording("create-new-lorebook"), "", "", async (name, description, box) => {
    const made = await createLorebook({ name, description });
    box.close();
    location.hash = `#/library/lorebooks/${made.id}/${NEW}`;
  });
}
