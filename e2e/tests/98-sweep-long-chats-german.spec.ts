import { AREAS, sweepSpec } from "../sweep";

// The sweep (e2e/sweep.ts, `sweepSpec`) of the chats area's screens in German, every text long (e2e/long-text.ts) of
// seed 248. Part of `npm test`. Run: npx playwright test 98-sweep-long-chats-german.
sweepSpec(AREAS.chats, true, 248);
