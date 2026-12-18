// The story director's testing view (view.ts): its words where no state is kept, a node's line with its timers and
// whether its condition holds, a kept reply's sections in spec 13's order, and that turn's lines in words: the roll
// with its rate and pressure (lost, won with none ready, two drawn at Total chaos), a fired node's effects and the
// changes not applied, the block or none, the director not due, failed (an unreadable answer's reason), played
// again or ran with what of its answer was mended, refused or dropped; every selector's words and an unknown code
// shown as it came; its lists of names joined by the language's comma. How it looks is the browser tests'.
import { afterEach, expect, test } from "vitest";
import type { Shown } from "../../api/generated/Shown";
import type { TurnRecord } from "../../api/generated/TurnRecord";
import type { KeptAnswer } from "../../api/generated/KeptAnswer";
import { useLanguage, wording } from "../../language/language";
import { nodeLine, nodesView } from "./view";

afterEach(() => useLanguage("en"));

const record: TurnRecord = {
  turn: 3,
  roll: { likelihood: 0.45, rate: 0.35, pressure: 0.1, won: true, ready: ["storm", "knock"], drawn: "storm" },
  second: null,
  fired: [{ name: "storm", kind: "event", effects: { changes: [], goal: null, phase: null, scene_change: false } }],
  dropped: [],
  phase_ended: false,
  scene_ended: false,
  follow_ups: [],
  pushed_out: [],
  director: { run: "director", outcome: "ran", input: 800, output: 120, estimated: false },
};
const answer: KeptAnswer = {
  run: "director",
  text: "{\"goal\": \"Leave.\"}",
  verdicts: [
    { verdict: "mended", part: "nodes.0", why: "limited" },
    { verdict: "refused", part: "nodes.1", why: "no_character" },
    { verdict: "dropped", part: "nodes.2", why: "over_count" },
  ],
  unread: null,
};
const shown: Shown = {
  message_id: 4,
  answer,
  view: {
    turn: 3,
    goal: "Find the lighthouse",
    phase: "rising",
    place: "the harbour",
    time_of_day: "dusk",
    present: ["Mira", "you"],
    details: ["a broken lamp", "rain on the glass"],
    characters: [{ id: "1", values: [{ name: "fear", value: -0.456 }, { name: "joy", value: 0.2 }] }],
    pool: [{ name: "storm", kind: "event", chance: 0.25, wait: 2, lifetime: 4, quiet_through: 5, holds: true }],
    block: "[Story direction] A storm.",
    record,
  },
};
/** The view of `shown` with the record and answer changed, as a section's lines by its heading; a change may hold a
 * code the generated types do not know, as a newer server's could. */
const lines = (change: { record?: object; answer?: object | null; block?: string | null }) => {
  const rows = nodesView({
    ...shown,
    answer: (change.answer === undefined ? answer : change.answer) as KeptAnswer | null,
    view: { ...shown.view, record: { ...record, ...change.record } as TurnRecord, block: change.block === undefined ? shown.view.block : change.block },
  });
  return Object.fromEntries(rows.map((row) => [row.querySelector("h3")?.textContent, [...row.querySelectorAll("p, pre")].map((line) => line.textContent)]));
};

test("with no kept state the view says so in words", () => {
  expect(nodesView(null).map((row) => row.textContent)).toEqual(["No story director state yet: the next reply sets it up."]);
});

test("a node's line holds its kind, chance, timers, and whether its condition holds", () => {
  expect(nodeLine(shown.view.pool[0]!)).toBe("storm · event · chance 0.25 · wait 2 · lasts 4 · quiet through 5 · holds now");
  expect(nodeLine({ ...shown.view.pool[0]!, lifetime: 3, quiet_through: null, holds: false })).toBe("storm · event · chance 0.25 · wait 2 · lasts 3 · quiet through – · does not hold");
});

test("a kept reply shows the turn, goal, phase and scene with its details, the values, that turn, the block, the pool and the answer", () => {
  const rows = nodesView(shown);
  expect(rows.map((row) => row.querySelector("h3")?.textContent)).toEqual(["Turn 3", "Characters", "That turn", "The block as sent", "Pool", "The director's answer"]);
  expect(rows[0]!.textContent).toContain("Scene: the harbour, dusk; present: Mira, you");
  expect([...rows[0]!.querySelectorAll("p")].slice(-2).map((line) => line.textContent)).toEqual(["a broken lamp", "rain on the glass"]);
  expect(rows[1]!.textContent).toContain("1: fear -0.46, joy 0.2");
  expect(lines({})["The block as sent"]).toEqual(["[Story direction] A storm."]);
});

