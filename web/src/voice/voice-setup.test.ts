// What the line "Voice" and its dialog say of the voice in each of its states; in first run, the download's size
// on this computer's account alone (the account and the server stand-ins, `./account`, `./api/client`).
import { describe, expect, onTestFinished, test, vi } from "vitest";
import { account } from "../account";
import { getSettings, getVoice, removeVoice } from "../api/client";
import type { Settings } from "../api/generated/Settings";
import type { VoiceModel } from "../api/generated/VoiceModel";
import { useLanguage } from "../language/language";
import { dialogSays, lineSays, voiceLine } from "./voice-setup";

vi.mock("../account", () => ({ account: vi.fn() }));
vi.mock("../api/client", () => ({ getSettings: vi.fn(), getVoice: vi.fn(), downloadVoice: vi.fn(), cancelVoiceDownload: vi.fn(), removeVoice: vi.fn() }));

const voices = [
  { id: "alba", name: "Alba", language: "en", set: "Alba MacKenna", license: "CC BY 4.0", credit: { kind: "acted_by" as const, name: "Alba MacKenna" }, own: false },
  { id: "marius", name: "Marius", language: "en", set: "Voice donations", license: "CC0", credit: { kind: "donated" as const }, own: false },
];
const model = (state: VoiceModel["state"], more: Partial<VoiceModel> = {}): VoiceModel => ({
  size: 192_406_993,
  state,
  done: 0,
  failure: null,
  rate: 24_000,
  voices,
  languages: [],
  reads_in: "English",
  at_provider: false,
  ...more,
});

describe("the voice", () => {
  test("not set up, the line says its download's size and its button sets it up; first run says the voice and what \"Confirm\" downloads", () => {
    expect(lineSays(model("absent"), null)).toEqual({ says: "Not set up · 183.5 MB download", action: "Set up" });
    expect(lineSays(model("absent"), "marius", "confirm")).toEqual({ says: "Reads replies aloud · Marius (English) · 183.5 MB download", action: "Change" });
    expect(dialogSays(model("absent"))).toEqual({ state: "Not downloaded", action: "Download" });
  });

  test("while it downloads the line says how far in whole hundredths and its button cancels", () => {
    const downloading = model("downloading", { done: 192_406_993 * 0.649 });
    expect(lineSays(downloading, null)).toEqual({ says: "Downloading 64%", action: "Cancel" });
    expect(dialogSays(downloading)).toEqual({ state: "64%", action: "Cancel" });
  });

  test("ready, the line names the voice chosen, the first until one is, and leads to Settings > Voices", () => {
    expect(lineSays(model("ready"), null)).toMatchObject({ says: "Ready · Alba · English", action: "Remove", to: "#/settings/voices" });
    expect(lineSays(model("ready"), "marius").says).toBe("Ready · Marius · English");
    expect(lineSays(model("ready"), "gone").says).toBe("Ready · Alba · English");
    expect(dialogSays(model("ready"))).toEqual({ state: "Ready", action: null });
  });

  test("the voice's language is named in the app's language", () => {
    onTestFinished(() => useLanguage("en"));
    useLanguage("de", "");
    expect(lineSays(model("ready"), null).says).toMatch(/Alba · Englisch$/);
  });
});

test("in first run another account's line says nothing of a download, as only this computer's account downloads", async () => {
  vi.mocked(getVoice).mockResolvedValue(model("absent"));
  vi.mocked(getSettings).mockResolvedValue({ voice: "marius" } as Settings);
  const says = async (local: boolean) => {
    vi.mocked(account).mockResolvedValue({ local } as Awaited<ReturnType<typeof account>>);
    const line = voiceLine(() => document.body, { changed: () => {} });
    line.read();
    await new Promise((settle) => setTimeout(settle, 10));
    return line.node.querySelector(".item-text > .meta")!.textContent;
  };
  expect(await says(true)).toMatch(/download$/);
  expect(await says(false)).not.toMatch(/download/);
});

test("in Settings a ready voice's button reads Remove, asks first, and the answer's absent model reads Not set up", async () => {
  vi.mocked(getVoice).mockResolvedValue(model("ready"));
  vi.mocked(getSettings).mockResolvedValue({ voice: "marius" } as Settings);
  vi.mocked(account).mockResolvedValue({ local: true } as Awaited<ReturnType<typeof account>>);
  vi.mocked(removeVoice).mockResolvedValue(model("absent"));
  const line = voiceLine(() => document.body);
  line.read();
  const settle = () => new Promise((done) => setTimeout(done, 10));
  await settle();
  const button = line.node.querySelector<HTMLButtonElement>("button")!;
  expect(button.textContent).toBe("Remove");
  button.click();
  await settle();
  expect(removeVoice).not.toHaveBeenCalled();
  document.querySelector<HTMLButtonElement>("dialog .btn-danger-fill")!.click();
  await settle();
  expect(removeVoice).toHaveBeenCalledTimes(1);
  expect(line.node.querySelector(".item-text > .meta")!.textContent).toMatch(/^Not set up · .* download$/);
  expect(button.textContent).toBe("Set up");
});

test("on an account not on this computer, with a provider at hand, Voice's button reads Change and opens the picker, whatever the model's state", async () => {
  for (const state of ["absent", "downloading", "ready"] as const) {
    vi.mocked(getVoice).mockResolvedValue(model(state));
    vi.mocked(getSettings).mockResolvedValue({ voice: "marius" } as Settings);
    vi.mocked(account).mockResolvedValue({ local: false } as Awaited<ReturnType<typeof account>>);
    const line = voiceLine(() => document.body);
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
