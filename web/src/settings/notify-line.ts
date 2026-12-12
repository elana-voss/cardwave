// Settings' line "Notifications": the switch of the setting `notifications`, on at first, which turns off the system's
// notifications of chat/notify.ts; in the desktop app alone, as a page opened from another device gets none. Under it,
// while Windows shows none of them (desktop/src/notify.rs, `windows_notifications`: "app", "all" or "policy"), a line
// that says why, with a button to Windows' page of notifications but where the organization turned them off; asked
// when Settings opens and each time the window gets the focus back, until Settings is left (its `left`, which calls
// this line's). Elsewhere than Windows the app answers none.
import { getSettings } from "../api/client";
import { desktop, inDesktop } from "../desktop";
import { el, item, noticeBox, oneAtATime } from "../dom";
import { wording } from "../language/language";
import { lineFiller, settingSwitch } from "./setting-lines";

/** Why Windows shows none of the app's notifications, as the desktop app tells it. */
export type WindowsBlock = "app" | "all" | "policy";

/** The line, with the notice its switch says a failure in, and the line of Windows' setting; in the desktop app alone. `left` stops the asking. */
export function notifyLine(): { notice: HTMLElement; line: HTMLElement; windows: HTMLElement; left(): void } | null {
  if (!inDesktop()) return null;
  const notice = noticeBox();
  const toggle = settingSwitch(oneAtATime(notice), wording("notify-switch"), (s) => s.notifications, (on) => ({ notifications: on }));
  lineFiller(notice)(getSettings, toggle.show)();
  const windows = windowsLine();
  return { notice, line: item(wording("notify-switch"), wording("notify-switch-about"), toggle.toggle), windows: windows.line, left: windows.left };
}

/** The line of Windows' setting, hidden while the notifications show; asked now and at each focus of the window until `left`. */
function windowsLine(): { line: HTMLElement; left(): void } {
  const line = el("div", { className: "item", hidden: true });
  const ask = () => {
    // A desktop app that cannot tell shows no line.
    void (desktop("windows_notifications") as Promise<WindowsBlock | null | undefined>)
      .then((block) => showBlock(line, block ?? null))
      .catch(() => showBlock(line, null));
  };
  window.addEventListener("focus", ask);
  ask();
  return { line, left: () => window.removeEventListener("focus", ask) };
}

/** Fills `line` with what `block` says, or hides it where there is none. */
export function showBlock(line: HTMLElement, block: WindowsBlock | null): void {
  line.hidden = block === null;
  if (block === null) return line.replaceChildren();
  const open = el("button", { type: "button", className: "textbtn", onclick: () => void desktop("open_windows_notifications").catch(() => undefined) /* nothing to tell where Windows' own page does not open */ }, wording("notify-windows-open"));
  const says = { app: () => wording("notify-windows-app"), all: () => wording("notify-windows-all"), policy: () => wording("notify-windows-policy") }[block];
  line.replaceChildren(el("span", { className: "meta" }, says()), block === "policy" ? "" : open);
}
