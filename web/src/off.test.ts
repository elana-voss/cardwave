// A greyed button (off.ts): its reason shown on hover, keyboard focus and tap, its click, keys and form submit
// stopped, `null` giving back its tooltip, and the tip inside a dialog. jsdom has no popover: `hidden` tells the tip
// shown; and it does not reflect `ariaDisabled` from the attribute, so `isOff` is read.
import { afterEach, describe, expect, it, vi } from "vitest";
import { isOff, offReason, setOff, tipWith } from "./off";

const tip = () => document.getElementById("off-tip");
const shown = () => (tip()?.hidden === false ? tip()!.textContent : null);

function button(title?: string): HTMLButtonElement {
  const node = document.createElement("button");
  node.type = "button";
  if (title) node.title = title;
  document.body.append(node);
  return node;
}

afterEach(() => {
  document.dispatchEvent(new PointerEvent("pointerdown", { bubbles: true }));
  document.body.replaceChildren();
});

describe("setOff", () => {
  it("greys a button by aria-disabled with its reason, which pointing at it shows, and null brings back its tooltip", () => {
    const b = setOff(button("Send"), "Write a message first.");
    expect(isOff(b)).toBe(true);
    expect(b.disabled).toBe(false);
    expect(b.getAttribute("title")).toBeNull();
    expect(b.getAttribute("aria-describedby")).toBe("off-tip");
    b.dispatchEvent(new PointerEvent("pointerover", { bubbles: true }));
    expect(shown()).toBe("Write a message first.");
    b.dispatchEvent(new PointerEvent("pointerout", { bubbles: true, relatedTarget: document.body }));
    expect(shown()).toBeNull();
    setOff(b, null);
    expect(isOff(b)).toBe(false);
    expect(offReason(b)).toBeNull();
    expect(b.title).toBe("Send");
    expect(b.hasAttribute("aria-describedby")).toBe(false);
  });

  it("stops a click, Enter and Space, and shows the reason, as a tap does", () => {
    const pressed = vi.fn();
    const b = setOff(button(), "Wait for this to finish.");
    b.addEventListener("click", pressed);
    b.click();
    expect(pressed).not.toHaveBeenCalled();
    expect(shown()).toBe("Wait for this to finish.");
    document.body.dispatchEvent(new PointerEvent("pointerdown", { bubbles: true }));
    expect(shown()).toBeNull();
    for (const key of ["Enter", " "]) {
      const event = new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true });
      b.dispatchEvent(event);
      expect(event.defaultPrevented).toBe(true);
    }
    setOff(b, null);
    b.click();
    expect(pressed).toHaveBeenCalledTimes(1);
  });

  it("stops a form's submit button, so Enter in its field sends nothing", () => {
    const submitted = vi.fn((event: Event) => event.preventDefault());
    const form = document.createElement("form");
    const go = document.createElement("button");
    go.type = "submit";
    form.append(go);
    form.addEventListener("submit", submitted);
    document.body.append(form);
    setOff(go, "Write a message first.");
    go.click();
    expect(submitted).not.toHaveBeenCalled();
  });

  it("shows the reason on a focus by the keyboard, and hides it on Escape and on leaving", () => {
    const b = setOff(button(), "Choose a model first.");
    document.body.dispatchEvent(new KeyboardEvent("keydown", { key: "Tab", bubbles: true }));
    b.focus();
    expect(shown()).toBe("Choose a model first.");
    document.body.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true }));
    expect(shown()).toBeNull();
    b.blur();
    document.body.dispatchEvent(new PointerEvent("pointerdown", { bubbles: true }));
    b.focus();
    // A focus by the pointer fills the description but shows nothing.
    expect(tip()!.textContent).toBe("Choose a model first.");
    expect(shown()).toBeNull();
  });

  it("shows the reason of a button inside an open dialog", () => {
    const dialog = document.createElement("dialog");
    document.body.append(dialog);
    dialog.show();
    const b = setOff(document.createElement("button"), "Pick a voice first.");
    dialog.append(b);
    b.click();
    expect(shown()).toBe("Pick a voice first.");
  });

  it("shows nothing when the button the user is on turns off under them", () => {
    const b = button();
    document.body.dispatchEvent(new KeyboardEvent("keydown", { key: "Tab", bubbles: true }));
    b.focus();
    setOff(b, "Wait for this to finish.");
    expect(document.activeElement).toBe(b);
    expect(shown()).toBeNull();
  });

  it("keeps the tip with its button while another part of the page scrolls, and takes it away with the button", async () => {
    const b = setOff(button(), "Wait for this to finish.");
    const elsewhere = document.createElement("div");
    document.body.append(elsewhere);
    b.dispatchEvent(new PointerEvent("pointerover", { bubbles: true }));
    elsewhere.dispatchEvent(new Event("scroll"));
    expect(shown()).toBe("Wait for this to finish.");
    // Drawn anew, the button leaves the page under the pointer, which gives it no pointerout.
    b.remove();
    await vi.waitFor(() => expect(shown()).toBeNull());
  });
});

describe("tipWith", () => {
  it("puts the native tooltip of the node or what holds it aside while the whole text shows, its words under it where they differ", () => {
    const holder = button("Open Ann's page");
    let cut = true;
    const name = tipWith(document.createElement("span"), () => (cut ? "Ann of the very long name" : null));
    holder.append(name);
    name.dispatchEvent(new PointerEvent("pointerover", { bubbles: true }));
    expect(shown()).toBe("Ann of the very long name\nOpen Ann's page");
    expect(holder.getAttribute("title")).toBeNull();
    name.dispatchEvent(new PointerEvent("pointerout", { bubbles: true, relatedTarget: document.body }));
    expect(shown()).toBeNull();
    expect(holder.title).toBe("Open Ann's page");
    holder.title = "Ann of the very long name";
    name.dispatchEvent(new PointerEvent("pointerover", { bubbles: true }));
    expect(shown()).toBe("Ann of the very long name");
    name.dispatchEvent(new PointerEvent("pointerout", { bubbles: true, relatedTarget: document.body }));
    cut = false;
    name.dispatchEvent(new PointerEvent("pointerover", { bubbles: true }));
    expect(shown()).toBeNull();
    expect(holder.title).toBe("Ann of the very long name");
  });
});