test("a lost roll says so, with the nodes ready and none drawn", () => {
  expect(lines({ record: { roll: { likelihood: 0.25, rate: 0.15, pressure: 0.1, won: false, ready: ["knock"], drawn: null }, fired: [] } })["That turn"]).toEqual([
    "Roll at likelihood 0.25 (rate 0.15, pressure 0.1): lost",
    "Ready: knock",
    "Drawn: none",
  ]);
});

test("a roll's selector shows an unknown code as it came, never as won or lost", () => {
  expect(wording("nodes-roll", { likelihood: "0.5", rate: "0.5", pressure: "0", won: "maybe" })).toBe("Roll at likelihood 0.5 (rate 0.5, pressure 0): maybe");
  expect(wording("nodes-roll-second", { likelihood: "0.5", won: "maybe" })).toBe("Second roll at likelihood 0.5: maybe");
});

test("a won roll with no node ready says none was ready or drawn", () => {
  expect(lines({ record: { roll: { likelihood: 0.45, rate: 0.35, pressure: 0.1, won: true, ready: [], drawn: null }, fired: [] } })["That turn"]).toEqual([
    "Roll at likelihood 0.45 (rate 0.35, pressure 0.1): won",
    "Ready: none",
    "Drawn: none",
  ]);
});

test("at Total chaos the second draw follows the first, and what fired and changed is told", () => {
  const second = { likelihood: 0.5, rate: 0.5, pressure: 0, won: true, ready: ["knock"], drawn: "knock" };
  const fired = [...record.fired, { ...record.fired[0]!, name: "knock" }];
  const change = { second, fired, phase_ended: true, scene_ended: true, follow_ups: ["after the storm"], pushed_out: ["rain"], dropped: [{ no_character: { character: "9" } }] };
  expect(lines({ record: change })["That turn"]).toEqual([
    "Roll at likelihood 0.45 (rate 0.35, pressure 0.1): won",
    "Ready: storm, knock",
    "Drawn: storm",
    "Second roll at likelihood 0.5: won",
    "Ready: knock",
    "Drawn: knock",
    "Fired: storm (event), knock (event)",
    "storm changed nothing",
    "knock changed nothing",
    "The phase ended",
    "The scene changed",
    "Follow-ups entered: after the storm",
    "Pushed out: rain",
    "Not applied: 9 is not in the chat",
  ]);
});

test("a fired node's line tells each of its effects, and each change not applied with why", () => {
  const changes = [
    { value: { character: "1", target: { emotion: "joy" }, by: 0.1 } },
    { value: { character: "1", target: { toward: "trust" }, by: -0.25 } },
    { know: { character: "1", topic: "the key", value: true, sure: 0.8 } },
    { flag: { character: null, name: "door", value: "open" } },
    { flag: { character: "2", name: "hurt", value: 3 } },
    { event: { line: "A storm breaks", weight: 1 } },
  ];
  const fired = [{ name: "storm", kind: "event", effects: { changes, goal: "Leave", phase: "aftermath", scene_change: true } }];
  const dropped = [
    { no_character: { character: "9" } },
    { locked: { character: "1", emotion: "anger" } },
    { flags_full: { character: null, name: "bell" } },
    { flags_full: { character: "2", name: "scar" } },
  ];
  const turn = lines({ record: { fired, dropped } })["That turn"]!;
  expect(turn.slice(3)).toEqual([
    "Fired: storm (event)",
    "storm changed: 1: joy +0.1; 1: trust -0.25; 1: knows the key: true (sure 0.8); flag door: open; 2: flag hurt: 3; event log: A storm breaks; goal: Leave; phase: aftermath; the scene changes",
    "Not applied: 9 is not in the chat; 1: anger is locked; flag bell: no room for a new flag; 2: flag scar: no room for a new flag",
  ]);
});

test("with no block sent the view says so", () => {
  expect(lines({ block: null })["The block as sent"]).toEqual(["None was sent"]);
});

