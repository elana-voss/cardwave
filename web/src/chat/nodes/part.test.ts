// The side panel's part "Story director" against a faked client: a chat without a character asks nothing, it
// reads again when the chat's mode changes, a read on its way does not undo a dial change made meanwhile, quick
// changes go in order and a failed one gives back what the server held, and "Show what it does" comes with the
// part's data; how it looks, and the switch's off hiding it, are the browser tests'.
import { beforeEach, expect, test, vi } from "vitest";
import { nodesPart, setNodes } from "../../api/client";
import type { Dial } from "../../api/generated/Dial";
import type { NodesPart } from "../../api/generated/NodesPart";
import type { Rhythm } from "../../api/generated/Rhythm";
import { storyPart } from "./part";

vi.mock("../../api/client", () => ({ changeExperimental: vi.fn(), nodesPart: vi.fn(), setNodes: vi.fn(), startNodesOver: vi.fn() }));

beforeEach(() => {
  vi.mocked(nodesPart).mockReset();
  vi.mocked(setNodes).mockReset();
  // The page's notice, which a failed change speaks in (index.html holds it).
  document.body.replaceChildren(Object.assign(document.createElement("div"), { id: "toast" }));
});

/** A promise answered or failed by the test. */
function later<T>() {
  let done!: (value: T) => void;
  let fail!: (error: unknown) => void;
  const promise = new Promise<T>((yes, no) => ((done = yes), (fail = no)));
  return { promise, done, fail };
}

const data = (dial: Dial | null, rhythm: Rhythm = "every1", show_nodes = false): NodesPart =>
  ({ part: "shown", dial, rhythm, view: null, show_nodes });
const shownOf = (chat: Record<string, unknown> = {}, characters: unknown[] = [{}]) =>
  ({
    view: { chat: { id: 1, mode: null, auto_mode: null, code_mode: false, ...chat }, messages: [{ id: 5 }], characters },
    chosen: null,
    locked: false,
  }) as never;

function made() {
  const story = storyPart();
  document.body.append(story.node);
  const words = (id: string) => story.node.querySelector(`#${id} .select-words`)!.textContent;
  const pick = (id: string, label: string) => {
    story.node.querySelector<HTMLButtonElement>(`#${id}`)!.click();
    [...document.querySelectorAll<HTMLElement>('[role="menuitemradio"]')].find((one) => one.textContent === label)!.click();
  };
  return { story, words, pick };
}

test("the part reads again when the chat's mode, auto mode or Code mode changes", async () => {
  vi.mocked(nodesPart).mockResolvedValue(data("balanced"));
  const { story } = made();
  story.show(shownOf());
  story.show(shownOf({ mode: "personal" }));
  story.show(shownOf({ mode: "personal", auto_mode: "story" }));
  story.show(shownOf({ mode: "personal", auto_mode: "story", code_mode: true }));
  story.show(shownOf({ mode: "personal", auto_mode: "story", code_mode: true }));
  expect(nodesPart).toHaveBeenCalledTimes(4);
});

test("a chat without a character asks nothing, also on an event, and has no part", async () => {
  vi.mocked(nodesPart).mockResolvedValue(data("balanced"));
  const { story } = made();
  story.show(shownOf({}, []));
  story.onEvent({ type: "settings" } as never);
  await new Promise((done) => setTimeout(done));
  expect(nodesPart).not.toHaveBeenCalled();
  expect(story.node.hidden).toBe(true);
});

test("a read on its way when the dial changes does not undo the change", async () => {
  const read = later<NodesPart>();
  vi.mocked(nodesPart).mockReturnValueOnce(read.promise);
  vi.mocked(setNodes).mockResolvedValue(undefined);
  const { story, words, pick } = made();
  story.show(shownOf());
  // The part is hidden until its first answer; the first read answers, the second stays on its way.
  read.done(data("balanced"));
  await vi.waitFor(() => expect(story.node.hidden).toBe(false));
  const second = later<NodesPart>();
  vi.mocked(nodesPart).mockReturnValueOnce(second.promise);
  story.onEvent({ type: "nodes_kept", chat_id: 1 } as never);
  pick("chat-nodes-dial", "Bold");
  await vi.waitFor(() => expect(setNodes).toHaveBeenCalledTimes(1));
  second.done(data("balanced"));
  await new Promise((done) => setTimeout(done));
  expect(words("chat-nodes-dial")).toBe("Bold");
  pick("chat-nodes-rhythm", "Every 2nd reply");
  await vi.waitFor(() => expect(setNodes).toHaveBeenCalledTimes(2));
  expect(vi.mocked(setNodes).mock.calls[1]![1]).toEqual({ dial: "bold", rhythm: "every2" });
});

