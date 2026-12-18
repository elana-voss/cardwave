// Account › Server, at `#/account/server`, this computer's account's alone (the tab is not shown to another).
//
// The group "Other devices": the switch "Reachable in the home network" (`setNetwork`), which asks in a dialog
// before it is switched on, and while it is on the
// line "Address" with the address another device opens and "Copy", under it, with an address, its QR code for a phone's
// camera, and where Tailscale is up here the line "From
// anywhere" with its address and "Copy"; while Windows Firewall blocks other devices (`blocked`, read again at each focus
// of the window), a line that says so with the button that allows them (still blocked after it, where to allow Cardwave); under the group a red line (the Password dialog's box) that other devices reach it unencrypted, then that it stays inside the network, and while it is on with
// no Tailscale address, how Tailscale opens it from anywhere, its site a link. The group "Other programs" is mcp.ts's. The group "Accounts", with "Add account" in its line (accounts.ts): a line per account, its letter, its
// name and, of this computer's, "This computer · can add and remove accounts"; another's has a menu with "Reset password" (a dialog) and "Delete account", which asks in the
// menu's place as the Trash does and deletes the account with all it holds. Why something failed stands in red
// over the group it is of; that of a first reading goes with the next one shown.
import { wording } from "../language/language";
import { setOff, setFieldOff } from "../off";
import { rereadAccounts, addAccountDialog, watchAccounts } from "../settings/accounts";
import { allowInFirewall, deleteAccount, getNetwork, resetPassword, setNetwork } from "../api/client";
import type { AccountLine } from "../api/generated/AccountLine";
import type { NetworkState } from "../api/generated/NetworkState";
import { announce, copyText, el, failure, group, item, newest, noticeBox, oneAtATime, reason, switchBox, type View } from "../dom";
import { formDialog, menuDeleting } from "../dialogs";
import { initialOf } from "../format";
import { icon } from "../icons";
import { mcpGroup } from "../settings/mcp";
import { accountTabs } from "../shell/account-tabs";
import { qrCode } from "../qr";
import { LABELS } from "../setting-labels";
import { fitText } from "../text-fit";

/** Tailscale's site as every language names it in "server-tailscale", and where its link leads. */
const TAILSCALE_SITE = "tailscale.com";
const TAILSCALE_DOWNLOAD = "https://tailscale.com/download";

/** What the line of the QR code of `address` holds. */
const codeOf = (address: string) => [
  qrCode(address, wording("server-qr", { address })),
  fitText(el("div", { className: "item-text" }, el("span", { className: "meta" }, wording("server-qr-about")))),
];

/** The line that says Windows Firewall blocks other devices, with the button that allows them; still blocked after it, where to allow Cardwave. */
function firewallLine() {
  const allow = el("button", { type: "button", className: "btn btn-secondary on-box" }, wording("server-firewall-allow"));
  const once = el("span", { className: "meta" }, wording("server-firewall-once"));
  const blocks = el("span", { className: "item-label" });
  const node = el("div", { className: "item" }, fitText(el("div", { className: "item-text" }, blocks, once)), allow);
  return {
    node,
    allow,
    /** Shows or hides the line; `still`: Windows blocks all the same, so the button would do nothing and the grey line says where to allow Cardwave. */
    show(shown: boolean, still: boolean): void {
      node.hidden = !shown;
      blocks.textContent = still ? wording("server-firewall-still") : wording("server-firewall-blocks");
      once.textContent = still ? wording("server-firewall-allow-here") : wording("server-firewall-once");
      allow.hidden = still;
    },
  };
}

/** The hint on how Tailscale opens the server from anywhere; its site is a link, which in the desktop app opens in the browser (desktop's `on_new_window`). */
function tailscaleHint(): HTMLElement {
  const [before, after] = wording("server-tailscale").split(TAILSCALE_SITE);
  const site = el("a", { href: TAILSCALE_DOWNLOAD, target: "_blank", rel: "noopener noreferrer" }, TAILSCALE_SITE);
  return el("p", { className: "hint mt-8" }, before ?? "", ...(after === undefined ? [] : [site, after]));
}

