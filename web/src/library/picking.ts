// Picking several chats of the list of chats to change them together (board "Chats · picking several"; docs/design.md,
// "The list of chats"). It serves the chats alone: its words are the chats' (`chats-*`), its change Archive, Unarchive
// and the Trash. `picks` is what is picked, by ID and over everything found, as only the rows near the view are in the
// page; `picking` is the list's "Select", the page head while picking, each row's box, and the change made to all.
//
// The screen gives its page head, its drawing and its change, and tells what it found (`found`) at each reading; its
// row asks `on` and, while picking, is handed to `row`. Traps: a tick sets the drawn rows in place, as a list drawn
// anew loses the focus (`drawn` gives it back after a reading); while `busy`, the changes' own events are not to have
// the list read, which the change does once.
import type { Flags } from "../api/generated/Flags";
import { announce, el, escapeFree, headButton } from "../dom";
import { wording } from "../language/language";
import { setOff } from "../off";

/** What is picked of what was found, in the order found. */
export function picks() {
  let ids: number[] = [];
  let chosen = new Set<number>();
  /** The one ticked last, where a range begins. */
  let last: number | null = null;
  return {
    has: (id: number) => chosen.has(id),
    count: () => chosen.size,
    /** Whether everything found is picked. */
    all: () => ids.length > 0 && chosen.size === ids.length,
    /** The list was read anew: only what is still found stays picked. */
    found(next: number[]): void {
      ids = next;
      chosen = new Set(ids.filter((id) => chosen.has(id)));
      if (last !== null && !chosen.has(last)) last = null;
    },
    /** Ticks or unticks `id`; `range` ticks everything from the one ticked last to it, where that is still found. */
    tick(id: number, range = false): void {
      const from = range && last !== null ? ids.indexOf(last) : -1;
      const to = ids.indexOf(id);
      if (from >= 0 && to >= 0) {
        for (const one of ids.slice(Math.min(from, to), Math.max(from, to) + 1)) chosen.add(one);
      } else if (chosen.delete(id)) {
        if (last === id) last = null;
        return;
      } else chosen.add(id);
      last = id;
    },
    /** Picks everything found. */
    takeAll: () => void (chosen = new Set(ids)),
    /** Picks nothing. */
    none(): void {
      chosen = new Set();
      last = null;
    },
    /** Picks `done` no longer. */
    drop(done: number[]): void {
      for (const id of done) chosen.delete(id);
      if (last !== null && !chosen.has(last)) last = null;
    },
  };
}

type Picks = ReturnType<typeof picks>;

/** Makes a drawn line one to pick: its box, named `name`, is its one tab stop, and a click anywhere on it ticks. */
function pickRow(picked: Picks, mark: () => void, line: HTMLElement, id: number, name: string): void {
  line.prepend(el("input", { type: "checkbox", className: "pick", ariaLabel: name }));
  markRow(picked, line, id);
  line.addEventListener("click", (event) => {
    // The date hands its click on to the title's, which comes here too (list-screen.ts, `lastSeen`).
    if (event.defaultPrevented) return;
    picked.tick(id, event.shiftKey);
    mark();
  });
}

/** Escape ends picking, unless the page is out of view or a search with words in it takes the key to clear them. */
function ending(node: HTMLElement, event: KeyboardEvent, stop: () => void): void {
  // A list in a tab out of view takes no key.
  if (!node.isConnected || !escapeFree(event)) return;
  // A search with words in it takes its Escape itself, which clears them.
  const { target } = event;
  if (target instanceof HTMLInputElement && target.type === "search" && target.value) return;
  event.preventDefault();
  stop();
}

/** Something a list holds, as picking knows it. */
interface Pickable {
  id: number;
  archived: boolean;
}

/** A change of what is picked: what it sets, what puts it back, whom it changes, and how its notice says it of so many. */
interface Change {
  flags: Flags;
  back: Flags;
  changes: (one: Pickable) => boolean;
  said: (count: number) => string;
}

const ARCHIVE: Change = { flags: { archived: true }, back: { archived: false }, changes: (one) => !one.archived, said: (count) => wording("chats-done-archived", { count }) };
const UNARCHIVE: Change = { flags: { archived: false }, back: { archived: true }, changes: (one) => one.archived, said: (count) => wording("chats-done-unarchived", { count }) };
const TRASH: Change = { flags: { trashed: true }, back: { trashed: false }, changes: () => true, said: (count) => wording("chats-done-trashed", { count }) };

/** Shows a drawn line as picked or not. */
function markRow(picked: Picks, line: HTMLElement, id: number): void {
  line.classList.toggle("picked", picked.has(id));
  const box = line.querySelector<HTMLInputElement>(".pick");
  if (box) box.checked = picked.has(id);
}

/** What picking has of its list's screen. */
interface Screen {
  /** The page, which is `.picking` meanwhile. */
  node: HTMLElement;
  /** The page's head, with its title. */
  bar: HTMLElement;
  list: HTMLElement;
  /** The head's other buttons, gone while picking. */
  others: HTMLElement[];
  /** Whether the archived are shown. */
  archived: () => boolean;
  /** Draws the list anew from what was found. */
  redraw: () => void;
  load: () => Promise<void>;
  attempt: (action: () => Promise<void>) => Promise<boolean>;
  change: (id: number, flags: Flags) => Promise<unknown>;
}

