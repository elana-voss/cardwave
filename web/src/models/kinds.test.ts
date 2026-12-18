import { describe, expect, it, vi } from "vitest";
import { unpickKind } from "../api/client";
import type { ProvidersView } from "../api/generated/ProvidersView";
import { picked } from "../test-support";
import { offeredFor, pickKind, providerName, says, type Catalogs } from "./kinds";

vi.mock("../api/client", async (real) => ({ ...(await real<object>()), unpickKind: vi.fn() }));

const model = (id: string, text: boolean, image: boolean, said = true) => ({ id, text, image, search: false, voice: false, thinks: false, said, name: null as string | null });
const models = [model("tide-1", true, false), model("paint-1", false, true), model("both-1", true, true)];

describe("the kinds of model", () => {
  it("offers a kind's models where the provider says their kinds, and all of them where it does not", () => {
    const said = { models, more: false, failed: null, workflows: null };
    expect(offeredFor("images", said).map((one) => one.id)).toEqual(["paint-1", "both-1"]);
    expect(offeredFor("background", said).map((one) => one.id)).toEqual(["tide-1", "both-1"]);
    const unsaid = model("tide-2", true, false, false);
    expect(offeredFor("images", { ...said, models: [...models, unsaid] }).map((one) => one.id)).toEqual(["paint-1", "both-1", "tide-2"]);
    const others = [{ ...model("embed-1", false, false), search: true }, { ...model("tts-1", false, false), voice: true }];
    const theirs = { ...said, models: [...models, ...others] };
    expect(offeredFor("search", theirs).map((one) => one.id)).toEqual(["embed-1"]);
    expect(offeredFor("voice", theirs).map((one) => one.id)).toEqual(["tts-1"]);
  });

  it("offers this computer's model for Search, the one in use first, ticked until a provider's is taken, and taking it takes the kind back", async () => {
    const view: ProvidersView = {
      providers: [{ id: 4, name: "OpenAI", own_name: null, base_url: "https://api.openai.com/v1", has_key: true, key_end: "4f2a", workflow: null, folder: null }],
      kinds: [picked("search", 4, "embed-1")],
      own: [{ kind: "search", model: "bge-m3" }],
    };
    const lists: Catalogs = {
      of: () => ({ models: [{ ...model("embed-1", false, false), search: true }], more: false, failed: null, workflows: null }),
      ask: () => {},
      forget: () => {}, refresh: () => {},
      listen: () => () => {},
    };
    vi.mocked(unpickKind).mockResolvedValue({ ...view, kinds: [] });
    let taken: ProvidersView | null = null;
    pickKind(document.body, "search", view, lists, (now) => (taken = now));
    const list = [...document.querySelectorAll(".kind-list")].at(-1)!;
    const options = () => [...list.querySelectorAll("[role=option]")].map((one) => [one.textContent, one.ariaSelected]);
    expect(options()).toEqual([["Embed 1OpenAI", "true"], ["bge-m3 · on this computer", "false"]]);
    list.querySelectorAll<HTMLElement>("[role=option]")[1].click();
    list.closest("form")!.requestSubmit();
    await vi.waitFor(() => expect(taken).toEqual({ ...view, kinds: [] }));
    expect(unpickKind).toHaveBeenCalledWith("search");
  });

  it("says a kind's model with its provider, and nothing for a kind without one", () => {
    const view: ProvidersView = {
      providers: [{ id: 4, name: "OpenRouter", own_name: null, base_url: "https://openrouter.ai/api/v1", has_key: true, key_end: "4f2a", workflow: null, folder: null }],
      kinds: [picked("chat", 4, "tide-1")],
      own: [],
    };
    expect(says(view, "chat")).toBe("tide-1 · OpenRouter");
    expect(says(view, "chat", false)).toBe("tide-1");
    expect(says(view, "images")).toBeNull();
  });

  it("says why under a provider whose list came without the kind's models", () => {
    const view: ProvidersView = {
      providers: [{ id: 4, name: "OpenRouter", own_name: null, base_url: "https://openrouter.ai/api/v1", has_key: true, key_end: "4f2a", workflow: null, folder: null }],
      kinds: [],
      own: [],
    };
    const lists: Catalogs = {
      of: () => ({ models: [model("paint-1", false, true)], more: false, failed: { code: "models_not_listed", error: "the key was refused", details: {} }, workflows: null }),
      ask: () => {},
      forget: () => {}, refresh: () => {},
      listen: () => () => {},
    };
    pickKind(document.body, "chat", view, lists, () => {});
    const list = document.querySelector(".kind-list")!;
    expect(list.textContent).toContain("The provider's models could not be listed.");
    expect([...list.querySelectorAll("button")].map((one) => one.textContent)).toEqual(["Try again"]);
    pickKind(document.body, "images", view, lists, () => {});
    // A provider's model by its readable name, its ID on hover alone.
    const line = [...document.querySelectorAll(".kind-list")].at(-1)!.querySelector<HTMLElement>("[role=option]")!;
    expect([line.textContent, line.title]).toEqual(["Paint 1", "paint-1"]);
  });

  it("marks quietly a model whose provider does not say whether it can do the kind, and only that one", () => {
    const view: ProvidersView = {
      providers: [{ id: 5, name: "OpenRouter", own_name: null, base_url: "https://openrouter.ai/api/v1", has_key: true, key_end: "4f2a", workflow: null, folder: null }],
      kinds: [],
      own: [],
    };
    const listed = { models: [model("tide-1", true, false), model("tide-2", true, false, false)], more: false, failed: null, workflows: null };
    const lists: Catalogs = { of: () => listed, ask: () => {}, forget: () => {}, refresh: () => {}, listen: () => () => {} };
    pickKind(document.body, "chat", view, lists, () => {});
    const options = [...[...document.querySelectorAll(".kind-list")].at(-1)!.querySelectorAll<HTMLElement>("[role=option]")];
    expect(options.map((one) => one.querySelector<HTMLElement>(".opt-mark")?.title ?? null)).toEqual([null, "Not known whether it can do this"]);
  });

  it("leaves out a provider that offers none of the kind, as long as nothing is typed", () => {
    const view: ProvidersView = {
      providers: [{ id: 4, name: "NanoGPT", own_name: null, base_url: "https://nano-gpt.com/api/v1", has_key: true, key_end: "4f2a", workflow: null, folder: null }],
      kinds: [],
      own: [{ kind: "voice", model: "pocket-tts" }],
    };
    const lists: Catalogs = {
      of: () => ({ models: [model("tide-1", true, false)], more: false, failed: null, workflows: null }),
      ask: () => {},
      forget: () => {}, refresh: () => {},
      listen: () => () => {},
    };
    pickKind(document.body, "voice", view, lists, () => {});
    const list = [...document.querySelectorAll(".kind-list")].at(-1)!;
    expect(list.textContent).not.toContain("NanoGPT");
    expect(list.querySelectorAll("[role=option]")).toHaveLength(1);
  });

  it("says no provider has a model of the kind where none has one and nothing is typed", () => {
    const view: ProvidersView = {
      providers: [{ id: 4, name: "NanoGPT", own_name: null, base_url: "https://nano-gpt.com/api/v1", has_key: true, key_end: "4f2a", workflow: null, folder: null }],
      kinds: [],
      own: [],
    };
    const lists: Catalogs = {
      of: () => ({ models: [model("tide-1", true, false)], more: false, failed: null, workflows: null }),
      ask: () => {},
      forget: () => {}, refresh: () => {},
      listen: () => () => {},
    };
    pickKind(document.body, "images", view, lists, () => {});
    const list = [...document.querySelectorAll(".kind-list")].at(-1)!;
    expect(list.textContent).toBe("None of your providers has a model that does this.");
  });

  it("names this computer's chat model as its list does, and leaves this computer out of the Images picker", () => {
    const view: ProvidersView = {
      providers: [{ id: 5, name: "This computer", own_name: null, base_url: "http://127.0.0.1:8478/v1", has_key: false, key_end: null, workflow: null, folder: "models" }],
      kinds: [],
      own: [],
    };
    const qwen = { ...model("Qwen3-1.7B-Q4_K_M.gguf", true, false), name: "Qwen3 1.7B" };
    const lists: Catalogs = {
      of: () => ({ models: [qwen], more: false, failed: { code: "not_possible", error: "no such model", details: {} }, workflows: null }),
      ask: () => {},
      forget: () => {}, refresh: () => {},
      listen: () => () => {},
    };
    pickKind(document.body, "chat", view, lists, () => {});
    const line = [...document.querySelectorAll(".kind-list")].at(-1)!.querySelector("[role=option]")!;
    expect(line.firstElementChild!.firstChild!.textContent).toBe("Qwen3 1.7B");
    pickKind(document.body, "images", view, lists, () => {});
    expect([...document.querySelectorAll(".kind-list")].at(-1)!.textContent).not.toContain("This computer");
  });
});

