// Settings' line "Notifications": its switch shows what the server holds, and only the desktop app has it; under it the
// line of Windows' setting says why none show, with its button but by policy, and is gone while they show.
import { expect, test, vi } from "vitest";
import { getSettings } from "../api/client";
import { desktop, inDesktop } from "../desktop";
import { notifyLine } from "./notify-line";

vi.mock("../api/client", () => ({ getSettings: vi.fn(), changeSettings: vi.fn() }));
vi.mock("../desktop", () => ({ inDesktop: vi.fn(), desktop: vi.fn() }));

const settle = () => new Promise((done) => setTimeout(done, 0));

test("the switch shows what the server holds, and is in the desktop app alone", async () => {
  vi.mocked(getSettings).mockResolvedValue({ notifications: true } as never);
  vi.mocked(desktop).mockResolvedValue(null);
  vi.mocked(inDesktop).mockReturnValue(true);
  const { line } = notifyLine()!;
  await settle();
  expect(line.textContent).toContain("Notifications");
  expect(line.querySelector("input")!.checked).toBe(true);
  vi.mocked(inDesktop).mockReturnValue(false);
  expect(notifyLine()).toBeNull();
});

test("Windows' setting: why none show, its button but by policy, and none while they show or it cannot tell", async () => {
  vi.mocked(getSettings).mockResolvedValue({ notifications: true } as never);
  vi.mocked(inDesktop).mockReturnValue(true);
  const told = async (answer: Promise<unknown>) => {
    vi.mocked(desktop).mockReturnValue(answer as never);
    const { windows } = notifyLine()!;
    await settle();
    return { hidden: windows.hidden, text: windows.querySelector(".meta")?.textContent, button: windows.querySelector("button")?.textContent };
  };
  expect(await told(Promise.resolve("app"))).toEqual({ hidden: false, text: "Windows has notifications turned off for Cardwave.", button: "Open Windows settings" });
  expect(await told(Promise.resolve("all"))).toEqual({ hidden: false, text: "Windows has notifications turned off for all apps.", button: "Open Windows settings" });
  expect(await told(Promise.resolve("policy"))).toEqual({ hidden: false, text: "Your organization has turned off notifications on this computer.", button: undefined });
  for (const none of [() => Promise.resolve(null), () => Promise.resolve(undefined), () => Promise.reject(new Error("no"))]) {
    expect(await told(none())).toEqual({ hidden: true, text: undefined, button: undefined });
  }
});

test("asked again when the window gets the focus back, and the button opens Windows' page", async () => {
  vi.mocked(getSettings).mockResolvedValue({ notifications: true } as never);
  vi.mocked(inDesktop).mockReturnValue(true);
  vi.mocked(desktop).mockResolvedValue("app");
  const { windows } = notifyLine()!;
  document.body.append(windows);
  await settle();
  windows.querySelector("button")!.click();
  expect(desktop).toHaveBeenCalledWith("open_windows_notifications");
  vi.mocked(desktop).mockResolvedValue(null);
  window.dispatchEvent(new Event("focus"));
  await settle();
  expect(windows.hidden).toBe(true);
  windows.remove();
});
