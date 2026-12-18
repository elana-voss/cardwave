import { sweepSpec } from "../sweep";

// The long sweep (e2e/sweep.ts, `sweepSpec`) of a card and its chat at 390 and 320 px with the largest text size and
// Compact, every text long of seed 248. Part of `npm test`. Run: npx playwright test 98-sweep-long-large.
sweepSpec(["card", "chat"], false, 248, "large-compact");
