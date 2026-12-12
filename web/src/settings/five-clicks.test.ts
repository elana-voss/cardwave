import { describe, expect, it } from "vitest";
import { clicksWithin } from "./five-clicks";

/** Clicks at the given milliseconds; answers how often `then` ran. */
function ran(at: number[]): number {
  let times = 0;
  let clock = 0;
  const click = clicksWithin(5, 3000, () => times++, () => clock);
  for (const time of at) {
    clock = time;
    click();
  }
  return times;
}

describe("clicksWithin", () => {
  it("runs on the fifth click within three seconds, not on four, nor on five spread wider", () => {
    expect(ran([0, 500, 1000, 1500, 3000])).toBe(1);
    expect(ran([0, 500, 1000, 1500])).toBe(0);
    expect(ran([0, 800, 1600, 2400, 3200])).toBe(0);
    expect(ran([0, 800, 1600, 2400, 3200, 3300])).toBe(1);
  });
});