describe("a provider's name", () => {
  it("is the short words for a program on this computer the program names not (the example only in first run's choice), else the provider's", () => {
    expect(providerName("")).toBe("A program on this computer");
    expect(providerName("Mine")).toBe("Mine");
  });
  it("opens with the model in use first, ticked, the rest by name, and a model no longer listed first as not offered now", () => {
    const provider = { id: 4, name: "OpenRouter", own_name: null, base_url: "https://openrouter.ai/api/v1", has_key: true, key_end: "4f2a", workflow: null, folder: null };
    const view: ProvidersView = { providers: [provider], kinds: [picked("chat", 4, "tide-2")], own: [] };
    const lists = (ids: string[]): Catalogs => ({ of: () => ({ models: ids.map((id) => model(id, true, false)), more: false, failed: null, workflows: null }), ask: () => {}, forget: () => {}, refresh: () => {}, listen: () => () => {} });
    const open = (catalogs: Catalogs) => {
      pickKind(document.body, "chat", view, catalogs, () => {});
      return [...[...document.querySelectorAll(".kind-list")].at(-1)!.querySelectorAll<HTMLElement>("[role=option]")].map((one) => [one.title, one.ariaSelected, one.textContent]);
    };
    expect(open(lists(["tide-3", "tide-2", "tide-1"]))).toEqual([["tide-2", "true", "Tide 2OpenRouter"], ["tide-1", "false", "Tide 1"], ["tide-3", "false", "Tide 3"]]);
    expect(open(lists(["tide-3", "tide-1"]))[0]).toEqual(["tide-2", "true", "Tide 2OpenRouter · not offered now"]);
  });

  it("keeps the keyboard focus on the same provider's same model when the list is drawn anew", () => {
    const provider = { id: 4, name: "OpenRouter", own_name: null, base_url: "https://openrouter.ai/api/v1", has_key: true, key_end: "4f2a", workflow: null, folder: null };
    const view: ProvidersView = { providers: [provider], kinds: [picked("chat", 4, "tide-2")], own: [] };
    let show = () => {};
    const lists: Catalogs = {
      of: () => ({ models: ["tide-1", "tide-2", "tide-3"].map((id) => model(id, true, false)), more: false, failed: null, workflows: null }),
      ask: () => {}, forget: () => {}, refresh: () => {}, listen: (shown) => ((show = shown), () => {}),
    };
    pickKind(document.body, "chat", view, lists, () => {});
    const options = () => [...[...document.querySelectorAll(".kind-list")].at(-1)!.querySelectorAll<HTMLElement>("[role=option]")];
    expect(document.querySelector(".kind-picker .kind-list")!.classList.contains("dlg-list")).toBe(true);
    options().find((one) => one.title === "tide-3")!.focus();
    show();
    expect(document.activeElement).toBe(options().find((one) => one.title === "tide-3"));
  });
});
