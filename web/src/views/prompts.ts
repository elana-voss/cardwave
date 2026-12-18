// The library's prompts (prompt presets, `#/library/prompts`): Default first, then the user's prompts, a line each
// with how many of its entries are on and how many cards use it, its "…" with Duplicate and Delete, which asks on
// a line under it (its cards go by Default then). The bar has Import (SillyTavern presets, several at once, the
// import panel of ../library/importing.ts saying each refused file's reason) and New prompt. Over the list, from
// one prompt besides Default, a box with the two settings "Prefer the card's instructions …". The search shows
// from SEARCH_FROM prompts and is matched here, by name or an entry's name or text (the server lists them all).
// Traps: Default has no ID and no name (prompt-actions.ts words it); the list is read when shown, after each
// change, and on the events `prompt` (a prompt changed in another window or on its page), `card` and `trash`
// (how many cards use a prompt).
import { getSettings, listPrompts } from "../api/client";
import type { PromptPreset } from "../api/generated/PromptPreset";
import { el, noticeBox, switchLine, type View } from "../dom";
import { askUnder, menu, type MenuItem } from "../dialogs";
import { fileImport } from "../library/importing";
import { deleteItem } from "../library/library-actions";
import { type Asked, emptyLine, keyed, listScreen, readList } from "../library/list-screen";
import { copyPrompt, deletePromptWithUndo, deleteQuestion, importPrompt, makePrompt, promptAddress, promptName } from "../prompts/prompt-actions";
import { textOf } from "../prompts/entries";
import { lineFiller, settingSwitch } from "../settings/setting-lines";
import { wording } from "../language/language";
import { icon } from "../icons";
import { fitText } from "../text-fit";

/** From how many prompts, Default counted, the search stands over the list (Claude). */
export const SEARCH_FROM = 8;
/** What the list was last asked for. Kept while the app runs, so coming back shows the same list. */
const asked: Asked = { q: "", show: "all" };

/** Whether `preset` has `q` in its name or an entry's name or text, whatever the case. */
export function matches(preset: PromptPreset, q: string): boolean {
  const low = q.toLowerCase();
  const has = (text: string) => text.toLowerCase().includes(low);
  return has(promptName(preset)) || preset.entries.some((entry) => has(entry.name) || has(textOf(entry)));
}

/** What a prompt's line says under its name: Default what it is, the others their entries on and their cards. */
export function promptLine(preset: PromptPreset): string {
  if (preset.id === null) return wording("prompts-default-line");
  const on = wording("prompts-entries-on", { on: preset.entries_on, count: preset.entries.length });
  return `${on} · ${wording("prompts-used-by", { count: preset.cards })}`;
}

/**
 * The two settings, each with what it does under it, hidden until the list shows two prompts; `readSwitches` is read at
 * each `show` of the list: the latest answer alone is shown, a failure is said beside the switches.
 */
function preferSwitches(attempt: Parameters<typeof settingSwitch>[0]) {
  const prompt = settingSwitch(attempt, wording("prompts-prefer-prompt"), (s) => s.prefer_card_prompt, (on) => ({ prefer_card_prompt: on }));
  const instructions = settingSwitch(attempt, wording("prompts-prefer-instructions"), (s) => s.prefer_card_instructions, (on) => ({ prefer_card_instructions: on }));
  const notice = noticeBox();
  const hint = () => [wording("prompts-prefer-hint")];
  const switches = el(
    "div",
    { className: "group gbox preset-switches" },
    notice,
    switchLine(wording("prompts-prefer-prompt"), hint(), prompt.toggle),
    switchLine(wording("prompts-prefer-instructions"), hint(), instructions.toggle),
  );
  switches.hidden = true;
  const readSwitches = lineFiller(notice)(getSettings, (settings) => {
    prompt.show(settings);
    instructions.show(settings);
  });
  return { switches, readSwitches };
}

