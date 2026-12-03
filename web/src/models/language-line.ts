// The line "Language the AI writes in" (the board "Settings", its group Language; first run's step 2 has it too):
// the app's field of the languages the server knows, the account's chosen, stored at once when another is taken,
// and in grey that it follows "Language of the app" until changed (the server's `language_chosen`). `notice` says why it was not read or not stored.
import { changeSettings, getSettings, listLanguages } from "../api/client";
import { setOff } from "../off";
import type { Language } from "../api/generated/Language";
import { aboutChoice, el, failure, item, noticeBox, reason, selectField } from "../dom";
import { LABELS } from "../setting-labels";
import { languageName, wording } from "../language/language";

export function languageLine(): { node: HTMLElement; notice: HTMLElement; read(): void } {
  const notice = noticeBox();
  let saving = Promise.resolve();
  /** The language the server holds, as last read or stored. */
  let stored = "";
  const take = (code: string) =>
    void (saving = saving.then(async () => {
      notice.replaceChildren();
      try {
        const settings = await changeSettings({ language: code });
        stored = settings.language;
        field.value = stored;
        say(settings.language_chosen);
      } catch (error) {
        field.value = stored;
        notice.replaceChildren(failure(reason(error)));
      }
    }));
  const about = el("span", { className: "meta" }, wording("language-line-follows-the-app"));
  const say = (chosen: boolean) => (about.textContent = aboutChoice(chosen, wording("language-line-follows-the-app")));
  const field = selectField([], "", take, { ariaLabel: wording("label-settings-language"), wide: true });
  setOff(field.field, wording("off-wait"));
  // The languages once they were read; a reading that failed is tried again at the next.
  let languages: Promise<Language[]> | null = null;
  const read = () =>
    void Promise.all([(languages ??= listLanguages()), getSettings()]).then(
      ([all, settings]) => {
        field.offer(all.map((one) => ({ value: one.code, label: languageName(one.code, one.name) })));
        stored = settings.language;
        field.value = stored;
        say(settings.language_chosen);
        setOff(field.field, null);
        notice.replaceChildren();
      },
      (error: unknown) => {
        languages = null;
        notice.replaceChildren(failure(reason(error)));
      },
    );
  read();
  const node = item(LABELS.settings.language, about, field.node);
  return { node, notice, read };
}
