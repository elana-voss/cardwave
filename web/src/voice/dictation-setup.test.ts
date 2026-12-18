// What the line "Dictation" says of dictation's model in each of its states.
import { describe, expect, test, vi } from "vitest";
import type { DictationModel } from "../api/generated/DictationModel";
import { lineSays } from "./dictation-setup";

vi.mock("../api/client", () => ({}));

const model = (state: DictationModel["state"], done = 0): DictationModel => ({ name: "Whisper large-v3-turbo", size: 2_520_744_288, state, done, failure: null });

describe("dictation's model", () => {
  test("is set up, cancelled while it downloads and removed once ready, all from the line", () => {
    expect(lineSays(model("absent"))).toEqual({ says: "Not set up · 2.3 GB download", action: "Set up" });
    expect(lineSays(model("downloading", 1_260_372_144))).toEqual({ says: "Downloading 50%", action: "Cancel" });
    expect(lineSays(model("ready"))).toEqual({ says: "Ready · Whisper large-v3-turbo", action: "Remove" });
  });
});
