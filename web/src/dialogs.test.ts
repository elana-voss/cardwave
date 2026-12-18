// What dialogs.ts decides, without a browser: `step`, `within`, and of `menuOn` a menu's groups, its choices and
// its lines that cannot be picked, and a floating one's going with its button as that scrolls.
// `pressedOutside`: what counts as a press outside, where it listens and until when. `closeMenus`: a change of
// screen closes a menu at a point.
import { afterEach, describe, expect, test, vi } from "vitest";
import { isOff, offReason } from "./off";
import { askUnder, closeMenus, fixedList, menuAt, menuDeleting, menuOn, pressedOutside, step, withoutBrowserMenu, within, type MenuItem } from "./dialogs";
import { el } from "./dom";

afterEach(() => document.body.replaceChildren());

describe("fixedList", () => {
  test("gives a dialog's list the shared fixed-height class and returns the same list", () => {
    const list = el("div", { className: "mine" });
    expect(fixedList(list)).toBe(list);
    expect(list.className).toBe("mine dlg-list");
  });
});

describe("step", () => {
  const buttons = () => {
    const all = ["one", "two", "three"].map((name) => el("button", null, name));
    document.body.append(...all);
    return all;
  };
  const focused = () => document.activeElement?.textContent;

  test("down goes to the next and after the last to the first, up to the one before and before the first to the last", () => {
    const all = buttons();
    all[0].focus();
    step(all, true);
    expect(focused()).toBe("two");
    step(all, true);
    step(all, true);
    expect(focused()).toBe("one");
    step(all, false);
    expect(focused()).toBe("three");
    step(all, false);
    expect(focused()).toBe("two");
  });

  test("from outside them, down goes to the first and up to the last", () => {
    const all = buttons();
    step(all, true);
    expect(focused()).toBe("one");
    all[0].blur();
    step(all, false);
    expect(focused()).toBe("three");
  });
});

describe("within", () => {
  test("a thing that has room begins where it would", () => {
    expect(within(100, 50, 500)).toBe(100);
  });

  test("one that would reach past the window's end is moved back, to 4 px from the edge", () => {
    expect(within(480, 50, 500)).toBe(446);
    expect(within(446, 50, 500)).toBe(446);
  });

  test("it never begins nearer than 4 px to the window's start, also when it is larger than the window", () => {
    expect(within(0, 50, 500)).toBe(4);
    expect(within(-30, 50, 500)).toBe(4);
    expect(within(100, 600, 500)).toBe(4);
  });
});

