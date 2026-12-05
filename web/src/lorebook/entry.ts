// What a lorebook's editor (views/lorebook.ts) decides about an entry, without its screen: `entryOf`, the entry an address names (its reference, as one part of the address, or
// `NEW` for one that is being written); `said`, what a line of the list says under an entry's name;
// `matches`, which entries a search leaves; and `keys`, a field of keywords as pills: Enter adds what is typed,
// as does leaving the field, a word that is there already is not added again, and the × of a pill and
// Backspace in the empty field take one away; each change is told (`changed`), which saves it. `pickKeys` is
// that field taking only values its list offers (`suggest` of dom.ts), as "Known by" does (known-by.ts).
import type { EditEntry } from "../api/generated/EditEntry";
import { el, suggest } from "../dom";
import { icon } from "../icons";
import { wording } from "../language/language";
import { comma } from "../format";

/** What stands in the address for an entry that is being written: no entry's reference, which has a dot. */
export const NEW = "new";

/** The entry the address `hash` names: its reference, `NEW`, or none. */
export function entryOf(hash: string): string | null {
  const part = hash.split("/")[4];
  if (!part) return null;
  try {
    return decodeURIComponent(part);
  } catch {
    return part;
  }
}

/** What a line of the list says under an entry's name: what the entry is used by, its keywords named as such. */
export function said(entry: EditEntry): string {
  if (entry.trigger === "always") return wording("lorebook-entry-always");
  if (entry.trigger === "vector") return wording("lorebook-entry-by-meaning");
  return entry.keywords.length ? wording("lorebook-entry-keywords-said", { keywords: entry.keywords.join(comma()) }) : wording("entry-no-keywords");
}

/** Whether an entry has every word of `query` in its name or its keywords, in any case. */
export function matches(entry: EditEntry, query: string): boolean {
  const text = [entry.label, ...entry.keywords].join("\n").toLowerCase();
  return query.toLowerCase().split(/\s+/).every((word) => text.includes(word));
}

/** How many fields of keywords were made: each has a number of its own for its name to point at. */
let made = 0;

/**
 * A field of keywords, each a pill with the × that takes it away, and behind
 * them the place to type the next: Enter adds it, and so does leaving the
 * field. Backspace in the empty
 * place takes the last away. `list` is changed in place, and `changed` told.
 * `under` stands under the field: what goes with the keywords, and what is to
 * be said of them.
 */
export function keys(name: string, placeholder: string, list: string[], changed: () => void, ...under: HTMLElement[]): HTMLElement {
  return pickKeys(name, placeholder, list, changed, null, ...under);
}

/**
 * What a field of pills may take, where it is not any word: `offer` the values
 * its list shows for what is typed; a value is added only where it is one of
 * them, in its spelling there, case aside. `gone` tells a pill already there
 * whose value is offered no more; it is greyed with `goneTitle`.
 */
export interface Choices {
  offer(typed: string): string[];
  gone(key: string): boolean;
  goneTitle: string;
}

/** `keys`, whose words are taken from `choices` (`suggest` of dom.ts lists them), or any where it is `null`. */
export function pickKeys(name: string, placeholder: string, list: string[], changed: () => void, choices: Choices | null, ...under: HTMLElement[]): HTMLElement {
  const input = el("input", { id: `keys-${++made}`, name: `keys-${made}`, className: "field f-grow", placeholder });
  // Its keydown first, so its Enter has put the line marked into the field before `take` reads it.
  const offered = choices && suggest(input, (typed) => choices.offer(typed));
  /** What the pills go before: the place to type, or the box that holds it with its list. */
  const end = offered ? offered.node : input;
  const box = el("div", { className: "field keys pills ai-c" }, end);
  const pill = (key: string) => {
    const gone = choices?.gone(key) ?? false;
    const node = el("span", { className: `key pill on-box iflex ai-c g-6${gone ? " gone" : ""}`, title: gone ? choices!.goneTitle : "" }, key);
    const off = el("button", { type: "button", className: "key-off", ariaLabel: wording("entry-remove", { key }), title: wording("mcp-remove") }, icon("close", 12));
    off.onclick = () => {
      list.splice(list.indexOf(key), 1);
      node.remove();
      changed();
      input.focus();
    };
    node.append(off);
    return node;
  };
  const take = () => {
    const typed = input.value.trim();
    // Of choices, only one offered, as it is spelled there; what else is typed stays in the field, not added.
    // The exact spelling first: of "MIRA" and "Mira", "Mira" typed or clicked is "Mira".
    const offer = choices?.offer(typed) ?? [];
    const key = choices ? (offer.find((value) => value === typed) ?? offer.find((value) => value.toLowerCase() === typed.toLowerCase())) : typed;
    if (choices && !key) return;
    input.value = "";
    offered?.shut();
    if (!key || list.includes(key)) return;
    list.push(key);
    end.before(pill(key));
    changed();
  };
  // A line pressed in the list is put into the field by `suggest`, then taken.
  offered?.list.addEventListener("click", take);
  input.onkeydown = (event) => {
    // Not the Enter that ends a word an input method is putting together.
    if (event.isComposing) return;
    if (event.key === "Enter" && input.value.trim()) {
      // The word is taken; the form is not saved by this Enter.
      event.preventDefault();
      take();
    } else if (event.key === "Backspace" && !input.value && list.length) {
      list.pop();
      end.previousElementSibling?.remove();
      changed();
    }
  };
  input.onblur = take;
  // A press on the field beside its pills is one on the place to type.
  box.onclick = (event) => event.target === box && input.focus();
  for (const key of list) end.before(pill(key));
  return el("div", { className: "fld" }, el("label", { className: "label", htmlFor: input.id }, name), box, ...under);
}