/** Switched on, the switch asks first; until "Switch on" it stays off. */
function switchOn(home: HTMLElement, label: string, toggle: HTMLInputElement, store: (on: boolean) => Promise<unknown>): void {
  toggle.checked = false;
  const box = formDialog(
    home,
    label,
    [el("p", { className: "hint c-ink" }, wording("server-switch-on-about")), el("p", { className: "banner warning" }, wording("server-unencrypted"))],
    async () => {
      box.close();
      toggle.checked = true;
      await store(true);
    },
    wording("server-switch-on"),
  );
}

/** The group "Other devices"'s lines and hints, the switch `label` off and pressed by nobody yet; `devicesGroup` fills them. */
function deviceLines(label: string) {
  const toggle = setFieldOff(switchBox({ ariaLabel: label }), true);
  const at = el("span", { className: "meta" });
  const copy = el("button", { type: "button", className: "btn btn-secondary on-box" }, wording("server-copy"));
  const far = el("span", { className: "meta" });
  const copyFar = el("button", { type: "button", className: "btn btn-secondary on-box" }, wording("server-copy"));
  const about = fitText(el("span", { className: "item-text" }, el("span", { className: "item-label" }, label), el("span", { className: "meta" }, wording("server-network-about"))));
  return {
    toggle,
    switchLine: el("label", { className: "item" }, about, toggle),
    at,
    copy,
    address: item(LABELS.server.address, at, copy),
    code: el("div", { className: "item" }),
    far,
    copyFar,
    anywhere: item(wording("server-anywhere"), far, copyFar),
    inside: el("p", { className: "hint mt-8" }, wording("server-inside")),
    unencrypted: el("p", { className: "banner warning mt-8" }),
    tailscale: tailscaleHint(),
  };
}

/** The group "Other devices". `home` is the screen its dialog stands in; `left` stops the reading at the window's focus. */
export function devicesGroup(home: () => HTMLElement): { node: HTMLElement; left(): void } {
  const wrong = noticeBox();
  const attempt = oneAtATime(wrong);
  const label = LABELS.server.network;
  const { toggle, switchLine, at, copy, address, code, far, copyFar, anywhere, inside, unencrypted, tailscale } = deviceLines(label);
  const firewall = firewallLine();
  const { allow } = firewall;
  // Whether Windows had the user's permission and blocks all the same (a policy): the button would do nothing.
  let still = false;
  const show = (now: NetworkState) => {
    toggle.checked = now.on;
    setFieldOff(toggle, false);
    address.hidden = !now.on;
    at.textContent = now.address ?? wording("server-no-network");
    setOff(copy, now.address ? null : wording("off-no-network"));
    code.hidden = !(now.on && now.address);
    code.replaceChildren(...(now.address ? codeOf(now.address) : []));
    anywhere.hidden = !(now.on && now.anywhere);
    far.textContent = now.anywhere ?? "";
    // With the block gone, why it could not be lifted says nothing any more.
    if (!firewall.node.hidden && !now.blocked) wrong.replaceChildren();
    still = still && now.blocked;
    firewall.show(now.on && now.blocked, still);
    inside.hidden = !anywhere.hidden;
    unencrypted.hidden = !now.on;
    unencrypted.textContent = now.anywhere ? `${wording("server-unencrypted")} ${wording("server-unencrypted-anywhere")}` : wording("server-unencrypted");
    tailscale.hidden = !now.on || !!now.anywhere;
  };
  show({ on: false, address: null, anywhere: null, blocked: false });
  setFieldOff(toggle, true);
  // A reading is shown only where no change was stored, or is on its way, since it was sent.
  const readings = newest();
  let storing = false;
  // The switch cannot be pressed while a change is on its way, so it never shows what the server does not hold.
  const change = (to: () => Promise<NetworkState>, failed: () => void, done: () => void) =>
    attempt(async () => {
      storing = true;
      setFieldOff(toggle, true);
      try {
        const now = await to();
        readings.take();
        done();
        show(now);
      } catch (error) {
        failed();
        setFieldOff(toggle, false);
        throw error;
      } finally {
        storing = false;
      }
    });
  const store = (on: boolean) => change(() => setNetwork(on), () => (toggle.checked = !on), () => (still = false));
  let readFailed: HTMLElement | null = null;
  const read = (failed: (error: unknown) => void) => {
    const mine = readings.ask();
    getNetwork().then((now) => {
      if (storing || !readings.take(mine)) return;
      readFailed?.remove(); // A reading shown takes the failure of one before away.
      readFailed = null;
      show(now);
    }, failed);
  };
  // Windows' own question at the first switching on, and its settings, are answered outside the window. A failed
  // reading leaves what is shown.
  const again = () => void (storing || read(() => undefined));
  window.addEventListener("focus", again);
  allow.onclick = async () => {
    setOff(allow, wording("server-firewall-once"));
    const focused = document.activeElement === allow;
    await change(allowInFirewall, () => undefined, () => (still = true));
    setOff(allow, null);
    if (focused && (firewall.node.hidden || allow.hidden)) copy.focus();
  };
  toggle.onchange = () => (toggle.checked ? switchOn(home(), label, toggle, store) : void store(false));
  copy.onclick = () => attempt(() => copyText(at.textContent ?? ""));
  copyFar.onclick = () => attempt(() => copyText(far.textContent ?? ""));
  read((error) => {
    readFailed = failure(reason(error));
    wrong.replaceChildren(readFailed);
  });
  const node = group(
    wording("server-other-devices"),
    null,
    wrong,
    el("div", { className: "group" }, switchLine, address, firewall.node, code, anywhere),
    unencrypted,
    inside,
    tailscale,
  );
  return { node, left: () => window.removeEventListener("focus", again) };
}

