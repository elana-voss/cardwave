// Dictation's model: the line "Dictation", the last of the settings' group Models: "Not set up · [size] download",
// "Downloading n%", "Ready · [model]" (Whisper large-v3-turbo, which runs on this computer's graphics card) and its one
// button, Set up, Cancel or Remove by the state, with no dialog (`lineButton`, `downloaded.ts`); Remove asks first.
//
// `dictationLine` makes the line; its `read` asks the server anew, on the event `dictation` and when the server is
// heard again; a reading answered late is not taken (`reading`). The model serves every account, so only this
// computer's account has the button.
import { account } from "../account";
import { cancelDictationDownload, downloadDictation, getDictation, removeDictation } from "../api/client";
import type { DictationModel } from "../api/generated/DictationModel";
import { bytes } from "../format";
import { lineButton, modelLine, percent, reading } from "../models/downloaded";
import { wording } from "../language/language";

/** What the line says of the model under its name, and its button. */
export function lineSays(model: DictationModel): { says: string; action: string } {
  if (model.state === "absent") return { says: wording("downloaded-not-set-up", { size: bytes(model.size) }), action: wording("downloaded-set-up") };
  if (model.state === "downloading") return { says: wording("voice-setup-downloading", { percent: String(percent(model)) }), action: wording("voices-cancel") };
  return { says: wording("downloaded-ready", { name: model.name }), action: wording("downloaded-remove") };
}

/** The line "Dictation", with the dialog it opens in the screen `home` gives. */
export function dictationLine(home: () => HTMLElement): { node: HTMLElement; read(): void } {
  const line = modelLine(wording("label-settings-dictation"));
  let local = false;
  let now: DictationModel | null = null;
  const show = (model: DictationModel) => {
    now = model;
    const { says, action } = lineSays(model);
    line.set(says, action, model.failure);
    line.open.hidden = !local;
  };
  void account().then((who) => {
    local = who.local;
    if (now) show(now);
  }, () => {});
  line.open.hidden = true;
  const { read, skip } = reading(getDictation, show, line.broke);
  lineButton(line, {
    name: wording("label-settings-dictation"),
    home,
    now: () => now,
    local: () => local,
    asks: { download: downloadDictation, cancel: cancelDictationDownload, remove: removeDictation },
    took: (model) => {
      skip();
      show(model);
    },
    pick: () => null,
  });
  read();
  return { node: line.node, read };
}
