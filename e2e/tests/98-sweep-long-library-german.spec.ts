import { AREAS, sweepSpec } from "../sweep";

// The sweep (e2e/sweep.ts, `sweepSpec`) of the library area's screens in German, every text long (e2e/long-text.ts) of
// seed 248. Part of `npm test`. Run: npx playwright test 98-sweep-long-library-german.
sweepSpec(AREAS.library, true, 248);
