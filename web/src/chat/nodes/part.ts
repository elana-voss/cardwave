// The side panel's part "Story director" (docs/nodes-spec.md, section 13): shown only where the server says the
// director can run in the chat (the account's switch on, a character's chat), with the dial (Off … Total chaos),
// how often it runs, and "Show what it does", the account's switch for the testing view (view.ts) with Start
// over under it, which asks first. The part reads its data itself (`nodesPart`, for the chosen reply, else the
// newest kept one, with the switch "Show what it does" as held) when the chat, its mode, auto mode or Code mode, the
// chosen reply or the newest message changed, when a reply's state was kept (the event `nodes_kept`, also of a
// reply removed since) and when settings changed in another window.
// Traps: the dial and rhythm are saved as one pair, the changes one after another; the last change not taken gives
// back the pair the server holds; a read begun before a change or while one is on its way, or answered while one is, leaves the pair.
import { changeExperimental, nodesPart, setNodes, startNodesOver } from "../../api/client";
import type { ChangeNodes } from "../../api/generated/ChangeNodes";
import type { Dial } from "../../api/generated/Dial";
import type { Rhythm } from "../../api/generated/Rhythm";
import type { ServerEvent } from "../../api/generated/ServerEvent";
import { askFirst } from "../../dialogs";
import { announce, el, failure, latest, noticeBox, reason, selectField, switchBox } from "../../dom";
import { setFieldOff, setOff } from "../../off";
import { wording } from "../../language/language";
import { heading, part, type Part, type PanelShown } from "../panel-parts";
import { nodesView } from "./view";
import { fitText } from "../../text-fit";

/** The dial's choices, Off first, then the server's dials from the gentlest. */
const dials = () => [
  { value: "off", label: wording("nodes-dial-off") },
  { value: "gentle", label: wording("nodes-dial-gentle") },
  { value: "balanced", label: wording("nodes-dial-balanced") },
  { value: "bold", label: wording("nodes-dial-bold") },
  { value: "total_chaos", label: wording("nodes-dial-total-chaos") },
] satisfies { value: Dial | "off"; label: string }[];
/** How often the director runs, the most often first. */
const rhythms = () => [
  { value: "every1", label: wording("nodes-rhythm-every1") },
  { value: "every2", label: wording("nodes-rhythm-every2") },
  { value: "every3", label: wording("nodes-rhythm-every3") },
  { value: "every5", label: wording("nodes-rhythm-every5") },
] satisfies { value: Rhythm; label: string }[];

/** The pair as the part holds it (`held`), as the server holds it (`stored`), and the changes made, on their way, and the chat of the last one. */
interface Pair {
  held: ChangeNodes;
  stored: ChangeNodes;
  changes: number;
  pending: number;
  changedIn: number;
}

/**
 * Makes the part's `change`: the pair is held at once, so a second change goes on the first; the changes are sent one
 * after another so that the server stores them in order; when the last one made is not taken, the pair the server
 * holds is given back (a change failing before a later one leaves it to the later one).
 */
function sendChanges(pair: Pair, chatNow: () => number, back: () => void): (to: ChangeNodes) => void {
  /** The part's changes, sent one after another. */
  let queue: Promise<unknown> = Promise.resolve();
  return (to) => {
    const chat = chatNow();
    pair.held = to;
    pair.changes += 1;
    pair.pending += 1;
    pair.changedIn = chat;
    back();
    const sent = queue.then(() => setNodes(chat, to));
    queue = sent.catch(() => {});
    sent
      .then(
        () => void (chat === chatNow() && (pair.stored = to)),
        (error) => {
          if (chat !== chatNow()) return;
          if (pair.held === to) {
            pair.held = pair.stored;
            back();
          }
          announce(reason(error));
        },
      )
      .finally(() => (pair.pending -= 1));
  };
}

