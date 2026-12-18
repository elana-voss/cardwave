// A tab's own list of the pages it showed, for the title bar's back and forward arrows (tabs.ts `travel`): the pages
// in order and where the tab is among them, at most `TRAIL_MAX`, the oldest dropped first. A page shown anew after a
// step back cuts off what was ahead, as a browser's history does. Trap: a page shown again at once (the same address)
// is not a new page.
export const TRAIL_MAX = 50;

export interface Trail {
  pages: string[];
  at: number;
}

/** A trail that holds only `address`. */
export const trailOf = (address: string): Trail => ({ pages: [address], at: 0 });

/** Notes that the tab now shows `address`. */
export function record(trail: Trail, address: string): void {
  if (trail.pages[trail.at] === address) return;
  trail.pages.splice(trail.at + 1, trail.pages.length, address);
  if (trail.pages.length > TRAIL_MAX) trail.pages.splice(0, trail.pages.length - TRAIL_MAX);
  trail.at = trail.pages.length - 1;
}

/** Is there a page before (`by` -1) or after (1) the one shown. */
export const reaches = (trail: Trail, by: 1 | -1): boolean => trail.at + by >= 0 && trail.at + by < trail.pages.length;

/**
 * The index of the nearest page in the direction `by` that is not gone, and the gone pages met on the way taken out
 * of the trail; -1 where there is none.
 */
export async function nearest(trail: Trail, by: 1 | -1, gone: (address: string) => Promise<boolean>): Promise<number> {
  let i = trail.at + by;
  while (i >= 0 && i < trail.pages.length) {
    if (!(await gone(trail.pages[i]))) return i;
    trail.pages.splice(i, 1);
    if (by < 0) {
      trail.at--;
      i--;
    }
  }
  return -1;
}
