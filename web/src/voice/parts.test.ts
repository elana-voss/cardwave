// What of a message is the character's speech and what is narration, a case per rule.
import { expect, test } from "vitest";
import { parts } from "./parts";

/** A message's stretches, speech in angle brackets. */
const told = (text: string) => parts(text).map((one) => (one.speech ? `<${one.text.trim()}>` : one.text.trim()));

test("quoted lines are speech and the rest is narration", () => {
  expect(told('She looks up. "Come in, it is cold," she says. “Sit.”')).toEqual(["She looks up.", '<"Come in, it is cold,">', "she says.", "<“Sit.”>"]);
  expect(told("Sie nickt. „Ja.“")).toEqual(["Sie nickt.", "<„Ja.“>"]);
  expect(told("彼女は笑う。「行きましょう。」")).toEqual(["彼女は笑う。", "<「行きましょう。」>"]);
});

test("a line broken off by a dash is a spoken line", () => {
  expect(told("He turns. “Wait—” The door shuts.")).toEqual(["He turns.", "<“Wait—”>", "The door shuts."]);
});

test("a word or title in quotes is no speech", () => {
  expect(told('She read "War and" to him. "I liked it."')).toEqual(['She read "War and" to him.', '<"I liked it.">']);
  // With no other line, the message goes by its italics.
  expect(told('*He opens "Dune".* Do you know it?')).toEqual(['He opens "Dune".', "<Do you know it?>"]);
  expect(told('My "friend" is late.')).toEqual(['<My "friend" is late.>']);
});

test("more than two words in quotes are a spoken line without a sign too", () => {
  expect(told('"I will come" he says.')).toEqual(['<"I will come">', "he says."]);
});

test("marks inside a quote belong to it, and a quote inside italics is speech", () => {
  expect(told('"I *really* **do** <u>mean</u> it." He nods.')).toEqual(['<"I really do mean it.">', "He nods."]);
  expect(told('*She smiles. "Come in, then." She waits.*')).toEqual(["She smiles.", '<"Come in, then.">', "She waits."]);
});

test("without a spoken line the italics are narration and the rest is speech", () => {
  expect(told("*She smiles.* Come in.\n\n*The door shuts.*")).toEqual(["She smiles.", "<Come in.>", "The door shuts."]);
  expect(told("Hi! *waves* How are you?")).toEqual(["<Hi!>", "waves", "<How are you?>"]);
  expect(told("Come in, *she says* and I do. *She nods* *and smiles* Well.")).toEqual(["<Come in,>", "she says", "<and I do.>", "She nods and smiles", "<Well.>"]);
});

test("italics within a sentence are emphasis, whatever their length", () => {
  expect(told("I *really do* mean it. *She waits.*")).toEqual(["<I really do mean it.>", "She waits."]);
  expect(told("I know *He smiles. A pause.* and you too")).toEqual(["<I know>", "He smiles. A pause.", "<and you too>"]);
  expect(told("Yes\n*nods*\nfine")).toEqual(["<Yes>", "nods", "<fine>"]);
});

test("a message with neither is all speech, as one stretch", () => {
  expect(told("Come in.\n\nIt is **late**.")).toEqual(["<Come in.\n\nIt is late.>"]);
  expect(parts("")).toEqual([]);
});

test("a stretch without a letter or digit joins the one before, else the one after", () => {
  expect(told('"Go now." — "I will not."')).toEqual(['<"Go now." — "I will not.">']);
  expect(told("*~* Hello there.")).toEqual(["<~ Hello there.>"]);
  expect(told("…")).toEqual(["<…>"]);
});

test("a sign that ends the sentence before is not read alone", () => {
  expect(told("*He waves*. Come in.")).toEqual(["He waves.", "<Come in.>"]);
});

test("code, links and pictures are read by their words, as without two voices", () => {
  expect(told('She taps `x = 1`. "See [the map](https://example.com/map) ![a lamp](https://example.com/l.png)."')).toEqual(["She taps x = 1.", '<"See the map .">']);
});

test("quotes within the plain words of a message whose italics narrate are no spoken lines", () => {
  expect(told('*She laughs.* You call that "cooking." I call it arson.')).toEqual(["She laughs.", '<You call that "cooking." I call it arson.>']);
  expect(told('*She smiles.* Have you read "War and Peace"? I love it.')).toEqual(["She smiles.", '<Have you read "War and Peace"? I love it.>']);
  expect(told('*She smiles.* "Come in." She waits.')).toEqual(["She smiles.", '<"Come in.">', "She waits."]);
  expect(told('She *really* smiles and says "Come in." He does.')).toEqual(["She really smiles and says", '<"Come in.">', "He does."]);
});

test("a line ended by a hyphen, a tilde or another script's sign is a spoken line", () => {
  for (const line of ["Wait-", "W-wait--", "Hmm~", "ہاں۔", "Այո։", "አዎ።"]) expect(told(`He turns. "${line}" He goes.`)).toEqual(["He turns.", `<"${line}">`, "He goes."]);
});

test("a sign of a script without spaces goes with the narration it ends", () => {
  expect(told("*彼は手を振る*。入って。")).toEqual(["彼は手を振る。", "<入って。>"]);
});
