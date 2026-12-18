import { AREAS, sweepSpec } from "../sweep";

// The long sweep (e2e/sweep.ts, `sweepSpec`) of the library area's screens in the theme whose fonts draw widest
// (`widestTheme`), every text long of seed 248. Part of `npm test`. Run: npx playwright test 98-sweep-long-library-look.
sweepSpec(AREAS.library, false, 248, "widest-font");