/** The change made to what is picked, one line at a time; `stop` ends picking, `settled` follows each reading of the list. */
function changer(screen: Screen, picked: Picks, items: () => Pickable[], then: { stop: () => void; settled: () => void }) {
  let busy = false;

  /** Makes a change to each of `ids`, one after another: those done, and why the first that failed did. */
  async function each(ids: number[], flags: Flags): Promise<{ done: number[]; failed: unknown[] }> {
    const done: number[] = [];
    const failed: unknown[] = [];
    busy = true;
    for (const id of ids) {
      try {
        await screen.change(id, flags);
        done.push(id);
      } catch (error) {
        failed.push(error);
      }
    }
    busy = false;
    return { done, failed };
  }

  return {
    busy: () => busy,
    /** Makes `change` to what is picked; what fails stays picked, with its reason in the page's notice. */
    run: (change: Change) =>
      screen.attempt(async () => {
        const ids = items().filter((one) => picked.has(one.id) && change.changes(one)).map((one) => one.id);
        const { done, failed } = await each(ids, change.flags);
        picked.drop(done);
        if (!failed.length) then.stop();
        await screen.load();
        then.settled();
        if (done.length) {
          announce(change.said(done.length), async () => {
            const undone = await each(done, change.back);
            await screen.load();
            if (undone.failed.length) throw undone.failed[0];
          });
        }
        if (failed.length) throw failed[0];
      }),
  };
}

const label = (button: HTMLButtonElement, words: string) => (button.querySelector(".btn-label")!.textContent = words);

/** The rows are new: the focus stays on the same chat's box, else goes to the first shown of `head`. */
function refocusHeld(list: HTMLElement, held: string, head: HTMLButtonElement[]): void {
  const box = list.querySelector<HTMLElement>(`[data-key="${held}"] .pick`);
  if (box) box.focus({ preventScroll: true });
  else head.find((one) => !one.hidden)?.focus();
}

/** "Select" and the head's buttons while picking: Select all or none, Archive (or Unarchive), Move to Trash, Cancel. */
function headButtons(screen: Screen, picked: Picks, change: ReturnType<typeof changer>, act: { start(): void; stop(): void; mark(): void }) {
  const allOrNone = () => {
    if (picked.all()) picked.none();
    else picked.takeAll();
    act.mark();
  };
  return {
    select: headButton(wording("chats-select"), "btn btn-secondary", act.start),
    all: headButton("", "btn btn-quiet", allOrNone),
    archive: headButton("", "btn btn-secondary", () => void change.run(screen.archived() ? UNARCHIVE : ARCHIVE), "archive"),
    trash: headButton(wording("card-box-move-to-trash"), "btn btn-secondary c-danger", () => void change.run(TRASH), "trash"),
    cancel: headButton(wording("common-cancel"), "btn btn-quiet", act.stop),
  };
}

/** Puts "Select" and the others into the head, and picks in `screen`'s list; see the file's head. */
export function picking(screen: Screen) {
  const { node, bar, list, others } = screen;
  const heading = bar.querySelector("h1")!;
  const title = heading.textContent;
  const picked = picks();
  let items: Pickable[] = [];
  let on = false;
  /** The line whose box had the focus as the list was read anew. */
  let held: string | undefined;

  const change = changer(screen, picked, () => items, {
    stop: () => stop(),
    // "Select" is gone with the last chat, and with it the focus it was given.
    settled: () => {
      if (!on && select.hidden && node.isConnected) refocus();
    },
  });
  const { select, all, archive, trash, cancel } = headButtons(screen, picked, change, { start, stop, mark });
  const actions = bar.appendChild(el("div", { className: "flex ai-c g-8" }, select, ...others));

  /** Sets the head and the drawn rows as they are picked. */
  function mark(): void {
    const count = picked.count();
    const words = count ? wording("chats-selected", { count }) : wording("chats-select-chats");
    // Set only where it changed: it is read out.
    if (heading.textContent !== words) heading.textContent = words;
    all.hidden = !items.length;
    label(all, picked.all() ? wording("chats-select-none") : wording("chats-select-all"));
    label(archive, screen.archived() ? wording("library-actions-unarchive") : wording("library-actions-archive"));
    for (const button of [archive, trash]) setOff(button, count ? null : wording("chats-select-first"));
    for (const line of list.querySelectorAll<HTMLElement>("[data-key]")) markRow(picked, line, Number(line.dataset.key));
  }

  function start(): void {
    on = true;
    node.classList.add("picking");
    bar.classList.add("picking-bar");
    heading.ariaLive = "polite";
    actions.replaceChildren(all, archive, trash, cancel);
    document.addEventListener("keydown", escape);
    screen.redraw();
    mark();
    list.querySelector<HTMLElement>(".pick")?.focus();
  }

  /** Lets go of what picking holds outside the page. */
  function left(): void {
    document.removeEventListener("keydown", escape);
  }

  /** Ends picking, the focus back on "Select", else on the first of the others. */
  function stop(): void {
    if (!on) return;
    on = false;
    left();
    picked.none();
    node.classList.remove("picking");
    bar.classList.remove("picking-bar");
    heading.ariaLive = null;
    heading.textContent = title;
    actions.replaceChildren(select, ...others);
    screen.redraw();
    refocus();
  }

  const refocus = () => [select, ...others].find((one) => !one.hidden)?.focus();

  const escape = (event: KeyboardEvent) => ending(node, event, stop);

  return {
    on: () => on,
    busy: () => change.busy(),
    stop,
    left,
    /** The list was read: what it found, before it is drawn. */
    found(next: Pickable[]): void {
      items = next;
      held = document.activeElement?.closest<HTMLElement>(".pick")?.closest<HTMLElement>("[data-key]")?.dataset.key;
      picked.found(items.map((one) => one.id));
      select.hidden = !items.length;
    },
    /** The list was drawn: the head says what is picked of it, and the focus is kept. */
    drawn(): void {
      if (!on) return;
      mark();
      if (held === undefined) return;
      refocusHeld(list, held, [all, archive]);
      held = undefined;
    },
    row: (line: HTMLElement, id: number, name: string) => pickRow(picked, mark, line, id, name),
  };
}
