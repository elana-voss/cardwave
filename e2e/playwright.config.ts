import { defineConfig } from "@playwright/test";

export default defineConfig({
  testDir: "tests",
  // The run-throughs (9x-run-through-*) run only with RUN_THROUGHS=1: when asked, or as tools/check.sh's `run-throughs`;
  // the readme's screenshots (99-screenshots) only with SCREENSHOTS=1, never by tools/check.sh; a figure seen
  // (97-seen) only with SEEN=<figures>, never by tools/check.sh; the companion's video (99-companion-video), which asks
  // a live model, only with COMPANION_VIDEO=1, never by tools/check.sh. The long sweep (98-sweep-long-<area>-<seed
  // 248..251|german|look>, 98-sweep-long-large) runs always; tools/check.sh adds today's seed.
  testIgnore: [
    process.env.RUN_THROUGHS === "1" ? [] : [/run-through/],
    process.env.SCREENSHOTS === "1" ? [] : [/screenshots/],
    process.env.SEEN ? [] : [/97-seen/],
    process.env.COMPANION_VIDEO === "1" ? [] : [/companion-video/],
  ].flat(),
  // Spec files run beside each other, each on a server of its own (test.ts); a file's tests run one after the other.
  workers: 4,
  // Builds the UI and the server once, and cleans up after the run.
  globalSetup: "./server.mjs",
  // WEBKIT=1: Playwright's own WebKit, the stand-in for Linux's window (WebKitGTK; run in WSL, 154), where the stored
  // pictures are not compared: they are Windows' Chromium's, and a picture differs by machine.
  use: { browserName: process.env.WEBKIT === "1" ? "webkit" : "chromium", headless: true },
  ignoreSnapshots: process.env.WEBKIT === "1",
  // A picture of a screen is compared exactly: Playwright's own threshold lets a small change of a colour pass.
  expect: { toHaveScreenshot: { threshold: 0, maxDiffPixels: 0 } },
});
