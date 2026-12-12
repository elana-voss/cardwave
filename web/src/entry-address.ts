// The address of an editor of entries, a lorebook's (views/lorebook.ts) or a prompt's (views/prompt.ts): `{base}`
// its list, `{base}/{entry}` one entry of it. From 960 px down list and entry are screens of their own, the
// editor's node marked `.at-entry` while an entry is named (app/entry-editor.css).
// Trap: the entry is the address's fifth part, as each editor's base has four (`#/library/lorebooks/{id}`,
// `#/library/{card}/lorebook`, `#/library/prompts/{id}`).

/** The entry the address `hash` names: its part, read back where it was written for an address; none. */
export function entryOf(hash: string): string | null {
  const part = hash.split("/")[4];
  if (!part) return null;
  try {
    return decodeURIComponent(part);
  } catch {
    return part;
  }
}

/** Whether the address `hash` is the editor's at `base`: its list or one of its entries. A view kept in a tab not
 * shown reads another tab's address, which names none of its entries. */
export const inEditor = (base: string, hash: string): boolean => hash === base || hash.startsWith(`${base}/`);

/** Marks the editor's `node` as showing an entry, from 960 px down a screen of its own, or its list. */
export const atEntry = (node: HTMLElement, entry: unknown): boolean => node.classList.toggle("at-entry", entry !== null);

/** An editor's `View.moved`: while the address is the editor's at `base`, `show` is given the entry it names, and the
 * screen stays (true); another address, false. */
export const entryMoved =
  (base: string, show: (entry: string | null) => void) =>
  (): boolean => {
    if (!inEditor(base, location.hash)) return false;
    show(entryOf(location.hash));
    return true;
  };
