// What panel.ts repeats of the server, read from the server's source so that a change there fails here: the cut of a
// tool call's words. The Rust file is read, never edited; its bare literal is matched as it stands.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { expect, test } from "vitest";
import { CUT_AT } from "./used-groups";

const rust = (path: string) => readFileSync(join(process.cwd(), "..", "crates", path), "utf8");

test("the cut of a tool call's words is the server's", () => {
  expect(rust("cw-coding/src/tools/used.rs")).toContain(`pub(crate) const MOST: usize = ${CUT_AT};`);
});
