// A settings switch pressed while another change of its runner is on its way goes back, as nothing was sent;
// a line read again says only why its last reading failed.
import { expect, test, vi } from "vitest";
import { changeSettings } from "../api/client";
import { noticeBox, oneAtATime } from "../dom";
import { lineFiller, settingSwitch } from "./setting-lines";

vi.mock("../api/client", () => ({ changeSettings: vi.fn() }));

test("the second switch of a runner shows what the server holds when its change was dropped", async () => {
  let answer!: (settings: unknown) => void;
  vi.mocked(changeSettings).mockReturnValueOnce(new Promise((done) => (answer = done)) as never);
  const attempt = oneAtATime(noticeBox());
  const watch = settingSwitch(attempt, "Watch", (s) => s.card_folder.watch, (on) => ({ card_folder: { watch: on } }));
  const recycle = settingSwitch(attempt, "Recycle", (s) => s.card_folder.recycle, (on) => ({ card_folder: { recycle: on } }));
  const held = { card_folder: { watch: true, recycle: false } };
  watch.show({ card_folder: { watch: false, recycle: false } } as never);
  recycle.show(held as never);
  watch.toggle.checked = true;
  watch.toggle.dispatchEvent(new Event("change"));
  recycle.toggle.checked = true;
  recycle.toggle.dispatchEvent(new Event("change"));
  await Promise.resolve();
  await Promise.resolve();
  expect(recycle.toggle.checked).toBe(false);
  expect(changeSettings).toHaveBeenCalledTimes(1);
  answer(held);
  await vi.waitFor(() => expect(watch.toggle.disabled).toBe(false));
  expect(watch.toggle.checked).toBe(true);
});

test("a line read again says only why its last reading failed, and nothing once one succeeds", async () => {
  const notice = noticeBox();
  const answers = [false, false, true];
  const shown: boolean[] = [];
  const asked = async () => answers.shift() || Promise.reject(new Error("gone"));
  const read = lineFiller(notice)(asked, (answer: boolean) => shown.push(answer));
  read();
  await vi.waitFor(() => expect(notice.textContent).toContain("Gone"));
  read();
  await new Promise((done) => setTimeout(done, 0));
  expect(notice.childElementCount).toBe(1);
  read();
  await vi.waitFor(() => expect(shown).toEqual([true]));
  expect(notice.textContent).toBe("");
});
