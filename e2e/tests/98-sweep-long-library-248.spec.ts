import { AREAS, sweepSpec } from "../sweep";

// The sweep (e2e/sweep.ts, `sweepSpec`) of the library area's screens in English, every text long (e2e/long-text.ts)
// of seed 248; the seeds 248-251 together give every field every kind. Part of `npm test`.
// Run: npx playwright test 98-sweep-long-library-248.
sweepSpec(AREAS.library, false, 248);