/** The part; `onEvent` takes the server's events the chat screen hears. */
export function storyPart(): Part & { onEvent(event: ServerEvent): void } {
  const notice = noticeBox();
  const start: ChangeNodes = { dial: "balanced", rhythm: "every1" };
  const pair: Pair = { held: start, stored: start, changes: 0, pending: 0, changedIn: 0 };
  // What the part's data depends on: the server's `can_run` also on the chat's mode, auto mode and Code mode.
  let at = { chat: 0, chosen: null as number | null, newest: 0, locked: false, mode: null as string | null, auto: null as string | null, code: false };
  /** Whether the chat has a character, without which nothing is asked. */
  let asks = false;
  const dial = selectField(dials(), "balanced", (value) =>
    change({ ...pair.held, dial: value === "off" ? null : (value as Dial) }), { id: "chat-nodes-dial" });
  const rhythm = selectField(rhythms(), "every1", (value) =>
    change({ ...pair.held, rhythm: value as Rhythm }), { id: "chat-nodes-rhythm" });
  const show = switchBox({ id: "chat-nodes-show" });
  const view = el("div", { className: "flex f-col g-8" });
  const again = el("div", { className: "confirm flex ai-c g-8 f-wrap" });
  const node = part(
    heading(wording("nodes-part")),
    notice,
    heading(wording("nodes-dial"), dial.field.id),
    dial.node,
    heading(wording("nodes-rhythm"), rhythm.field.id),
    rhythm.node,
    el("div", { className: "item item-side" }, fitText(el("label", { className: "item-text", htmlFor: show.id }, el("span", { className: "item-label" }, wording("nodes-show")))), show),
    view,
    again,
  );
  node.hidden = true;

  /** Shows what is held: the dial and rhythm in their fields. */
  const back = () => {
    dial.value = pair.held.dial ?? "off";
    rhythm.value = pair.held.rhythm;
  };
  const change = sendChanges(pair, () => at.chat, back);
  const startButton = () => el("button", { type: "button", className: "btn btn-secondary", onclick: ask }, wording("nodes-start-over"));
  const ask = () =>
    askFirst(again, wording("nodes-start-over-ask"), wording("nodes-start-over"), () => {
      again.replaceChildren(startButton());
      startNodesOver(at.chat).then(() => void read(), (error) => announce(reason(error)));
    }, () => {
      again.replaceChildren(startButton());
      (again.firstElementChild as HTMLElement).focus();
    });
  again.append(startButton());
  show.onchange = () => {
    const on = show.checked;
    setFieldOff(show, true);
    changeExperimental({ show_nodes: on })
      .then((settings) => void (show.checked = settings.experimental.show_nodes), (error) => {
        show.checked = !on;
        announce(reason(error));
      })
      .finally(() => {
        setFieldOff(show, at.locked);
        view.hidden = again.hidden = !show.checked;
      });
  };
  // A read carries the chat, the count of changes and the changes on their way when it began: a change made since, or one still on its way in
  // that chat, is newer than what the read answers.
  const asked = () => {
    const begun = { chat: at.chat, changes: pair.changes, pending: pair.pending };
    return nodesPart(begun.chat, at.chosen ?? undefined).then((data) => ({ data, begun }));
  };
  // The part's node is hidden until a read shows it; a failed read leaves it as it is, so the reason shows only where an earlier read showed the part (the notice lies inside it).
  const unread = (error: unknown) => failure(reason(error));
  const read = latest(notice, asked, ({ data, begun }) => {
    node.hidden = data.part !== "shown";
    if (data.part !== "shown") return;
    if (begun.chat !== pair.changedIn || (pair.pending === 0 && begun.pending === 0 && begun.changes === pair.changes)) {
      pair.held = pair.stored = { dial: data.dial, rhythm: data.rhythm };
      back();
    }
    show.checked = data.show_nodes;
    view.hidden = again.hidden = !show.checked;
    view.replaceChildren(...nodesView(data.view));
    // A chat in the Trash is only read: its controls are pale, saying why.
    const why = at.locked ? wording("panel-in-trash-locked") : null;
    setFieldOff(show, at.locked);
    for (const button of [dial.field, rhythm.field, ...again.querySelectorAll("button")]) setOff(button, why);
  }, unread);
  return {
    node,
    show(shown: PanelShown) {
      const newest = shown.view.messages.at(-1)?.id ?? 0;
      const { id: chat, mode, auto_mode: auto, code_mode: code } = shown.view.chat;
      const now = { chat, chosen: shown.chosen, newest, locked: shown.locked, mode, auto, code };
      if (JSON.stringify(now) === JSON.stringify(at)) return;
      at = now;
      // A chat without a character is no story director's: nothing is asked.
      asks = shown.view.characters.length > 0;
      if (asks) void read();
      else node.hidden = true;
    },
    onEvent(event: ServerEvent) {
      if (!asks) return;
      if ((event.type === "nodes_kept" && event.chat_id === at.chat) || event.type === "settings") void read();
    },
  };
}
