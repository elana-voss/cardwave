import { describe, expect, it, vi } from "vitest";
import { changeSettings, getProviderList, getSettings, getSampling, setSampling } from "../api/client";
import { describeCost, describingSays, fairCopyGroup, plainGroup, samplingPart, SAMPLING, valueOf } from "./advanced";

vi.mock("../api/client", () => ({ getSampling: vi.fn(), setSampling: vi.fn(), getSettings: vi.fn(), changeSettings: vi.fn(), getProviderList: vi.fn(async () => ({ providers: [], kinds: [] }) as never) }));

const of = (key: string) => SAMPLING.find((value) => value.key === key)!;

describe("the page Advanced", () => {
  it("says that describing all again was stopped part way, not that every character is described", () => {
    const again = { characters: 4, waiting: 0, done: 2, failed: 0, failure: null, stopped: true };
    expect(describingSays({ waiting: 0, left: 0, failed: 0, failure: null }, again)).toBe("Stopped at 2 of 4 described again");
    // A full run that a character came after, or describing the cards running, is not told as stopped.
    expect(describingSays({ waiting: 0, left: 1, failed: 0, failure: null }, { ...again, stopped: false })).not.toContain("Stopped");
    expect(describingSays({ waiting: 3, left: 3, failed: 0, failure: null }, again)).not.toContain("Stopped");
  });

  it("says what describing the characters not yet described costs, and nothing while it runs or with none left", () => {
    expect(describeCost({ waiting: 0, left: 503, failed: 0, failure: null })).toBe("Cards to read: 503");
    expect(describeCost({ waiting: 3, left: 3, failed: 0, failure: null })).toBe("");
    expect(describeCost({ waiting: 0, left: 0, failed: 0, failure: null })).toBe("");
  });

  it("keeps a value as typed only where it is a number in its range", () => {
    expect(valueOf("0.7", of("temperature"))).toBe(0.7);
    expect(valueOf(" 0,7 ", of("temperature"))).toBe(0.7);
    expect(valueOf("", of("temperature"))).toBeNull();
    expect(valueOf("2.5", of("temperature"))).toBeUndefined();
    expect(valueOf("abc", of("top_p"))).toBeUndefined();
    expect(valueOf("−1.5", of("presence_penalty"))).toBe(-1.5);
    expect(valueOf("3.5", of("seed"))).toBeUndefined();
    expect(valueOf("1000", of("top_k"))).toBe(1000);
    expect(valueOf("0", of("top_k"))).toBe(0);
    expect(valueOf("1001", of("top_k"))).toBeUndefined();
    expect(valueOf("3.5", of("top_k"))).toBeUndefined();
    expect(valueOf("0.1", of("min_p"))).toBe(0.1);
    expect(valueOf("1.1", of("min_p"))).toBeUndefined();
    expect(valueOf("256", of("context_size"))).toBeUndefined();
    expect(valueOf("8192", of("context_size"))).toBe(8192);
  });

  it("takes no comma or point in a whole number, which would cut 1,000 to 1", () => {
    expect(valueOf("1,000", of("top_k"))).toBeUndefined();
    expect(valueOf("1.000", of("top_k"))).toBeUndefined();
    expect(valueOf("4,000", of("seed"))).toBeUndefined();
    expect(valueOf("−7", of("seed"))).toBe(-7);
  });

  it("keeps the sampling fields shut until the stored values have been read, so a value typed does not clear the others", async () => {
    vi.mocked(getSampling).mockRejectedValueOnce(new Error("not reached"));
    const part = samplingPart();
    const inputs = () => [...part.node.querySelectorAll("input")];
    await part.read();
    expect(inputs().every((input) => input.disabled)).toBe(true);
    vi.mocked(getSampling).mockResolvedValueOnce({ context_size: 8192, temperature: 0.7, top_p: null, top_k: null, min_p: null, frequency_penalty: null, presence_penalty: null, seed: null });
    await part.read();
    expect(inputs().some((input) => input.disabled)).toBe(false);
    expect(inputs()[1].value).toBe("0.7");
  });

  it("says in red that Top K is a whole number in its range, and does not keep the wrong one", async () => {
    const kept = { context_size: null, temperature: null, top_p: null, top_k: 40, min_p: 0.1, frequency_penalty: null, presence_penalty: null, seed: null };
    vi.mocked(getSampling).mockResolvedValueOnce(kept);
    vi.mocked(setSampling).mockResolvedValue(kept);
    const part = samplingPart();
    await part.read();
    const topK = part.node.querySelector<HTMLInputElement>("input[name=top_k]")!;
    expect(topK.value).toBe("40");
    topK.value = "3.5";
    topK.dispatchEvent(new Event("input"));
    expect(topK.classList.contains("wrong")).toBe(true);
    expect(part.node.textContent).toContain("A whole number from 0 to 1000");
    expect(setSampling).toHaveBeenCalledWith(kept);
  });

  it("saves the text of \"Chat without a character\" when the page is left with the field still in focus", async () => {
    vi.mocked(getSettings).mockResolvedValue({ plain_prompt: "old" } as never);
    vi.mocked(changeSettings).mockResolvedValue({ plain_prompt: "new" } as never);
    const part = plainGroup();
    await vi.waitFor(() => expect(part.node.querySelector("textarea")!.disabled).toBe(false));
    part.node.querySelector("textarea")!.value = "new";
    part.left();
    await vi.waitFor(() => expect(changeSettings).toHaveBeenCalledWith({ plain_prompt: "new" }));
  });

  it("names the chat model in use in the Sampling line by its name, not its id, and says \"once one is set\" while none is", async () => {
    vi.mocked(getSampling).mockResolvedValue({ context_size: null, temperature: null, top_p: null, top_k: null, min_p: null, frequency_penalty: null, presence_penalty: null, seed: null });
    vi.mocked(getProviderList).mockResolvedValueOnce({ providers: [{ id: 1, name: "Tide" }], kinds: [{ kind: "chat", provider_id: 1, model: "tide-1" }] } as never);
    const named = samplingPart();
    await named.read();
    await vi.waitFor(() => expect(named.node.textContent).toContain("For the chat model in use, Tide 1."));
    expect(named.node.textContent).not.toContain("tide-1");
    const none = samplingPart();
    await none.read();
    await vi.waitFor(() => expect(none.node.textContent).toContain("For the chat model in use, once one is set."));
  });

  it("stores the switch of Tighter prose as fair_copy, and its editing model line says it is the chat model until one is picked", async () => {
    vi.mocked(getSettings).mockResolvedValue({ fair_copy: false } as never);
    vi.mocked(changeSettings).mockResolvedValue({ fair_copy: true } as never);
    vi.mocked(getProviderList).mockResolvedValue({ providers: [{ id: 1, name: "Tide" }], kinds: [{ kind: "chat", provider_id: 1, model: "tide-1" }] } as never);
    const part = fairCopyGroup();
    const toggle = part.node.querySelector<HTMLInputElement>("input[type=checkbox]")!;
    await vi.waitFor(() => expect(toggle.disabled).toBe(false));
    expect(toggle.checked).toBe(false);
    toggle.checked = true;
    toggle.dispatchEvent(new Event("change"));
    await vi.waitFor(() => expect(changeSettings).toHaveBeenCalledWith({ fair_copy: true }));
    await vi.waitFor(() => expect(part.node.textContent).toContain("Same as the chat model"));
  });

  it("says why both the switch and the model lines of Tighter prose could not be read, the one beside the other", async () => {
    let settingsFail!: (error: Error) => void;
    let listFail!: (error: Error) => void;
    vi.mocked(getSettings).mockReturnValueOnce(new Promise((_, fail) => (settingsFail = fail)) as never);
    vi.mocked(getProviderList).mockReturnValueOnce(new Promise((_, fail) => (listFail = fail)) as never);
    const part = fairCopyGroup();
    settingsFail(new Error("settings gone"));
    await vi.waitFor(() => expect(part.node.textContent).toContain("Settings gone"));
    listFail(new Error("list gone"));
    await vi.waitFor(() => expect(part.node.textContent).toContain("List gone"));
    expect(part.node.textContent).toContain("Settings gone");
  });
});
