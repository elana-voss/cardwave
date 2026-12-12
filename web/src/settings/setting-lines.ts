// Parts of a settings line shared by Settings and Settings › Advanced: `settingSwitch`, the switch of a setting
// of the server's that is on or off, and `lineFiller`, which fills a line of a group by itself. An experimental
// feature's switch sends that feature alone (`experimental` of `changeSettings`), which the server merges into the rest.
import { changeSettings } from "../api/client";
import type { ChangeSettings } from "../api/generated/ChangeSettings";
import { setFieldOff } from "../off";
import type { Settings } from "../api/generated/Settings";
import { latest, switchBox, type oneAtATime } from "../dom";

/**
 * The switch of a setting that is on or off, which `of` reads from the settings and `to` changes (as text-line.ts takes them); it cannot be pressed until `show` has shown what the server holds,
 * nor while its change is on its way, so it never shows what the server does not hold.
 */
export function settingSwitch(attempt: ReturnType<typeof oneAtATime>, label: string, of: (settings: Settings) => boolean, to: (on: boolean) => ChangeSettings) {
  const toggle = setFieldOff(switchBox({ ariaLabel: label }), true);
  toggle.onchange = () => {
    // The runner drops an action while another of its own runs, saying only `false`; the switch goes back then.
    let ran = false;
    void attempt(async () => {
      ran = true;
      setFieldOff(toggle, true);
      try {
        toggle.checked = of(await changeSettings(to(toggle.checked)));
      } catch (error) {
        toggle.checked = !toggle.checked;
        throw error;
      } finally {
        setFieldOff(toggle, false);
      }
    }).then((done) => {
      if (!done && !ran) toggle.checked = !toggle.checked;
    });
  };
  const show = (settings: Settings) => {
    toggle.checked = of(settings);
    setFieldOff(toggle, false);
  };
  return { toggle, show };
}

/**
 * Fills a line of a group by itself: one that cannot be filled does not hold up the others, and says why in
 * `notice`, beside what the others say there (`latest`, `beside`). Answers the line's reading, which reads nothing
 * until called; an answer to a call before the last is not shown.
 */
export function lineFiller(notice: HTMLElement) {
  return <T>(read: () => Promise<T>, show: (answer: T) => void): (() => void) => {
    const reading = latest(notice, read, show, undefined, true);
    // `latest` handles every failure itself; its promise only says the reading is over.
    return () => void reading();
  };
}
