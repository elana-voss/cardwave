// The one rule of whether a redraw waits for the user (in-use.ts): what counts as in use and what does not; the
// focus given back to its control on a page drawn anew.
import { afterEach, expect, test } from "vitest";
import { el } from "./dom";
import { focusBack, focusKey, inUse, keepingFocus } from "./in-use";

afterEach(() => {
  document.body.replaceChildren();
  dispatchEvent(new Event("pointerup"));
});

test("a field written in (an editable text too), a menu, a text's tools at work and a pressed pointer count as in use; a box ticked or a whole-card change offered do not", () => {
  const editable = el("div", { tabIndex: 0 });
  editable.setAttribute("contenteditable", "true");
  const box = el("input", { type: "checkbox" });
  const tools = el("section", { className: "tb" });
  const page = el("div", null, editable, box, tools);
  document.body.append(page);
  expect(inUse(page)).toBe(false);
  editable.focus();
  expect(inUse(page)).toBe(true);
  box.focus();
  expect(inUse(page)).toBe(false);
  tools.classList.add("is-open", "offered");
  expect(inUse(page)).toBe(false);
  tools.classList.remove("offered");
  expect(inUse(page)).toBe(true);
  tools.classList.remove("is-open");
  dispatchEvent(new Event("pointerdown"));
  expect(inUse(page)).toBe(true);
  dispatchEvent(new Event("pointerup"));
  expect(inUse(page)).toBe(false);
});

test("the control that had the focus gets it back by its section and name: a link too, and the Keep of the text it was, not another's", () => {
  const body = document.createElement("div");
  document.body.append(body);
  const draw = () => {
    body.innerHTML = `<section class="tb" data-label="Description"><button>Keep</button></section><section class="tb" data-label="Scenario"><button>Keep</button><a href="#/x">Open</a></section>`;
    // As `el` sets it (happy-dom does not reflect the attribute).
    for (const section of body.querySelectorAll<HTMLElement>(".tb")) section.ariaLabel = section.dataset.label ?? null;
  };
  draw();
  const keys = [...body.querySelectorAll("button, a")].map(focusKey);
  expect(new Set(keys).size).toBe(3);
  for (let at = 0; at < 3; at++) {
    body.querySelectorAll<HTMLElement>("button, a")[at].focus();
    const key = focusKey(document.activeElement!);
    draw();
    focusBack(body, key);
    expect(document.activeElement).toBe([...body.querySelectorAll("button, a")][at]);
  }
  // A name alone, as the page's other controls give it, finds the first control of that name.
  draw();
  focusBack(body, "Open");
  expect(document.activeElement?.textContent).toBe("Open");
  body.remove();
});

test("a page drawn anew gives the focus back to an unlabelled switch by the words of its label", () => {
  const draw = () => document.body.replaceChildren(el("label", null, el("span", null, "Case sensitive"), el("input", { type: "checkbox" })), el("label", null, el("span", null, "Whole words"), el("input", { type: "checkbox" })));
  draw();
  document.body.querySelectorAll("input")[1].focus();
  keepingFocus(document.body, draw);
  expect(document.activeElement).toBe(document.body.querySelectorAll("input")[1]);
});
