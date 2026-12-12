// The five clicks within three seconds on About Cardwave's version line that make Settings' Experimental section
// appear (docs/nodes-spec.md, section 13): `clicksWithin` counts the clicks of the last `within` milliseconds alone,
// so four, or five spread wider, do nothing. Time is read through `now`, which the tests set.

/** Answers the click handler: `then` runs when `count` clicks fall within `within` ms, and the count starts anew. */
export function clicksWithin(count: number, within: number, then: () => void, now: () => number = () => Date.now()): () => void {
  let times: number[] = [];
  return () => {
    const at = now();
    times = [...times.filter((time) => at - time <= within), at];
    if (times.length < count) return;
    times = [];
    then();
  };
}