describe("menuOn", () => {
  /** A button with a menu of `items` in the page, opened, and what the menu holds. */
  function opened(items: MenuItem[]) {
    const button = el("button", { type: "button" }, "Open");
    const node = menuOn(button, items);
    document.body.append(node);
    button.click();
    const list = node.querySelector<HTMLElement>(".pop")!;
    return {
      button,
      list,
      lines: [...list.querySelectorAll<HTMLButtonElement>("button")],
      key: (key: string) => node.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true })),
    };
  }

  test("a group's name stands over the line that begins it, under a rule unless the menu begins with it", () => {
    const none = () => {};
    const { list } = opened([
      { label: "One", group: "First", action: none },
      { label: "Two", action: none },
      { label: "Three", group: "Second", action: none },
    ]);
    expect([...list.children].map((child) => (child.tagName === "BUTTON" ? child.textContent : child.tagName === "HR" ? "rule" : `group ${child.textContent}`))).toEqual([
      "group First",
      "One",
      "Two",
      "rule",
      "group Second",
      "Three",
    ]);
    expect(list.querySelector(".menu-group")!.role).toBe("presentation");
  });

  test("a group's name of a narrow window alone carries narrow-only, its line does not", () => {
    const { list, lines } = opened([{ label: "Rename", group: "Used by 1 card", groupNarrow: true, action: () => {} }]);
    expect(list.querySelector(".menu-group")!.classList.contains("narrow-only")).toBe(true);
    expect(lines[0].classList.contains("narrow-only")).toBe(false);
  });

  test("a line's grey line under it describes it and is not part of its name", () => {
    const { lines } = opened([{ label: "Add a lorebook", sub: "Facts the AI looks up", action: () => {} }]);
    expect(lines[0].ariaLabel).toBe("Add a lorebook");
    expect(lines[0].getAttribute("aria-description")).toBe("Facts the AI looks up");
  });

  test("a line that is one choice of several says so and whether it is the one made, which has the tick; any other line is a plain one with its own drawing", () => {
    const none = () => {};
    const { lines } = opened([
      { label: "Chosen", chosen: true, action: none },
      { label: "Not chosen", chosen: false, shape: "edit", action: none },
      { label: "Plain", shape: "copy", action: none },
    ]);
    expect(lines.map((line) => [line.role, line.ariaChecked ?? null])).toEqual([
      ["menuitemradio", "true"],
      ["menuitemradio", "false"],
      ["menuitem", null],
    ]);
    // The tick is the chosen line's alone: one that is not chosen keeps the drawing it was given.
    const drawn = (line: HTMLElement) => line.querySelector("svg")?.innerHTML ?? null;
    expect(drawn(lines[0])).not.toBeNull();
    expect(drawn(lines[1])).not.toBe(drawn(lines[0]));
    expect(drawn(lines[2])).not.toBe(drawn(lines[0]));
  });

  test("a line that cannot be picked says so, does nothing when pressed and leaves the menu open, and the arrows pass it by", () => {
    const [first, off, last] = [vi.fn(), vi.fn(), vi.fn()];
    const { list, lines, key } = opened([
      { label: "First", action: first },
      { label: "Off", off: "Not now", action: off },
      { label: "Last", action: last },
    ]);
    expect(lines.map(isOff)).toEqual([false, true, false]);
    // It is no disabled button: a press on one would take the focus out of the menu.
    expect(lines[1].disabled).toBe(false);
    expect(document.activeElement).toBe(lines[0]);
    key("ArrowDown");
    expect(document.activeElement).toBe(lines[2]);
    key("ArrowDown");
    expect(document.activeElement).toBe(lines[0]);
    key("ArrowUp");
    expect(document.activeElement).toBe(lines[2]);
    lines[1].click();
    expect(off).not.toHaveBeenCalled();
    expect(list.hidden).toBe(false);
    lines[2].click();
    expect(last).toHaveBeenCalledTimes(1);
    expect(list.hidden).toBe(true);
  });

  test("whether a line can be picked is read anew each time the menu opens", () => {
    const later: MenuItem = { label: "Later", action: () => {} };
    const { button, lines } = opened([{ label: "First", action: () => {} }, later]);
    expect(isOff(lines[1])).toBe(false);
    button.click();
    later.off = "Not now";
    button.click();
    expect(isOff(lines[1])).toBe(true);
    // The reason stands in the line's grey sub-line, not in a tip over the menu.
    expect(lines[1].querySelector(".sub")?.textContent).toBe("Not now");
    expect(lines[1].classList.contains("two")).toBe(true);
    expect(offReason(lines[1])).toBeNull();
    button.click();
    later.off = undefined;
    button.click();
    expect(isOff(lines[1])).toBe(false);
    expect(lines[1].querySelector<HTMLElement>(".sub")?.hidden).toBe(true);
    expect(lines[1].classList.contains("two")).toBe(false);
  });

  test("a menu that begins with a line that cannot be picked opens with the focus on the first that can", () => {
    const none = () => {};
    const { lines } = opened([
      { label: "Off", off: "Not now", action: none },
      { label: "On", action: none },
    ]);
    expect(document.activeElement).toBe(lines[1]);
  });

  test("a floating menu goes with its button as what the button stands in scrolls, and closes once the button has left its view", () => {
    const at = (node: HTMLElement, top: number, bottom: number, left = 0, right = 300) =>
      (node.getBoundingClientRect = () => ({ top, bottom, left, right, width: right - left, height: bottom - top, x: left, y: top, toJSON: () => ({}) }));
    const button = el("button", { type: "button" }, "Open");
    const node = menuOn(button, [{ label: "One", action: () => {} }], true);
    const scroller = el("div", null, node);
    document.body.append(scroller);
    at(scroller, 0, 400);
    at(button, 100, 120, 50, 80);
    button.click();
    const list = node.querySelector<HTMLElement>(".pop")!;
    // A reply's text coming in scrolls the chat to its bottom: the button stays in view, the menu with it.
    at(button, 200, 220, 50, 80);
    scroller.dispatchEvent(new Event("scroll"));
    expect([list.hidden, list.style.left, list.style.top]).toEqual([false, "50px", "226px"]);
    at(button, 450, 470, 50, 80);
    scroller.dispatchEvent(new Event("scroll"));
    expect(list.hidden).toBe(true);
  });
});

