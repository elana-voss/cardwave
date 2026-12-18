// Long texts for the sweep's long run (specs 98-sweep-long-<area>, e2e/sweep.ts `sweepSpec` with `long`): `longTexts`
// answers, for each text `seed` writes, one of four kinds in turn (`KINDS`): words with one run of signs without a
// space inside, in one script drawn from `SCRIPTS` (Latin, CJK, Hebrew written right to left, emoji); the short
// text, then letters without a space (a name: no space at all); words to the field's server limit exactly; or the short text alone (the small end; an empty text is what the usual sweep's unset fields show).
// The kind of the n-th text is KINDS[(seed + n) % 4], so the seeds s..s+3 give every field every kind; the lengths
// (1 sign past the short text up to the field's limit, at most 2000, counted in code points as the server counts
// characters) come from a generator of that seed. The seed is `SWEEP_SEED` when set, else the spec file's own
// (98-sweep-long-<area>-<seed>), else the time; a failing sweep names it, so `SWEEP_SEED=<n>` runs the same texts again.
//
// Trap: a field the server holds to a length (an account's name 40, an entry's name 64, a chat's title 100, a
// written tool's description 300, a preset's name 60) is asked for with its `most`, or the seed is refused. The short
// text stays at the start, so the seed still finds what it wrote.

/** Makes a text for a field from its short text (kept at the start) and its longest length. */
export interface Texts {
  (short: string, most?: number): string;
  readonly seed: number;
}

/** The kinds of text, given to the fields in turn. */
export const KINDS = ["words", "no space", "at the limit", "short"] as const;

/** The scripts of the run without a space, each one code point a sign: Latin, CJK, Hebrew (right to left), emoji. */
export const SCRIPTS = [
  Array.from("abcdefghijklmnopqrstuvwxyz"),
  Array.from({ length: 500 }, (_, at) => String.fromCodePoint(0x4e00 + at)),
  Array.from({ length: 27 }, (_, at) => String.fromCodePoint(0x5d0 + at)),
  Array.from({ length: 80 }, (_, at) => String.fromCodePoint(0x1f600 + at)),
] as const;

/** The longest text a field without a limit of its own is given. */
const LONGEST = 2000;

/** mulberry32: a small seeded generator of numbers in [0, 1). */
function generator(seed: number): () => number {
  let state = seed >>> 0;
  return () => {
    state = (state + 0x6d2b79f5) >>> 0;
    let t = state;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

/** The seed of this run: `SWEEP_SEED`, else the spec file's `own`, else one taken from the time. */
export function runSeed(own?: number): number {
  const set = Number(process.env.SWEEP_SEED);
  return Number.isInteger(set) && set > 0 ? set : (own ?? (Date.now() % 1_000_000_000) + 1);
}

/** Texts of the seed's kinds: words of 2 to 12 letters around one run of 30 to 160 signs of one script, or letters alone. */
export function longTexts(seed: number): Texts {
  const random = generator(seed);
  const between = (low: number, high: number) => low + Math.floor(random() * (high - low + 1));
  const word = (length: number, signs: readonly string[] = SCRIPTS[0]) => Array.from({ length }, () => signs[between(0, signs.length - 1)]).join("");
  let n = 0;
  const text = (short: string, most = LONGEST) => {
    const kind = KINDS[(seed + n++) % KINDS.length];
    const top = Math.min(most, LONGEST);
    if (kind === "short" || top <= short.length) return [...short].slice(0, top).join("");
    const length = kind === "at the limit" ? top : between(short.length + 1, top);
    if (kind === "no space") return `${short}${word(length - short.length)}`;
    const words: string[] = [];
    for (let size = short.length; size < length; size += words.at(-1)!.length + 1) words.push(word(between(2, 12)));
    words.splice(between(0, words.length), 0, word(between(30, 160), SCRIPTS[between(0, SCRIPTS.length - 1)]));
    // A cut never ends in a space, so the text is as long as asked or one sign shorter; a cut counts code points.
    return [...`${short} ${words.join(" ")}`].slice(0, length).join("").trimEnd();
  };
  return Object.assign(text, { seed });
}
