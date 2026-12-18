import { AREAS, sweepSpec } from "../sweep";

// The sweep (e2e/sweep.ts, `sweepSpec`) of the settings area's screens in English, every text long (e2e/long-text.ts)
// of seed 250; the seeds 248-251 together give every field every kind. Part of `npm test`.
// Run: npx playwright test 98-sweep-long-settings-250.
sweepSpec(AREAS.settings, false, 250);