describe("askUnder", () => {
  test("asks on a line of its own under the row, the row whole and its tools hidden; Cancel brings the tools back and focuses the opener", () => {
    const opener = el("button", null, "More");
    const tools = el("div", null, el("button", null, "Use"), opener);
    const row = el("div", { className: "item" }, el("span", null, "Ann"), tools);
    document.body.append(el("div", null, row));
    askUnder(tools, opener, "Delete?", "Delete", () => {});
    const asking = row.nextElementSibling as HTMLElement;
    expect(asking.className).toContain("confirm");
    expect(asking.textContent).toContain("Delete?");
    expect(row.textContent).toBe("AnnUseMore");
    expect(tools.hidden).toBe(true);
    expect(document.activeElement?.textContent).toBe("Cancel");
    (document.activeElement as HTMLElement).click();
    expect(row.nextElementSibling).toBeNull();
    expect(tools.hidden).toBe(false);
    expect(document.activeElement).toBe(opener);
  });
});

describe("menuDeleting", () => {
  test("its red last line asks under the line; Cancel gives the focus back to the …", () => {
    const done = vi.fn();
    const more = menuDeleting("More", [{ label: "Edit", action: () => {} }], { label: "Delete", question: () => "Delete it?", yes: "Delete", action: done });
    const tools = el("div", null, more);
    const row = el("div", { className: "item" }, el("span", null, "Ann"), tools);
    document.body.append(el("div", null, row));
    const button = more.querySelector("button")!;
    button.click();
    const line = [...more.querySelectorAll<HTMLElement>("[role=menuitem]")].find((one) => one.textContent === "Delete")!;
    expect(line.className).toMatch(/danger/);
    line.click();
    const asking = row.nextElementSibling as HTMLElement;
    expect([asking.textContent?.includes("Delete it?"), tools.hidden]).toEqual([true, true]);
    asking.querySelector<HTMLElement>(".btn-danger-fill")!.click();
    expect(done).toHaveBeenCalledOnce();
    (document.activeElement as HTMLElement).click();
    expect(document.activeElement).toBe(button);
  });
});

describe("withoutBrowserMenu", () => {
  const rightClick = (target: Element) => target.dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true, button: 2 }));

  test("takes the browser's menu away everywhere but in a text field", () => {
    const stop = new AbortController();
    withoutBrowserMenu(document, stop.signal);
    const edit = el("div", null);
    edit.setAttribute("contenteditable", "true");
    const inside = el("span", null, "text");
    edit.append(inside);
    const [text, area, search, check, link, plain] = [el("input", { type: "text" }), el("textarea"), el("input", { type: "search" }), el("input", { type: "checkbox" }), el("a", { href: "#/chats" }, "Chats"), el("p", null, "words")];
    document.body.append(text, area, search, check, link, plain, edit);
    // Prevented: the browser's menu is not shown. Not prevented: the system's own, with cut, copy and paste.
    expect([link, plain, check].map((node) => !rightClick(node))).toEqual([true, true, true]);
    expect([text, area, search, edit, inside].map((node) => !rightClick(node))).toEqual([false, false, false, false, false]);
    stop.abort();
  });
});

describe("pressedOutside", () => {
  const press = (target: Node) => target.dispatchEvent(new Event("pointerdown", { bubbles: true }));

  test("closes on a press outside what is inside, only where it listens, until its signal ends", () => {
    const [over, inside, beside, elsewhere] = [el("div"), el("button"), el("p"), el("nav")];
    over.append(inside, beside);
    document.body.append(over, elsewhere);
    const stop = new AbortController();
    const away = vi.fn();
    pressedOutside(() => [inside], away, stop.signal, over);
    press(inside);
    press(elsewhere);
    expect(away).not.toHaveBeenCalled();
    press(beside);
    expect(away).toHaveBeenCalledTimes(1);
    stop.abort();
    press(beside);
    expect(away).toHaveBeenCalledTimes(1);
  });

  test("listens on the whole document when given no node", () => {
    const [inside, elsewhere] = [el("button"), el("nav")];
    document.body.append(inside, elsewhere);
    const stop = new AbortController();
    const away = vi.fn();
    pressedOutside(() => [inside], away, stop.signal);
    press(elsewhere);
    expect(away).toHaveBeenCalledTimes(1);
    stop.abort();
  });
});

describe("menuAt", () => {
  test("a change of screen closes it (main.ts `drawn`), as a hashchange does", () => {
    const button = document.body.appendChild(el("button"));
    const open = menuAt(button, [{ label: "Delete", action: () => undefined }], 10, 10, true);
    expect(document.body.querySelector(".at-pointer")).not.toBeNull();
    closeMenus();
    expect(open.aborted).toBe(true);
    expect(document.body.querySelector(".at-pointer")).toBeNull();
    button.remove();
  });
});
