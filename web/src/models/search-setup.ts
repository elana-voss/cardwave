// The search model: the line "Search" of the settings' group Models and of first run's step 2. In Settings the line
// reads "Not set up · [size] download", "Downloading n%", "Ready · [model]" and its button Set up, Cancel or Remove
// by the state, with no dialog (`lineButton`); Remove asks first. First run's step 2 keeps the dialog "Search" (the board
// "Settings › Models › Voice"): the model, bge-m3, its size and state, a bar while it downloads, why the last download
// failed in red, and one button, Download, Cancel or Remove; nothing is downloaded before "Download" or "Confirm".
//
// `searchLine` makes the line; its `read` asks the server for the model's state anew, on the event `search` and when
// the server is heard again; a reading answered late is not taken (`reading`); what the lines share is `downloaded.ts`'s.
// The model serves every account, so only this computer's account has the button. Where the account has a provider
// (`at`, from the group Models), the button opens the picker of the kind while nothing is set up, whose "This computer"
// starts the download in the line (`local`); where Search is at a provider, the line says "[model] · [provider]" and
// how much that model has yet to read.
import { account } from "../account";
import { cancelSearchDownload, downloadSearchModel, getSearchModel, removeSearchModel } from "../api/client";
import type { SearchModel } from "../api/generated/SearchModel";
import { bytes } from "../format";
import { type Action, lineButton, modelDialog, modelLine, percent, reading } from "./downloaded";
import { wording } from "../language/language";

/** How a line says it: in Settings (`settings`), in first run's step 2 on this computer's account (`confirm`, the size "Confirm" downloads) or another's (`step`). */
export type How = "settings" | "confirm" | "step";

/** What the line says of the model under its name, and its button. */
export function lineSays(model: SearchModel, how: How = "settings"): { says: string; action: string } {
  const reading = model.left > 0 ? wording("search-setup-reading-left", { left: model.left }) : "";
  if (how === "settings") {
    if (model.state === "absent") return { says: wording("downloaded-not-set-up", { size: bytes(model.size) }), action: wording("downloaded-set-up") };
    if (model.state === "downloading") return { says: wording("voice-setup-downloading", { percent: String(percent(model)) }), action: wording("voices-cancel") };
    return { says: wording("downloaded-ready", { name: wording("search-model-name") }) + reading, action: wording("downloaded-remove") };
  }
  if (model.state === "absent" && how === "confirm") return { says: wording("models-download-recommended", { name: model.name, size: bytes(model.size) }), action: wording("password-change") };
  if (model.state === "absent") return { says: wording("providers-not-set-up"), action: wording("downloaded-set-up") };
  if (model.state === "downloading") return { says: wording("models-downloading", { name: wording("search-model-name"), percent: String(percent(model)) }), action: wording("password-change") };
  return { says: wording("models-on-this-computer", { name: wording("search-model-name"), reading }), action: wording("password-change") };
}

/** What the dialog says of the model's state at the line's right, and its one button. */
export function dialogSays(model: SearchModel): { state: string; action: Action } {
  if (model.state === "absent") return { state: wording("search-setup-not-downloaded"), action: "Download" };
  if (model.state === "downloading") return { state: `${percent(model)}%`, action: "Cancel" };
  return { state: model.left > 0 ? wording("search-setup-reading-left-2", { left: model.left }) : wording("search-setup-ready"), action: "Remove" };
}

/** The line "Search", with the dialog it opens in the screen `home` gives; `firstRun` has it say its download's size on this computer's account, which alone downloads, and is told of each state (`changed`). */
export function searchLine(
  home: () => HTMLElement,
  firstRun?: { changed(): void },
): { node: HTMLElement; read(): void; model(): SearchModel | null; at(said: string | null, change: (() => void) | null): void; local(): void } {
  const line = modelLine(wording("label-settings-search"));
  let local = false;
  void account().then((who) => {
    local = who.local;
    line.open.hidden = !local && !away;
    if (now) show(now);
  }, () => {});
  let now: SearchModel | null = null;
  /** The dialog while it is open, and what shows the model's state in it. */
  let shown: ((model: SearchModel) => void) | null = null;
  /** Where the account has a provider: what the line says where the kind is at one, and the picker its button opens. */
  let away: { said: string | null; change: () => void } | null = null;

  const show = (model: SearchModel) => {
    now = model;
    if (away?.said) {
      line.set(away.said + (model.left > 0 ? wording("search-setup-reading-left", { left: model.left }) : ""), wording("setup-change"), model.failure);
    } else {
      const { says, action } = lineSays(model, firstRun ? (local ? "confirm" : "step") : "settings");
      // An account that is not on this computer has no download to press: its button changes the provider.
      line.set(says, away && !local ? wording("setup-change") : action, model.failure);
    }
    line.open.hidden = !local && !away;
    shown?.(model);
    firstRun?.changed();
  };
  const { read, skip } = reading(getSearchModel, show, line.broke);
  const press = lineButton(line, {
    name: wording("label-settings-search"),
    home,
    now: () => now,
    local: () => local,
    asks: { download: downloadSearchModel, cancel: cancelSearchDownload, remove: removeSearchModel },
    took: (model) => {
      skip();
      show(model);
    },
    // Where the account has a provider, the picker is a real choice: while the kind is at one, or nothing is set up.
    pick: () => (away && (away.said || !local || now?.state === "absent") ? away.change : null),
  });
  /** The dialog of this computer's model, in first run's step 2. */
  const open = () => {
    if (!local || !now) return;
    shown = modelDialog(
      home(),
      wording("label-settings-search"),
      wording("search-setup-on-this-computer-download", { name: wording("search-model-name"), bytes: bytes(now.size) }),
      wording("search-setup-the-librarys-search-then"),
      now,
      dialogSays,
      { Download: downloadSearchModel, Cancel: cancelSearchDownload, Remove: removeSearchModel },
      (model) => {
        skip();
        show(model);
      },
      () => (shown = null),
    );
  };
  if (firstRun) line.open.onclick = open;
  read();
  const at = (said: string | null, change: (() => void) | null) => {
    away = change && { said, change };
    if (now) show(now);
  };
  return { node: line.node, read, model: () => now, at, local: press.start };
}
