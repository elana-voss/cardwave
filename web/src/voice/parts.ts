// Which of a message's words are the character's speech and which the narration, so that each is read aloud in its
// own voice (voice.ts). It parts over the marks as they are drawn (marks.ts):
// - quoted lines are speech and the rest narration, where a quote is a spoken line (`isLine`, `isMention`), not a word or title;
// - without such a line, italics are narration and the rest speech, but italics within a sentence are emphasis;
// - with neither, all of it is speech.
// Traps: what has no letter or digit is never a stretch of its own, as a voice would be asked to read a lone sign;
// one such joins the stretch before. Speech set off by a dash (Spanish, French) is not told from narration.
import { joined, type Mark, type Piece, read, WORD } from "../marks";

/** A stretch of a message, its marks taken out: speech, or else narration. */
export interface Stretch {
  text: string;
  speech: boolean;
}

/** A run of words with the outermost quote and italics it stands in, where it stands in one. */
interface Run {
  text: string;
  quote?: Piece;
  italics?: Piece;
}

/** A quote's end in a sentence's sign, a comma, or a dash or tilde that breaks it off, before its closing mark. */
const ENDS_AS_SPOKEN = /[.!?…‥。！？؟।॥۔።։,，、،—–~～〜-][^\p{L}\p{N}]*$/u;
/** A sentence's end within words: not the point of "3.5". */
const SENTENCE_END = /[…‥。！？؟।॥۔።։]|[.!?](?![\p{L}\p{N}])/u;
/** The signs that end the sentence before, at the start of what follows a mark (`"Go". She left.`). */
const CLOSING_SIGNS = /^(?:[.!?…,;:]+(?=\s)|[。！？、，；：।۔።։؟،]+)/;

const words = new Intl.Segmenter(undefined, { granularity: "word" });
const count = (text: string) => [...words.segment(text)].filter((word) => word.isWordLike).length;

/** The runs of `pieces`, within `quote` and `italics`. */
function runs(pieces: Piece[], quote?: Piece, italics?: Piece): Run[] {
  return pieces.flatMap((piece): Run[] => {
    if (piece.kind === "text" || piece.kind === "code") return [{ text: piece.text, quote, italics }];
    if (piece.kind === "picture") return [];
    const is = (mark: Mark) => (piece.kind === "mark" && piece.mark === mark ? piece : undefined);
    return runs(piece.pieces, quote ?? is("speech"), italics ?? is("italics"));
  });
}

/** Whether a quote is a spoken line: more than two words, or ended as one is. */
const isLine = (text: string) => ENDS_AS_SPOKEN.test(text) || count(text) > 2;

/** Whether the quote `mark` is a word or title within a sentence, whatever its last sign: up to three words, right after a plain one. */
function isMention(unit: Run[], mark: Piece, text: string): boolean {
  const before = unit[unit.findIndex((run) => run.quote === mark) - 1];
  return count(text) <= 3 && !!before && !before.italics && !before.quote && /[\p{L}\p{N}][^\S\n]*$/u.test(before.text);
}

/** The text of each mark that `of` finds on the runs. */
function texts(all: Run[], of: (run: Run) => Piece | undefined): Map<Piece, string> {
  const found = new Map<Piece, string>();
  for (const run of all) {
    const mark = of(run);
    if (mark) found.set(mark, (found.get(mark) ?? "") + run.text);
  }
  return found;
}

/** Whether the italics `mark` stress words of a sentence: one plain word right before and one right after them, in one sentence. */
function isEmphasis(unit: Run[], mark: Piece, text: string): boolean {
  const first = unit.findIndex((run) => run.italics === mark);
  const last = unit.map((run) => run.italics).lastIndexOf(mark);
  // Other italics are no word of this sentence.
  const plain = (some: Run[]) => some.map((run) => (run.italics ? "\n" : run.text)).join("");
  return (
    !SENTENCE_END.test(text) &&
    !text.includes("\n") &&
    /[\p{L}\p{N}][^\S\n]*$/u.test(plain(unit.slice(0, first))) &&
    /^[^\S\n]*[\p{L}\p{N}]/u.test(plain(unit.slice(last + 1)))
  );
}

/** The stretches put together: neighbours of one kind are one, and what has no letter joins the one before, else the one after. */
function together(all: Stretch[]): Stretch[] {
  const found: Stretch[] = [];
  let begin = "";
  for (const { text, speech } of all) {
    const last = found.at(-1);
    if (last && (last.speech === speech || !WORD.test(text))) last.text += text;
    else if (!WORD.test(text)) begin += text;
    else {
      const signs = (last && CLOSING_SIGNS.exec(text)?.[0]) ?? "";
      if (last) last.text += signs;
      found.push({ text: begin + text.slice(signs.length), speech });
      begin = "";
    }
  }
  return begin.trim() ? [{ text: begin, speech: true }] : found;
}

/** A message's stretches in their order. */
export function parts(text: string): Stretch[] {
  const all = joined(text, (unit) => runs(read(unit.text, { links: true }))).map((unit) => (typeof unit === "string" ? [{ text: unit } as Run] : unit));
  const told = all.map((unit) => new Set([...texts(unit, (run) => run.italics)].filter(([mark, words]) => !isEmphasis(unit, mark, words)).map(([mark]) => mark)));
  const narrates = all.some((unit, at) => unit.some((run) => !run.quote && run.italics && told[at].has(run.italics)));
  const quotes = all.flatMap((unit) => [...texts(unit, (run) => run.quote)].filter(([, line]) => isLine(line)).map(([mark, line]) => ({ mark, mention: isMention(unit, mark, line) })));
  // Where italics narrate, quotes within the plain words do not make those words narration.
  if (quotes.some((quote) => !quote.mention) || (quotes.length && !narrates)) {
    const lines = new Set(quotes.map((quote) => quote.mark));
    return together(all.flat().map((run) => ({ text: run.text, speech: run.quote !== undefined && lines.has(run.quote) })));
  }
  return together(all.flatMap((unit, at) => unit.map((run) => ({ text: run.text, speech: !(run.italics && told[at].has(run.italics)) }))));
}
