// What the line "Search" and its dialog say of the search model in each of its states; in first run, the
// download's size on this computer's account alone (the account and the server stand-ins).
import { describe, expect, test, vi } from "vitest";
import { account } from "../account";
import { getSearchModel } from "../api/client";
import type { SearchModel } from "../api/generated/SearchModel";
import { dialogSays, lineSays, searchLine } from "./search-setup";

vi.mock("../account", () => ({ account: vi.fn() }));
vi.mock("../api/client", () => ({ getSearchModel: vi.fn(), downloadSearchModel: vi.fn(), cancelSearchDownload: vi.fn(), removeSearchModel: vi.fn() }));

const model = (state: SearchModel["state"], more: Partial<SearchModel> = {}): SearchModel => ({
  name: "bge-m3",
  size: 634_553_760,
  state,
  done: 0,
  failure: null,
  left: 0,
  ...more,
});

describe("the search model", () => {
  test("not set up, the line says its download's size and its button sets it up; first run says what \"Confirm\" downloads", () => {
    expect(lineSays(model("absent"))).toEqual({ says: "Not set up · 605.2 MB download", action: "Set up" });
    expect(lineSays(model("absent"), "confirm")).toEqual({ says: "Finds characters by what they are about · 605.2 MB download · recommended", action: "Change" });
  });

  test("while it downloads the line says how far in whole hundredths and its button cancels", () => {
    expect(lineSays(model("downloading", { done: 634_553_760 * 0.649 }))).toEqual({ says: "Downloading 64%", action: "Cancel" });
  });

  test("ready, it says how much of everything it has yet to read, and its button removes it", () => {
    expect(lineSays(model("ready", { left: 12 }))).toEqual({ says: "Ready · Finds characters by what they are about · reading, 12 left", action: "Remove" });
    expect(lineSays(model("ready"))).toEqual({ says: "Ready · Finds characters by what they are about", action: "Remove" });
  });

  test("the dialog of first run says its state and its one button", () => {
    expect(dialogSays(model("absent"))).toEqual({ state: "Not downloaded", action: "Download" });
    expect(dialogSays(model("downloading", { done: 634_553_760 * 0.649 }))).toEqual({ state: "64%", action: "Cancel" });
    expect(dialogSays(model("ready", { left: 12 }))).toEqual({ state: "Reading · 12 left", action: "Remove" });
    expect(dialogSays(model("ready"))).toEqual({ state: "Ready", action: "Remove" });
  });
});

test("in first run another account's line says nothing of a download, as only this computer's account downloads", async () => {
  vi.mocked(getSearchModel).mockResolvedValue(model("absent"));
  const says = async (local: boolean) => {
    vi.mocked(account).mockResolvedValue({ local } as Awaited<ReturnType<typeof account>>);
    const line = searchLine(() => document.body, { changed: () => {} });
    line.read();
    await new Promise((settle) => setTimeout(settle, 10));
    return line.node.querySelector(".item-text > .meta")!.textContent;
  };
  expect(await says(true)).toBe("Finds characters by what they are about · 605.2 MB download · recommended");
  expect(await says(false)).not.toMatch(/download/);
});

test("on an account not on this computer, with a provider at hand, the line's button reads Change and opens the picker, whatever the model's state", async () => {
  for (const state of ["absent", "downloading", "ready"] as const) {
    vi.mocked(getSearchModel).mockResolvedValue(model(state));
    vi.mocked(account).mockResolvedValue({ local: false } as Awaited<ReturnType<typeof account>>);
    const line = searchLine(() => document.body);
    const change = vi.fn();
    line.at(null, change);
    line.read();
    await new Promise((settle) => setTimeout(settle, 10));
    const button = line.node.querySelector("button")!;
    expect([state, button.textContent, button.hidden]).toEqual([state, "Change", false]);
    button.click();
    expect(change).toHaveBeenCalledTimes(1);
  }
});
