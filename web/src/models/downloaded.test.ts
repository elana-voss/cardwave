// The settings' lines of a downloaded model: the button acts by the state in one click (Set up downloads, Cancel
// stops, Remove asks first), and a line shows its failure or its progress, never both.
import { describe, expect, test, vi } from "vitest";
import { type Asks, lineButton, modelLine, reading } from "./downloaded";

type Model = { state: string; done: number; size: number; failure: null };
const model = (state: string): Model => ({ state, done: 0, size: 10, failure: null });

function made(state: string, pick: (() => void) | null = null) {
  const line = modelLine("Search");
  document.body.replaceChildren(line.node);
  line.set("", "Set up", null);
  let now: Model = model(state);
  const asks: Asks<Model> = {
    download: vi.fn(async () => model("downloading")),
    cancel: vi.fn(async () => model("absent")),
    remove: vi.fn(async () => model("absent")),
  };
  const took = vi.fn((next: Model) => (now = next));
  const { start } = lineButton(line, { name: "Search", home: () => document.body, now: () => now, local: () => true, asks, took, pick: () => pick });
  return { line, asks, took, start };
}
const settle = () => new Promise((done) => setTimeout(done, 0));

describe("a settings' line's button", () => {
  test("downloads in one click, with no dialog, where nothing is set up", async () => {
    const { line, asks, took } = made("absent");
    line.open.click();
    await settle();
    expect(asks.download).toHaveBeenCalledTimes(1);
    expect(took).toHaveBeenCalledWith(model("downloading"));
    expect(document.querySelector("dialog")).toBeNull();
  });

  test("cancels the download that runs", async () => {
    const { line, asks } = made("downloading");
    line.open.click();
    await settle();
    expect(asks.cancel).toHaveBeenCalledTimes(1);
    expect(asks.download).not.toHaveBeenCalled();
  });

  test("removes a model that is ready only after the dialog's Remove", async () => {
    const { line, asks } = made("ready");
    line.open.click();
    await settle();
    expect(asks.remove).not.toHaveBeenCalled();
    document.querySelector<HTMLButtonElement>("dialog .btn-danger-fill")!.click();
    await settle();
    expect(asks.remove).toHaveBeenCalledTimes(1);
  });

  test("opens the picker where there is one to choose from, and starts nothing", async () => {
    const pick = vi.fn();
    const { line, asks } = made("absent", pick);
    line.open.click();
    await settle();
    expect(pick).toHaveBeenCalledTimes(1);
    expect(asks.download).not.toHaveBeenCalled();
  });

  test("`start`, from the picker's \"This computer\", downloads where nothing is there and nothing where it is", async () => {
    const absent = made("absent");
    absent.start();
    await settle();
    expect(absent.asks.download).toHaveBeenCalledTimes(1);
    const ready = made("ready");
    ready.start();
    await settle();
    expect(ready.asks.download).not.toHaveBeenCalled();
  });
});

describe("a line's failure and progress", () => {
  test("a failure takes the place of what the line said", () => {
    const line = modelLine("Search");
    line.set("Downloading 89%", "Cancel", null);
    expect(line.node.textContent).toContain("Downloading 89%");
    line.set("Downloading 89%", "Set up", { code: "download_failed", message: "x", params: {} } as never);
    expect(line.node.querySelector(".item-text .meta")!.textContent).toBe("");
    expect(line.wrong.textContent).not.toBe("");
  });

  test("a reading that failed leaves no progress beside its reason", async () => {
    const line = modelLine("Search");
    line.set("Downloading 89%", "Cancel", null);
    reading(() => Promise.reject(new Error("no answer")), () => {}, line.broke).read();
    await settle();
    expect(line.node.querySelector(".item-text .meta")!.textContent).toBe("");
    expect(line.wrong.textContent).toContain("No answer");
  });
});
