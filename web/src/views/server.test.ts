// Account › Sharing's group "Other devices": the line "From anywhere" with a Tailscale address, and the hint on
// Tailscale without one; the line of Windows Firewall and its button; the QR code of the address (the server's network
// state a stand-in).
import { expect, test, vi } from "vitest";
import { allowInFirewall, getNetwork } from "../api/client";
import { wording } from "../language/language";
import { devicesGroup } from "./server";

vi.mock("../api/client", () => ({ allowInFirewall: vi.fn(), getNetwork: vi.fn() }));

/** The group, once the server's `anywhere` is shown. */
async function shown(anywhere: string | null): Promise<HTMLElement> {
  vi.mocked(getNetwork).mockResolvedValue({ on: true, address: "http://192.168.1.20:8477/", anywhere, blocked: false });
  const { node, left } = devicesGroup(() => document.body);
  await new Promise((done) => setTimeout(done));
  left();
  return node;
}

const visible = (group: HTMLElement, words: string) =>
  [...group.querySelectorAll<HTMLElement>(".item, p")].some((node) => !node.hidden && node.textContent?.includes(words));

test("a Tailscale address is shown from anywhere, and without one how to get it", async () => {
  const far = await shown("http://100.101.102.103:8477/");
  expect(visible(far, "http://100.101.102.103:8477/")).toBe(true);
  expect(visible(far, wording("server-tailscale"))).toBe(false);

  const near = await shown(null);
  expect(visible(near, wording("server-anywhere"))).toBe(false);
  expect(visible(near, wording("server-tailscale"))).toBe(true);
  expect(near.querySelector<HTMLAnchorElement>("p a")?.href).toBe("https://tailscale.com/download");
});

test("while the switch is on a red line says other devices reach Cardwave unencrypted, and it is gone while off", async () => {
  const warning = (group: HTMLElement) => group.querySelector<HTMLElement>(".banner.warning")!;
  const near = await shown(null);
  expect(warning(near).hidden).toBe(false);
  expect(warning(near).textContent).toBe(wording("server-unencrypted"));
  const far = await shown("http://100.101.102.103:8477/");
  expect(warning(far).textContent).toContain(wording("server-unencrypted-anywhere"));
  vi.mocked(getNetwork).mockResolvedValue({ on: false, address: null, anywhere: null, blocked: false });
  const { node, left } = devicesGroup(() => document.body);
  await new Promise((done) => setTimeout(done));
  left();
  expect(warning(node).hidden).toBe(true);
});

test("where Windows Firewall blocks other devices, a line says so and its button allows them; still blocked, where to allow it", async () => {
  const blocked = { on: true, address: "http://192.168.1.20:8477/", anywhere: null, blocked: true };
  const tick = () => new Promise((done) => setTimeout(done));
  vi.mocked(getNetwork).mockResolvedValue(blocked);
  const { node, left } = devicesGroup(() => document.body);
  await tick();
  const allow = [...node.querySelectorAll("button")].find((button) => button.textContent === wording("server-firewall-allow"))!;
  const says = () => [
    visible(node, wording("server-firewall-blocks")),
    visible(node, wording("server-firewall-still")),
    !allow.hidden,
    visible(node, wording("server-firewall-allow-here")),
  ];
  expect(says()).toEqual([true, false, true, false]);

  // Declined, the reason stands in the group's red line and the button stays.
  vi.mocked(allowInFirewall).mockRejectedValueOnce(new Error("declined"));
  allow.click();
  await tick();
  expect(node.querySelector(".note")?.textContent).toContain("Declined");
  expect(says()).toEqual([true, false, true, false]);

  // Still blocked after the permission, the button would do nothing; a grey line says where to allow Cardwave.
  vi.mocked(allowInFirewall).mockResolvedValueOnce(blocked);
  allow.click();
  await tick();
  expect(says()).toEqual([false, true, false, true]);

  // Let through in Windows, it shows at the window's focus; and a later block offers the button again.
  for (const [now, shows] of [[false, [false, false]], [true, [true, true]]] as const) {
    vi.mocked(getNetwork).mockResolvedValue({ ...blocked, blocked: now });
    window.dispatchEvent(new Event("focus"));
    await tick();
    expect([says()[0], visible(node, wording("server-firewall-still"))]).toEqual([shows[0], false]);
    expect(allow.closest<HTMLElement>(".item")!.hidden).toBe(!shows[1]);
  }

  vi.mocked(allowInFirewall).mockResolvedValueOnce({ ...blocked, blocked: false });
  allow.click();
  await tick();
  expect(says().slice(0, 2)).toEqual([false, false]);

  left();
  vi.mocked(getNetwork).mockClear();
  window.dispatchEvent(new Event("focus"));
  expect(getNetwork).not.toHaveBeenCalled();
});

test("the QR code is the address's, follows a changed one, and is there only while the switch is on with an address", async () => {
  const state = { on: true, address: "http://192.168.1.20:8477/" as string | null, anywhere: null, blocked: false };
  vi.mocked(getNetwork).mockResolvedValue(state);
  const { node, left } = devicesGroup(() => document.body);
  const read = async (now: typeof state) => {
    vi.mocked(getNetwork).mockResolvedValue(now);
    window.dispatchEvent(new Event("focus"));
    await new Promise((done) => setTimeout(done));
    const svg = node.querySelector("svg[role=img]");
    return visible(node, wording("server-qr-about")) ? [svg?.getAttribute("aria-label"), svg?.querySelector("path")?.getAttribute("d")] : null;
  };
  const first = await read(state);
  expect(first?.[0]).toBe(wording("server-qr", { address: "http://192.168.1.20:8477/" }));

  const moved = await read({ ...state, address: "http://192.168.1.21:8477/" });
  expect(moved?.[0]).toBe(wording("server-qr", { address: "http://192.168.1.21:8477/" }));
  expect(moved?.[1]).not.toBe(first?.[1]);

  expect(await read({ ...state, address: null })).toBeNull();
  expect(await read(state)).toEqual(first);
  expect(await read({ ...state, on: false })).toBeNull();
  left();
});

test("why a first reading failed is gone once a later reading is shown", async () => {
  const tick = () => new Promise((done) => setTimeout(done));
  vi.mocked(getNetwork).mockRejectedValueOnce(new Error("restarting"));
  const { node, left } = devicesGroup(() => document.body);
  await tick();
  expect(node.querySelector(".note")?.textContent).toContain("Restarting");
  vi.mocked(getNetwork).mockResolvedValue({ on: false, address: null, anywhere: null, blocked: false });
  window.dispatchEvent(new Event("focus"));
  await tick();
  expect(node.querySelector(".note")?.textContent).toBe("");
  left();
});
