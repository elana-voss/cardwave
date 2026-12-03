// Shows a place of a page once it is opened: `reveal`, any part of it (a hit of the search, shell/search-panel.ts), and
// `showMessage`, a message of a chat. It is scrolled to and marked a moment.

/** How long a place is looked for on its page, how long a chat's messages are waited for before that, how long it is marked, in milliseconds. */
const LOOK_MS = 3000;
const THREAD_MS = 60_000;
const MARKED_MS = 2000;

/** Counts the places looked for: the last one's alone is. */
let looking = 0;

/**
 * Once the page at `address` shows, scrolls to its part that `find` finds and marks it a moment; where the page's own
 * search may hide it (`searched`), that search is emptied. Looked for `LOOK_MS` at most, as a page draws as its
 * answers come; with `within`, from when the page shows such a part, waited for `THREAD_MS`. A later hit ends it.
 */
export function reveal(address: string, find: (view: HTMLElement) => HTMLElement | null, { searched = false, within = "" } = {}): void {
  const mine = ++looking;
  const start = Date.now();
  let end = start + LOOK_MS;
  let emptied = false;
  const look = () => {
    if (mine !== looking) return;
    const view = document.querySelector<HTMLElement>("#view");
    if (location.hash === address && view) {
      if (within && Date.now() < start + THREAD_MS && !view.querySelector(within)) end = Date.now() + LOOK_MS;
      const row = find(view);
      if (row) {
        // A tab just made anew puts its kept scroll back (tabs.ts) until it hears this.
        row.dispatchEvent(new Event("revealed"));
        row.scrollIntoView({ block: "center" });
        row.classList.add("found");
        return void setTimeout(() => row.classList.remove("found"), MARKED_MS);
      }
      const own = searched ? view.querySelector<HTMLInputElement>("input[type=search]") : null;
      if (own?.value && !emptied) {
        emptied = true;
        own.value = "";
        own.dispatchEvent(new Event("input"));
      }
    }
    if (Date.now() < end) setTimeout(look, 100);
  };
  setTimeout(look);
}

/** Shows the message of the chat at `address` once its page is there. */
export const showMessage = (address: string, message: number | string) => reveal(address, (view) => view.querySelector(`.msg[data-id="${message}"]`), { within: ".msg" });
