// "Play as this character": the persona's description (modes, macros), what is sent, the picture's fallback, Undo.
import { beforeEach, expect, test, vi } from "vitest";
import { changePersona, createPersona, setPersonaPicture } from "../api/client";
import type { EditCharacter } from "../api/generated/EditCharacter";
import { smallPictureAt } from "../art";
import { announce } from "../dom";
import { useLanguage } from "../language/language";
import type { Card } from "./card-page";
import { personaDescription, playAs, playAsItem } from "./play-as";

vi.mock("../api/client", () => ({
  cardImageUrl: (version: number) => `/card/${version}`,
  createPersona: vi.fn(async (persona: { name: string }) => ({ id: 7, name: persona.name })),
  changePersona: vi.fn(async () => undefined),
  setPersonaPicture: vi.fn(async () => undefined),
}));
vi.mock("../art", () => ({ smallPictureAt: vi.fn() }));
vi.mock("../dom", () => ({ announce: vi.fn() }));
vi.mock("./card-page", () => ({ SHOWN: 0 }));

const described = (...texts: [string, string[]?][]) =>
  ({ name: "Elena", description: texts.map(([text, modes]) => ({ reference: null, text, modes })) }) as unknown as EditCharacter;

beforeEach(() => {
  useLanguage("en");
  vi.clearAllMocks();
});

test("the description is the texts of no mode, else the first", () => {
  expect(personaDescription(described(["Tall."], ["At work.", ["work"]], [" "], ["Red hair.", []]))).toBe("Tall.\n\nRed hair.");
  expect(personaDescription(described(["At work.", ["work"]], ["At home.", ["home"]]))).toBe("At work.");
  expect(personaDescription(described())).toBe("");
});

test("in one pass the character's macros become the name and the user's the other one's", () => {
  expect(personaDescription(described(["{{char}} loves {{user}}; {{ Char }}, {{BOT }}, {{ USER}}, {{charname}}"]))).toBe("Elena loves {{char}}; Elena, Elena, {{char}}, {{charname}}");
  expect(personaDescription({ ...described(["{{char}}!"]), name: "$& {{user}}" })).toBe("$& {{user}}!");
});

test("the persona is sent the name, the description and the picture, and Undo puts it in the Trash", async () => {
  const picture = new Blob(["a"]);
  vi.mocked(smallPictureAt).mockResolvedValueOnce(picture);
  await playAs(described(["{{char}} sings."]), "/avatar", 3);
  expect(createPersona).toHaveBeenCalledWith({ name: "Elena", description: "Elena sings." });
  expect(vi.mocked(smallPictureAt).mock.calls).toEqual([["/avatar"]]);
  expect(setPersonaPicture).toHaveBeenCalledWith(7, picture);
  const [text, undo] = vi.mocked(announce).mock.calls[0];
  expect(text).toBe("“Elena” is now one of your personas.");
  await undo!();
  expect(changePersona).toHaveBeenCalledWith(7, { trashed: true });
});

test("an avatar that cannot be read gives way to the card's picture, and without one the persona has none", async () => {
  vi.mocked(smallPictureAt).mockResolvedValue(null);
  await playAs(described(), "/avatar", 3);
  expect(vi.mocked(smallPictureAt).mock.calls).toEqual([["/avatar"], ["/card/3"]]);
  expect(setPersonaPicture).not.toHaveBeenCalled();
  expect(announce).toHaveBeenCalledTimes(1);
});

test("a picture the server refuses leaves the persona, told with the failure", async () => {
  vi.mocked(smallPictureAt).mockResolvedValueOnce(new Blob(["a"]));
  vi.mocked(setPersonaPicture).mockRejectedValueOnce(new Error("refused"));
  await expect(playAs(described(), "/avatar", 3)).rejects.toThrow("refused");
  expect(announce).toHaveBeenCalledTimes(1);
});

test("a macro with an argument, which the server takes too, is written anew as well", () => {
  expect(personaDescription(described(["{{char:}} {{bot::x}} {{User x}}, {{char x:y}}"]))).toBe("Elena Elena {{char}}, {{char x:y}}");
});

test("a name longer than a persona's is cut to its 64 letters, counted as signs", async () => {
  vi.mocked(smallPictureAt).mockResolvedValue(null);
  await playAs({ ...described(), name: ` ${"🌊".repeat(70)}` }, "/avatar", 3);
  expect(createPersona).toHaveBeenCalledWith({ name: "🌊".repeat(64), description: "" });
});

test("the line takes the picture of the version that a save still waiting makes", async () => {
  vi.mocked(smallPictureAt).mockResolvedValue(null);
  const detail = (avatar_url: string, version_id: number) => ({ card: { version_id }, characters: [{ avatar_url }] });
  const c = { edit: { characters: [described()] }, detail: detail("/old", 3), attempt: (action: () => Promise<void>) => action() } as unknown as Card;
  c.queue = Promise.resolve().then(() => void (c.detail = detail("/new", 4) as unknown as Card["detail"]));
  await playAsItem(c).action!();
  expect(vi.mocked(smallPictureAt).mock.calls).toEqual([["/new"], ["/card/4"]]);
});
