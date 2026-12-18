// text-fit.ts's parts without a browser's layout: the line-break replacement, the caret it keeps, and a path's middle cuts (the rest, and
// the middle cut fitted to its box: e2e/tests/10-text-fit.spec.ts, 80-card-folder.spec.ts), and which fields its
// observers let go. ResizeObserver is a fake set before any field is made: the module makes its observers once.
import { describe, expect, it, vi } from "vitest";
import { fitField, letGo, middleCuts, oneLine } from "./text-fit";

/** Each observer made, with what it watches; `seen` calls its callback as a browser does for a shown target. */
const observers: { targets: Set<Element>; seen: (target: Element) => void }[] = [];
vi.stubGlobal(
  "ResizeObserver",
  class {
    targets = new Set<Element>();
    seen: (target: Element) => void;
    constructor(callback: ResizeObserverCallback) {
      this.seen = (target) => callback([{ target, contentRect: { width: 100, height: 20 } } as unknown as ResizeObserverEntry], this as unknown as ResizeObserver);
      observers.push(this);
    }
    observe(target: Element) {
      this.targets.add(target);
    }
    unobserve(target: Element) {
      this.targets.delete(target);
    }
    disconnect() {
      this.targets.clear();
    }
  },
);
const watched = (target: Element) => observers.some((one) => one.targets.has(target));

describe("oneLine", () => {
  it("makes each run of line breaks, with the spaces around it, one space, and leaves other spaces", () => {
    expect(oneLine("a\nb")).toBe("a b");
    expect(oneLine("a \r\n\r\n  b\u2028c\u2029d")).toBe("a b c d");
    expect(oneLine("a  b\tc")).toBe("a  b\tc");
  });
});

describe("middleCuts", () => {
  it("answers the path whole, then cut in its middle a part more each time, down to its start and its own name", () => {
    expect(middleCuts("C:\\Users\\someone\\OneDrive\\Documents")).toEqual([
      "C:\\Users\\someone\\OneDrive\\Documents",
      "C:\\Users\\someone\\…\\Documents",
      "C:\\Users\\…\\Documents",
      "C:\\…\\Documents",
    ]);
    expect(middleCuts("/home/someone/x/cards")).toEqual(["/home/someone/x/cards", "/home/someone/…/cards", "/home/…/cards"]);
  });

  it("keeps a start of separators whole, takes one at the end as no part, and leaves a short path or a sentence whole", () => {
    expect(middleCuts("\\\\srv\\share\\a\\b")).toEqual(["\\\\srv\\share\\a\\b", "\\\\srv\\share\\…\\b", "\\\\srv\\…\\b"]);
    expect(middleCuts("C:\\a\\b\\cards\\")).toEqual(["C:\\a\\b\\cards\\", "C:\\a\\…\\cards", "C:\\…\\cards"]);
    expect(middleCuts("D:\\cards")).toEqual(["D:\\cards"]);
    expect(middleCuts("Card files in a folder")).toEqual(["Card files in a folder"]);
  });
});

describe("a field of one line", () => {
  it("keeps the caret after the same words when its last net takes line breaks out", () => {
    const field = document.createElement("textarea");
    document.body.append(fitField(field, { oneLine: true }));
    field.value = "a \n\n\n b|cd";
    field.setSelectionRange(8, 8);
    field.dispatchEvent(new Event("input"));
    expect(field.value).toBe("a b|cd");
    expect(field.selectionStart).toBe(4);
    field.remove();
  });
});

describe("the observers of fitted fields", () => {
  it("let go of a field when its screen ends, not when its tab's kept screen merely leaves the page", () => {
    const screen = () => {
      const node = document.createElement("div");
      node.toggleAttribute("data-tab", true);
      const field = document.createElement("textarea");
      node.append(fitField(field, { lines: 2 }));
      document.body.append(node);
      for (const one of observers) if (one.targets.has(field)) one.seen(field);
      return { node, field };
    };
    const kept = screen();
    const ended = screen();
    kept.node.remove();
    ended.node.removeAttribute("data-tab");
    letGo(ended.node);
    expect(watched(ended.field)).toBe(false);
    expect(watched(kept.field)).toBe(true);
    ended.node.remove();
  });

  it("let go of a field never shown (hidden) taken out of a kept screen, at the screen's end after it was in the page", () => {
    const kept = document.createElement("div");
    kept.toggleAttribute("data-tab", true);
    const field = document.createElement("textarea");
    const hidden = fitField(field, { lines: 2 });
    kept.append(hidden);
    document.body.append(kept);
    const other = document.createElement("div");
    letGo(other);
    expect(watched(field)).toBe(true);
    hidden.remove();
    letGo(other);
    expect(watched(field)).toBe(false);
    kept.remove();
  });
});