test("the director's answer: not due, failed in each way, or ran with mended beside refused and dropped", () => {
  const answerOf = (outcome: string | null, kept: object | null = null) =>
    lines({ record: { director: outcome === null ? null : { ...record.director, outcome } }, answer: kept })["The director's answer"];
  expect(answerOf(null)).toEqual(["Not due this turn"]);
  expect(answerOf("failed")).toEqual(["It failed: the call failed"]);
  expect(answerOf("timed_out")).toEqual(["It failed: it timed out"]);
  expect(answerOf("unreadable", { ...answer, verdicts: [], unread: "no_object" })).toEqual([
    "It failed: its answer could not be read",
    "Why it could not be read: it holds no JSON object",
    answer.text,
  ]);
  expect(answerOf("cut")).toEqual(["It failed: its answer was cut off"]);
  expect(answerOf("played_again", answer)!.slice(0, 2)).toEqual(["Played again: the answer kept", answer.text]);
  expect(answerOf("some_new_code")).toEqual(["some_new_code"]);
  expect(answerOf("ran", answer)).toEqual([
    "It ran",
    answer.text,
    "mended · nodes.0 · set to its nearest limit, or raised by a rule",
    "refused · nodes.1 · it names a character not in the chat",
    "dropped · nodes.2 · past the number of nodes that holds",
  ]);
  expect(answerOf("ran")).toEqual(["It ran", "None kept"]);
  const verdicts = ["over_count", "over_drop", "not_asked", "quoted", "line_too_soon", "repeated", "some_new_reason"].map((why) => ({ verdict: "dropped", part: "nodes.0", why }));
  expect(answerOf("ran", { ...answer, verdicts: [...verdicts, { verdict: "cut", part: "line" }, { verdict: "some_new_verdict", part: "goal", why: "x" }] })!.slice(2)).toEqual([
    "dropped · nodes.0 · past the number of nodes that holds",
    "dropped · nodes.0 · past the most names to drop",
    "dropped · nodes.0 · not asked of this run",
    "dropped · nodes.0 · it held a quotation mark",
    "dropped · nodes.0 · a line was shown on one of the two turns before",
    "dropped · nodes.0 · a name to drop given again",
    "dropped · nodes.0 · some_new_reason",
    "cut · line",
    "some_new_verdict · goal · x",
  ]);
  expect(lines({ record: { director: { ...record.director, run: "setup" } } })["The director's answer"]!.slice(0, 2)).toEqual(["The setup run", "It ran"]);
});

test("each reason a part was mended or refused for is told in words, an unknown code as it came", () => {
  const words = {
    not_a_part: "no answer holds this part",
    not_a_list: "not a list",
    not_a_text: "not a text",
    not_true_or_false: "neither true nor false",
    not_an_object: "not an object",
    unreadable: "its form could not be read",
    not_a_phase: "not a phase",
    not_a_time_of_day: "not a time of day",
    not_in_pool: "no node of the pool has this name",
    no_text: "it has no text",
    condition_not_a_text: "its condition is not a text",
    not_a_value: "no value a node can change",
    not_a_flag: "no flag of the chat or of a character",
    unknown_name: "it names something no condition can read",
    no_character: "it names a character not in the chat",
    bad_name: "a name too long or with signs other than letters, digits and underscores",
    condition_unreadable: "its condition could not be read",
    usual_taken: "unreadable: the usual value taken",
    limited: "set to its nearest limit, or raised by a rule",
    unknown_word: "a word not among its own: the usual value taken",
    name_missing_or_taken: "its name missing or taken: one given",
    scene_change_at_gentle: `a change of scene, left out at ${wording("nodes-dial-gentle")}`,
    over_follow_ups: "past the most follow-ups a node carries",
    follow_up_of_follow_up: "a follow-up below a follow-up's own follow-up",
    wrong_type: "an effect of the wrong type",
    some_new_code: "some_new_code",
  };
  const verdicts = Object.keys(words).map((why) => ({ verdict: "refused", part: "nodes.0", why }));
  expect(lines({ answer: { ...answer, verdicts } })["The director's answer"]!.slice(2)).toEqual(
    Object.values(words).map((word) => `refused · nodes.0 · ${word}`),
  );
});

test("each reason an answer could not be read for is told in words, an unknown code as it came", () => {
  const why = (unread: string) =>
    lines({ record: { director: { ...record.director, outcome: "unreadable" } }, answer: { ...answer, verdicts: [], unread } })["The director's answer"]![1];
  expect(["no_object", "not_json", "some_new_code"].map(why)).toEqual([
    "Why it could not be read: it holds no JSON object",
    "Why it could not be read: its object is not valid JSON",
    "Why it could not be read: some_new_code",
  ]);
});

test("every list of names in the view is joined by the language's own comma", () => {
  useLanguage("ja", "format-comma = 、");
  const second = { likelihood: 0.5, rate: 0.5, pressure: 0, won: true, ready: ["knock", "rain"], drawn: "knock" };
  const fired = [...record.fired, { ...record.fired[0]!, name: "knock" }];
  const all = lines({ record: { second, fired, follow_ups: ["a", "b"], pushed_out: ["c", "d"] } });
  const text = [...all["Turn 3"]!, ...all["Characters"]!, ...all["That turn"]!].join("\n");
  for (const joined of ["Mira、you", "fear -0.46、joy 0.2", "knock、rain", "storm (event)、knock (event)", "a、b", "c、d"]) expect(text).toContain(joined);
});
