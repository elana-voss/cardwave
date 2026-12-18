import { beforeEach, describe, expect, it, vi } from "vitest";
import { providerModels } from "../api/client";
import { catalogs } from "./kinds";

vi.mock("../api/client", async (real) => ({ ...(await real<object>()), providerModels: vi.fn() }));

const model = (id: string) => ({ id, text: true, image: false, search: false, voice: false, thinks: false, said: true, name: null as string | null });
const list = (...ids: string[]) => ({ models: ids.map(model), more: false, failed: null, workflows: null });
const ids = (listed: unknown) => (listed as { models: { id: string }[] }).models.map((one) => one.id);
const later = () => new Promise((done) => setTimeout(done, 0));

describe("the providers' kept model lists", () => {
  beforeEach(() => {
    catalogs(() => {}).forget();
    vi.mocked(providerModels).mockReset();
  });
  /** A first page that has read provider 1's list, and a second one, as a later "Change" sees it. */
  async function kept() {
    vi.mocked(providerModels).mockResolvedValueOnce(list("tide-1", "tide-2"));
    const first = catalogs(() => {});
    first.of(1);
    await later();
    const told = vi.fn();
    const second = catalogs(() => {});
    second.listen(told);
    return { second, told };
  }

  it("shows a list kept from an earlier reading at once", async () => {
    const { second } = await kept();
    vi.mocked(providerModels).mockReturnValue(new Promise(() => {}));
    expect(ids(second.of(1))).toEqual(["tide-1", "tide-2"]);
  });

  it("reads a kept list anew in the background when a page asks for it, as the Providers page does on each visit", async () => {
    const { second, told } = await kept();
    vi.mocked(providerModels).mockResolvedValueOnce(list("tide-1", "tide-3"));
    expect(ids(second.of(1))).toEqual(["tide-1", "tide-2"]);
    await later();
    expect(ids(second.of(1))).toEqual(["tide-1", "tide-3"]);
    expect(told).toHaveBeenCalledTimes(1);
  });

  it("replaces the shown list in place where the new reading differs, and says so", async () => {
    const { second, told } = await kept();
    vi.mocked(providerModels).mockResolvedValueOnce(list("tide-1", "tide-3"));
    second.refresh(1);
    expect(ids(second.of(1))).toEqual(["tide-1", "tide-2"]);
    await later();
    expect(ids(second.of(1))).toEqual(["tide-1", "tide-3"]);
    expect(told).toHaveBeenCalledTimes(1);
  });

  it("leaves the shown list alone where the new reading is the same", async () => {
    const { second, told } = await kept();
    vi.mocked(providerModels).mockResolvedValueOnce(list("tide-1", "tide-2"));
    second.refresh(1);
    await later();
    expect(told).not.toHaveBeenCalled();
  });

  it("keeps the shown list, silently, where the new reading fails", async () => {
    const { second, told } = await kept();
    vi.mocked(providerModels).mockRejectedValueOnce(new Error("down"));
    second.refresh(1);
    await later();
    expect(ids(second.of(1))).toEqual(["tide-1", "tide-2"]);
    expect(told).not.toHaveBeenCalled();
  });
});