test("two quick changes go one after another, and when both fail the server's pair is shown again", async () => {
  vi.mocked(nodesPart).mockResolvedValue(data("balanced"));
  const first = later<void>();
  const second = later<void>();
  vi.mocked(setNodes).mockReturnValueOnce(first.promise).mockReturnValueOnce(second.promise);
  const { story, words, pick } = made();
  story.show(shownOf());
  await vi.waitFor(() => expect(story.node.hidden).toBe(false));
  pick("chat-nodes-dial", "Bold");
  pick("chat-nodes-rhythm", "Every 2nd reply");
  await new Promise((done) => setTimeout(done));
  // The second is sent only once the first is answered.
  expect(setNodes).toHaveBeenCalledTimes(1);
  first.fail(new Error("offline"));
  await vi.waitFor(() => expect(setNodes).toHaveBeenCalledTimes(2));
  second.fail(new Error("offline"));
  await new Promise((done) => setTimeout(done));
  expect([words("chat-nodes-dial"), words("chat-nodes-rhythm")]).toEqual(["Balanced", "Every reply"]);
});

test("a failed change after a stored one gives back the stored pair", async () => {
  vi.mocked(nodesPart).mockResolvedValue(data("balanced"));
  vi.mocked(setNodes).mockResolvedValueOnce(undefined).mockRejectedValueOnce(new Error("offline"));
  const { story, words, pick } = made();
  story.show(shownOf());
  await vi.waitFor(() => expect(story.node.hidden).toBe(false));
  pick("chat-nodes-dial", "Bold");
  pick("chat-nodes-rhythm", "Every 2nd reply");
  await vi.waitFor(() => expect(setNodes).toHaveBeenCalledTimes(2));
  await new Promise((done) => setTimeout(done));
  expect([words("chat-nodes-dial"), words("chat-nodes-rhythm")]).toEqual(["Bold", "Every reply"]);
});

test("\"Show what it does\" comes with the part's data, no settings read for it", async () => {
  vi.mocked(nodesPart).mockResolvedValue(data("balanced", "every1", true));
  const { story } = made();
  story.show(shownOf());
  await vi.waitFor(() => expect(story.node.hidden).toBe(false));
  expect(story.node.querySelector<HTMLInputElement>("#chat-nodes-show")!.checked).toBe(true);
});

test("a first read that fails leaves the part hidden", async () => {
  vi.mocked(nodesPart).mockRejectedValue(new Error("server error"));
  const { story } = made();
  story.show(shownOf());
  await new Promise((done) => setTimeout(done));
  expect(story.node.hidden).toBe(true);
});

test("a read that fails after one showed the part keeps it, with the reason", async () => {
  vi.mocked(nodesPart).mockResolvedValueOnce(data("balanced")).mockRejectedValue(new Error("server error"));
  const { story } = made();
  story.show(shownOf());
  await vi.waitFor(() => expect(story.node.hidden).toBe(false));
  story.onEvent({ type: "nodes_kept", chat_id: 1 } as never);
  await vi.waitFor(() => expect(story.node.querySelector('[role="alert"]')!.textContent).toContain("rror"));
  expect(story.node.hidden).toBe(false);
});

test("a read begun while a change is on its way, answered after the change, leaves the pair", async () => {
  vi.mocked(nodesPart).mockResolvedValueOnce(data("balanced"));
  const { story, words, pick } = made();
  story.show(shownOf());
  await vi.waitFor(() => expect(story.node.hidden).toBe(false));
  const change = later<void>();
  vi.mocked(setNodes).mockReturnValueOnce(change.promise);
  pick("chat-nodes-dial", "Bold");
  const read = later<NodesPart>();
  vi.mocked(nodesPart).mockReturnValueOnce(read.promise);
  story.onEvent({ type: "nodes_kept", chat_id: 1 } as never);
  change.done();
  await new Promise((done) => setTimeout(done));
  // The server answered the read before it stored the change.
  read.done(data("balanced"));
  await new Promise((done) => setTimeout(done));
  expect(words("chat-nodes-dial")).toBe("Bold");
});
