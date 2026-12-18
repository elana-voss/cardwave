// Parts of a page that a reading anew updates in place, shared by the card's page (card-page.ts, views/character.ts)
// and the lorebook editor (lorebook/lorebook-entry.ts), so that an element the user is in or is about to click stays
// where it is: `part`, drawn anew only when what it shows changed; `keyed`, a step run only when its key changed;
// `showAnew`, a list of chips kept by their words. Whether drawing anew waits is ../in-use.ts's.
// Trap: a part with nothing to show stands as an empty comment, where what it shows next goes.

/** Runs `step` now, and again on each call whose `key` differs from the last. */
export function keyed(key: () => string, step: () => void): () => void {
  let last: string | null = null;
  return () => {
    const now = key();
    if (now === last) return;
    last = now;
    step();
  };
}

/** A part of the page: its nodes, and what draws them anew where its key changed. */
export interface Part {
  readonly nodes: Node[];
  update(): void;
}

/**
 * The nodes `draw` makes, drawn anew in their place on `update` only when `key` changed; the focus inside them goes
 * to the control of the same name (its `aria-label`, else its words) among the new ones.
 */
export function part(key: () => string, draw: () => Node[]): Part {
  let nodes: Node[] = [];
  const update = keyed(key, () => {
    const made = draw();
    const fresh = made.length ? made : [document.createComment("")];
    const first = nodes[0];
    if (first?.parentNode) {
      const at = document.activeElement;
      const name = at instanceof HTMLElement && nodes.some((node) => node.contains(at)) ? (at.ariaLabel ?? at.textContent) : null;
      for (const node of fresh) first.parentNode.insertBefore(node, first);
      for (const node of nodes) node.parentNode?.removeChild(node);
      if (name !== null) {
        const controls = fresh.flatMap((node) => (node instanceof HTMLElement ? [node, ...node.querySelectorAll<HTMLElement>("button, input, textarea, a")] : []));
        controls.find((control) => (control.ariaLabel ?? control.textContent) === name)?.focus();
      }
    }
    nodes = fresh;
  });
  update();
  return {
    get nodes() {
      return nodes;
    },
    update,
  };
}

/** Chips by their words, each with what shows it anew; a chip in use whose word went is kept until it is left. */
export type Chips = Map<string, { node: HTMLElement; redraw(): void }>;

/** The chips of `fresh` in their order in `list` before `add`, each kept (redrawn) or made by `item`; those of no word now go, but one holding the focus. */
export function showAnew(list: HTMLElement, add: HTMLElement, chips: Chips, fresh: string[], item: (tag: string) => HTMLElement): void {
  const focused = (node: HTMLElement) => node.contains(document.activeElement);
  const wanted = fresh.map((tag) => {
    const kept = chips.get(tag);
    kept?.redraw();
    return kept?.node ?? item(tag);
  });
  for (const [tag, chip] of chips) if (!fresh.includes(tag) && !focused(chip.node)) (chips.delete(tag), chip.node.remove());
  // In order, one holding the focus left where it is: moved, it would lose it.
  let at: ChildNode | null = list.firstChild;
  for (const node of wanted) {
    while (at && at !== add && at !== node && focused(at as HTMLElement)) at = at.nextSibling;
    if (at === node) at = node.nextSibling;
    else list.insertBefore(node, at);
  }
}