/** The group "Accounts". `home` is the screen its dialogs stand in. */
function accountsGroup(home: () => HTMLElement): { node: HTMLElement; left(): void } {
  const wrong = noticeBox();
  const attempt = oneAtATime(wrong);
  const box = el("div", { className: "group" });
  const add = el("button", { type: "button", className: "btn btn-quiet", onclick: () => void addAccountDialog() }, icon("plus", 16), wording("server-add-account"));

  /** One account's line. */
  function line(account: AccountLine): HTMLElement {
    // Of the others nothing is said under the name: no "Password set" (second review of the v4 boards).
    const round = el("span", { className: "initial initial-md fs-small", ariaHidden: "true" }, initialOf(account.name));
    if (account.local) return el("div", { className: "item" }, round, fitText(el("div", { className: "item-text" }, el("span", { className: "item-label" }, account.name), el("span", { className: "meta" }, wording("server-owner")))));
    /** Deletes the account, once asked under the line, which cannot be taken back. */
    const remove = () =>
      void attempt(async () => {
        await deleteAccount(account.id);
        await rereadAccounts();
        announce(wording("server-deleted", { name: account.name }));
      });
    const more = menuDeleting(wording("server-more-of", { name: account.name }), [{ label: wording("server-reset-password"), shape: "edit", action: () => reset(account) }], {
      label: wording("server-delete-account"),
      question: () => wording("server-delete-ask"),
      yes: wording("common-delete"),
      action: remove,
    });
    const tools = el("div", { className: "flex" }, more);
    const node = el("div", { className: "item" }, round, fitText(el("div", { className: "item-text" }, el("span", { className: "item-label" }, account.name))), tools);
    return node;
  }

  /** The dialog that gives `account` another password. */
  function reset(account: AccountLine): void {
    const password = el("input", { id: "reset-password", className: "field", type: "password", required: true, autocomplete: "new-password" });
    const box = formDialog(
      home(),
      wording("server-reset-title", { name: account.name }),
      [
        el("p", { className: "hint c-ink" }, wording("server-reset-about")),
        el("div", { className: "fld" }, el("label", { htmlFor: password.id }, wording("server-new-password")), password),
      ],
      async () => {
        await resetPassword(account.id, password.value);
        box.close();
        announce(wording("server-reset-done", { name: account.name }));
      },
      wording("server-reset"),
    );
    password.focus();
  }

  const left = watchAccounts((lines) => box.replaceChildren(...lines.map(line)));
  void rereadAccounts();
  const node = group(wording("server-accounts"), add, wrong, box);
  return { node, left };
}

export function serverView(): View {
  const devices = devicesGroup(() => node);
  const accounts = accountsGroup(() => node);
  const programs = mcpGroup(() => node);
  const tabs = accountTabs("#/account/server");
  const node: HTMLElement = el(
    "section",
    { className: "main g-24" },
    tabs.node,
    el("div", { className: "page-col" }, devices.node, programs.node, accounts.node),
  );
  return {
    node: node,
    left: () => {
      devices.left();
      accounts.left();
      programs.left();
      tabs.left();
    },
  };
}
