// What play-as.ts repeats of the server, read from the server's source so that a change there fails here: the macro names
// of the character and the user and the limit of a persona's name. The Rust files are read, never edited.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { expect, test } from "vitest";
import { MAX_NAME, NAMES } from "./play-as";

const rust = (path: string) => readFileSync(join(process.cwd(), "..", "crates", path), "utf8");

test("the persona name's limit is the server's", () => {
  expect(rust("cw-library/src/personas.rs")).toContain(`const MAX_NAME: usize = ${MAX_NAME};`);
});

test("the macros play-as rewrites are the server's names of the character and the user, with its separators", () => {
  const source = rust("cw-prompt/src/macros.rs");
  const server = [...source.matchAll(/^\s*((?:"\w+"(?: \| )?)+) => self\.ctx\.(?:char|user)_name/gm)].flatMap((m) => [...m[1].matchAll(/"(\w+)"/g)].map((n) => n[1]));
  const web = /\((.+?)\)/.exec(NAMES.source)![1].split("|");
  expect(web.sort()).toEqual(server.sort());
  for (const separator of ['split_once("::")', "split_once(':')", "split_once(' ')"]) expect(source).toContain(separator);
});