export function promptsView(): View {
  let all: PromptPreset[] = [];
  const { node, bar, tools, list, attempt, load } = listScreen({
    title: wording("page-prompts"),
    kind: "presets",
    search: wording("prompts-search"),
    placeholder: wording("prompts-name-or-entry"),
    unread: wording("prompts-couldnt-load"),
    asked,
    plain: true,
    read: () =>
      readList(
        async ({ q }) => {
          all = await listPrompts();
          return q ? all.filter((preset) => matches(preset, q)) : all;
        },
        wording("list-screen-prompts"),
        asked,
        "",
      ),
    show: ([found, none]) => {
      tools.node.hidden = all.length < SEARCH_FROM && !asked.q;
      switches.hidden = all.length < 2;
      if (!switches.hidden) readSwitches();
      list.replaceChildren(...found.map((preset) => keyed(row(preset), preset.id ?? "default")));
      if (none) list.append(emptyLine(none));
      if (all.length === 1 && !asked.q) list.append(emptyLine(wording("prompts-only-default"), offers()));
    },
  });
  const offers = () => [
    { label: wording("create-import"), go: () => file.click() },
    { label: wording("create-new-prompt"), go: () => void attempt(makePrompt) },
  ];
  // Board PresetsImport: "5 prompts: 2 imported, 3 failed", each reason in full.
  const words = { done: (count: number, imported: number, failed: number) => wording("importing-prompts-done", { count, imported, failed }), reasonsWhole: true };
  const file = fileImport(
    "prompt",
    ".json,application/json",
    node,
    importPrompt,
    (first) => {
      if (first && asked.q) tools.showAll();
      void load();
    },
    words,
  );
  const buttons = offers().map(({ label, go }, at) =>
    el("button", { type: "button", className: at ? "btn btn-primary" : "btn btn-secondary", onclick: go }, at ? icon("plus", 16) : icon("import", 16), label),
  );
  bar.append(el("div", { className: "flex ai-c g-8" }, ...buttons));

  const { switches, readSwitches } = preferSwitches(attempt);
  tools.node.after(switches);

  function row(preset: PromptPreset): HTMLElement {
    const name = promptName(preset);
    const act = (action: () => Promise<void>) => attempt(action, name);
    const duplicate: MenuItem = {
      label: wording("common-duplicate"),
      shape: "copy",
      action: () => void act(async () => void (location.hash = promptAddress((await copyPrompt(preset)).id))),
    };
    const items = preset.id === null ? [duplicate] : [duplicate, deleteItem(() => ask(preset, tail, more))];
    const more = menu(wording("common-more"), items);
    const tail = el("div", { className: "flex ai-c g-4 f-none rel" }, el("div", { className: "reveal flex" }, more), el("span", { className: "go", ariaHidden: "true" }, icon("go", 14)));
    return el(
      "li",
      { className: "item row item-roomy ai-c rel" },
      el("span", { className: "icover icover-sq" }, icon("sliders")),
      fitText(el(
        "div",
        { className: "item-text item-text-spaced" },
        fitText(el("a", { className: "row-title ttl ink-link row-link", href: promptAddress(preset.id) }, name), { lines: 1 }),
        fitText(el("span", { className: "meta" }, promptLine(preset)), { lines: 1 }),
      )),
      tail,
    );
  }

  /** Asks on a line under the prompt's whether to delete it, saying where its cards go then. */
  function ask(preset: PromptPreset, tail: HTMLElement, more: HTMLElement) {
    const yes = () =>
      void attempt(async () => {
        await deletePromptWithUndo(preset.id!, preset.name, load);
        await load();
      }, preset.name);
    askUnder(tail, more.querySelector("button") ?? more, deleteQuestion(preset), wording("common-delete"), yes);
  }

  void load();
  return {
    node,
    // "Create" leads here for SillyTavern presets to import.
    create: () => file.click(),
    // A prompt changed in another window, or on its own page: its name, entries on and cards are read anew; so are
    // they after a card's change or the Trash's, which change how many cards use a prompt (trashed ones left out).
    onEvent: (event) => void (["prompt", "card", "trash"].includes(event.type) && load()),
    onConnected: () => void load(),
  };
}
