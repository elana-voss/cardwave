import { afterEach, describe, expect, it, vi } from "vitest";
import { providersSaid, settingsView } from "./settings";

// Every server call stays on its way: the page is drawn, nothing answers it. The desktop app asks the same way.
vi.mock("../api/client", async (actual) => {
  const real = await actual<Record<string, unknown>>();
  return Object.fromEntries(Object.entries(real).map(([name, value]) => [name, typeof value === "function" ? vi.fn(() => new Promise(() => undefined)) : value]));
});
vi.mock("../desktop", () => ({ inDesktop: () => true, desktop: vi.fn(() => new Promise(() => undefined)) }));

const entry = (name: string, folder: string | null = null) => ({ id: 1, name, own_name: null, base_url: "", has_key: false, key_end: null, workflow: null, folder });

afterEach(() => vi.restoreAllMocks());

describe("the page Settings", () => {
  it("names the providers in Providers' grey line, this computer's as this computer", () => {
    expect(providersSaid([entry("OpenRouter"), entry("ComfyUI"), entry("This computer", "C:\Models")])).toBe("Set up: OpenRouter, ComfyUI, this computer");
    expect(providersSaid([])).toBe("Addresses and keys of the services that run the models");
  });

  it("drawn and left again, leaves no listener of the window's focus behind", () => {
    const listening = new Set<unknown>();
    vi.spyOn(window, "addEventListener").mockImplementation((type, listener) => void (type === "focus" && listening.add(listener)));
    vi.spyOn(window, "removeEventListener").mockImplementation((type, listener) => void (type === "focus" && listening.delete(listener)));
    const view = settingsView();
    expect(listening.size).toBeGreaterThan(0);
    view.left?.();
    expect(listening.size).toBe(0);
  });
});
