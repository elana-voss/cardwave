// The refusal's row: the focus stays on a button while "Try another model" is greyed, then gets its list or loses it.
import { expect, test, vi } from "vitest";
import { getProviderList } from "../api/client";
import { declinedRow } from "./writing";

vi.mock("../api/client", () => ({ getProviderList: vi.fn(), providerModels: vi.fn() }));

const flush = () => new Promise((done) => setTimeout(done, 0));

test("the focus of the greyed button goes to the one that takes its place, or to 'Without the topic' when it is removed", async () => {
  for (const reading of ["fails", "arrives"]) {
    vi.mocked(getProviderList).mockReset();
    if (reading === "fails") vi.mocked(getProviderList).mockRejectedValue(new Error("down"));
    else vi.mocked(getProviderList).mockResolvedValue({ kinds: [], providers: [{ id: "p", name: "P" }] } as never);
    const { providerModels } = await import("../api/client");
    vi.mocked(providerModels).mockResolvedValue({ models: [{ id: "m", text: true }] } as never);
    const row = declinedRow({ why: "no", tried: null, pick: () => {}, without: () => {} });
    document.body.append(row);
    const buttons = row.querySelectorAll("button");
    buttons[0].focus();
    expect(document.activeElement).toBe(buttons[0]);
    await flush();
    const now = [...row.querySelectorAll("button")];
    expect(document.activeElement).toBe(now[0]);
    if (reading === "fails") expect(now).toHaveLength(1);

    row.remove();
  }
});
