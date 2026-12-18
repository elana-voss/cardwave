import { AREAS, sweepSpec } from "../sweep";

// The long sweep (e2e/sweep.ts, `sweepSpec`) of the chats area's screens in the theme whose fonts draw widest
// (`widestTheme`), every text long of seed 248. Part of `npm test`. Run: npx playwright test 98-sweep-long-chats-look.
sweepSpec(AREAS.chats, false, 248, "widest-font");
