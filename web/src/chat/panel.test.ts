// The side panel's number fields take digits alone (`wholeNumber`); Reply length's step (`replyStep`); whether Reply length is used, and why not (`replyLengthNote`). What the side panel's "Used in this reply" says of a reply besides its lorebook entries: the memories it
// was given (cut after two lines, text-fit.ts) and its tool calls; "Memorized from this reply" beneath, each part left out with nothing; how it looks is the browser tests'.
import { expect, onTestFinished, test } from "vitest";
import type { MessageView } from "../api/generated/MessageView";
import { reply } from "./message-fixtures";
import type { ChatLorebook } from "../api/generated/ChatLorebook";
import type { ChatView } from "../api/generated/ChatView";
import { bookSays, chatPanel, type PanelActions, replySteps, replyLengthNote, replyStep, wholeNumber } from "./panel";
import { usedFacts, usedReply } from "./used-groups";
import { useLanguage } from "../language/language";


test("a reply's tool calls, there only where it has some, without what it saved and no tokens", () => {
  const sent = { card: 300, persona: 20, memory: 0, lorebook: 40, history: 900, story: 0 };
  const facts = usedFacts(
    reply({
      calls: [
        { tool: "dice", what: "2d6: 3 + 4 = 7", end: "done" },
        { tool: "read_web_page", what: "Lamp oil · example.com", end: "done" },
        { tool: "read_file", what: "notes/a.md", end: "failed" },
        { tool: "write_file", what: "plan.txt", end: "not_allowed" },
        { tool: "run_command", what: "ls", end: "stopped" },
        { tool: "lamp_tool", what: "", end: "done" },
      ],
      memories: ["The hearing moved to noon."],
      sent,
    }),
  );
  expect(facts).toEqual([
    {
      about: "Tools used",
      lines: [
        { text: "Dice · 2d6: 3 + 4 = 7" },
        { text: "Web page · Lamp oil · example.com" },
        { text: "Read file · notes/a.md", note: "failed" },
        { text: "Write file · plan.txt", note: "not allowed" },
        { text: "Run command · ls", note: "stopped" },
        { text: "lamp_tool" },
      ],
    },
  ]);
  expect(usedFacts(reply({}))).toEqual([]);
});

test("a written tool's call goes by its own name, also where a built-in tool has the same", () => {
  const facts = usedFacts(reply({ calls: [{ tool: "suggest_npc_name", what: "", end: "done", written: true }] }));
  expect(facts[0]?.lines).toEqual([{ text: "suggest_npc_name" }]);
});

test("the last reply is the one before the pictures it made, not a picture of its own", () => {
  const words = reply({ id: 1 });
  const pictures = [reply({ id: 2, picture: true }), reply({ id: 3, picture: true })];
  expect(usedReply({ messages: [words, ...pictures] } as ChatView)).toBe(words);
  const alone = reply({ id: 4, picture: true });
  expect(usedReply({ messages: [reply({ id: 5, role: "user" }), alone] } as ChatView)).toBe(alone);
});

test("with pictures after the last reply, the panel still tells the tools that reply called", () => {
  const panel = chatPanel({} as PanelActions);
  const chat = { reply_length: 350, code_mode: false, talk_pause: 4, talk_replies: 10, trashed: false, prompt: { kind: "card" } };
  const messages = [reply({ id: 1, calls: [{ tool: "make_picture", what: "a boat", end: "done" }] }), reply({ id: 2, picture: true })];
  const view = { chat, characters: [], messages, lorebooks: [], persona: null, asking: null, modes: [], model: null, thinks: false, tools: false } as unknown as ChatView;
  panel.show({ view, personas: [], library: [], prompts: [], cardPrompt: null, personality: null, locked: false, talking: false, chosen: null });
  const line = [...panel.node.querySelectorAll<HTMLElement>(".item.used-line")].find((item) => item.textContent?.includes("Make picture"));
  expect(line?.textContent).toBe("Make picture · a boat");
  expect(line?.closest<HTMLElement>(".panel-part")?.hidden).toBe(false);
});

test("the memories a reply was given are lines of Used in, what it saved a part of its own, each part left out with nothing", () => {
  const panel = chatPanel({} as PanelActions);
  const chat = { reply_length: 350, code_mode: false, talk_pause: 4, talk_replies: 10, trashed: false, prompt: { kind: "card" } };
  const long = `Day 3: ${"a".repeat(90)}`;
  const given = reply({ id: 1, read: ["The user has a dog called Max.", long], memories: ["Max is a beagle."], calls: [{ tool: "dice", what: "1d6: 4", end: "done" }] });
  const view = (messages: MessageView[]) => ({ chat, characters: [], messages, lorebooks: [], persona: null, asking: null, modes: [], model: null, thinks: false, tools: false }) as unknown as ChatView;
  const shown = { personas: [], library: [], prompts: [], cardPrompt: null, personality: null, locked: false, talking: false };
  const parts = () => [...panel.node.querySelectorAll<HTMLElement>(".panel-part")].filter((one) => !one.hidden).map((one) => [...one.querySelectorAll(".panel-label, .item")].map((line) => line.textContent));
  panel.show({ ...shown, view: view([given, reply({ id: 2 })]), chosen: 1 });
  expect(parts().slice(-2)).toEqual([
    ["Used in this reply", "Memories", "The user has a dog called Max.", long, "Tools used", "Dice · 1d6: 4"],
    ["Memorized from this reply", "Max is a beagle."],
  ]);
  expect([...panel.node.querySelectorAll(".used-line .fit-clamp")].map((one) => one.textContent)).toEqual(["The user has a dog called Max.", long]);
  expect(panel.node.querySelector(".used-groups button")).toBeNull();
  // The newest reply, which was given and saved nothing: neither part.
  panel.show({ ...shown, view: view([given, reply({ id: 2 })]), chosen: null });
  expect(parts().flat()).not.toContain("Used in last reply");
  expect(parts().flat()).not.toContain("Memorized from last reply");
  panel.show({ ...shown, view: view([given]), chosen: null });
  expect(parts().slice(-1)).toEqual([["Memorized from last reply", "Max is a beagle."]]);
});

test("a group of four lines or more shows three, its count and Show all on its heading line, open while the same reply is redrawn", () => {
  const panel = chatPanel({} as PanelActions);
  const chat = { reply_length: 350, code_mode: false, talk_pause: 4, talk_replies: 10, trashed: false, prompt: { kind: "card" } };
  const view = (messages: MessageView[]) => ({ chat, characters: [], messages, lorebooks: [], persona: null, asking: null, modes: [], model: null, thinks: false, tools: false }) as unknown as ChatView;
  const shown = { personas: [], library: [], prompts: [], cardPrompt: null, personality: null, locked: false, talking: false, chosen: null };
  const many = (n: number) => Array.from({ length: n }, (_, at) => `Memory ${at + 1}`);
  const seen = () => [...panel.node.querySelectorAll<HTMLElement>(".panel-part:not([hidden]) :is(.panel-label, .item):not([hidden])")].map((line) => line.textContent).slice(-11);
  const chevron = (head: string) => [...panel.node.querySelectorAll<HTMLElement>(".used-head")].find((line) => line.textContent?.startsWith(head))!;
  const dice = [{ tool: "dice", what: "1d6: 4", end: "done" as const }];
  panel.show({ ...shown, view: view([reply({ id: 1, read: many(5), calls: dice, memories: many(4) })]) });
  expect(seen()).toEqual(["Used in last reply", "Memories · 5", "Memory 1", "Memory 2", "Memory 3", "Tools used", "Dice · 1d6: 4", "Memorized from last reply · 4", "Memory 1", "Memory 2", "Memory 3"]);
  const more = chevron("Memories").querySelector("button")!;
  expect([more.ariaLabel, more.title, more.ariaExpanded]).toEqual(["Show all", "Show all", "false"]);
  // A group of three or fewer has neither count nor chevron.
  expect(chevron("Tools used").querySelector("button")).toBeNull();
  // The whole heading line opens it, and again closes it.
  chevron("Memories").click();
  expect(panel.node.querySelectorAll(".used-groups .used-line:not([hidden])")).toHaveLength(6);
  expect([more.ariaLabel, more.title, more.ariaExpanded]).toEqual(["Show fewer", "Show fewer", "true"]);
  chevron("Memories").click();
  expect(panel.node.querySelectorAll(".used-groups .used-line:not([hidden])")).toHaveLength(4);
  chevron("Memories").click();
  // The same reply redrawn with more keeps it open; another reply starts closed.
  panel.show({ ...shown, view: view([reply({ id: 1, read: many(6), calls: dice, memories: many(4) })]) });
  expect(panel.node.querySelectorAll(".used-groups .used-line:not([hidden])")).toHaveLength(7);
  expect(chevron("Memories").textContent).toBe("Memories · 6");
  panel.show({ ...shown, view: view([reply({ id: 1, read: many(6), calls: dice, memories: many(4) }), reply({ id: 2, read: many(6), memories: many(4) })]) });
  expect(panel.node.querySelectorAll(".used-groups .used-line:not([hidden])")).toHaveLength(3);
  // "Memorized from last reply" folds alike in its own heading's line.
  const memorized = chevron("Memorized");
  expect(memorized.querySelector("h2")?.textContent).toBe("Memorized from last reply · 4");
  memorized.click();
  expect(memorized.nextElementSibling?.querySelectorAll(".item:not([hidden])")).toHaveLength(4);
  // Its chevron keeps the focus while the same reply is drawn anew with another memory.
  document.body.append(panel.node);
  memorized.querySelector("button")!.focus();
  panel.show({ ...shown, view: view([reply({ id: 1, read: many(6), calls: dice, memories: many(4) }), reply({ id: 2, read: many(6), memories: many(5) })]) });
  expect(document.activeElement).toBe(chevron("Memorized").querySelector("button"));
  expect(chevron("Memorized").querySelector("button")?.ariaExpanded).toBe("true");
  panel.node.remove();
});

test("a number field takes a whole number in digits, at least its least, and nothing else", () => {
  expect(wholeNumber(" 12 ", 1)).toBe(12);
  expect(wholeNumber("0", 0)).toBe(0);
  for (const wrong of ["0", "", "1e2", "0x10", "1.0", "+5", "-3", "two"]) expect(wholeNumber(wrong, 1)).toBeNull();
});

test("Reply length's steps are named as lengths of a reply, not of hair, in every language", () => {
  onTestFinished(() => useLanguage("en"));
  useLanguage("es", Object.values(import.meta.glob<string>("../language/es.chat.ftl", { query: "?raw", import: "default", eager: true }))[0]);
  expect(replySteps().map(([name]) => name)).toEqual(["Muy corta", "Corta", "Media", "Larga", "Muy larga"]);
});

test("Reply length shows the step nearest its tokens, the five steps of the old Cardwave", () => {
  expect(replySteps().map(([name, tokens]) => `${name} · ${tokens}`)).toEqual(["Very short · 80", "Short · 180", "Medium · 350", "Long · 750", "Very long · 1500"]);
  expect([80, 350, 1500].map(replyStep)).toEqual([0, 2, 4]);
  // A length set otherwise (by the API) shows as the step nearest it.
  expect([1, 120, 300, 600, 100000].map(replyStep)).toEqual([0, 0, 2, 3, 4]);
});

test("Reply length is used where the model does not think and no tool is on, and says why not where it is not", () => {
  expect(replyLengthNote(false, false, false)).toEqual({ used: true, says: "" });
  expect(replyLengthNote(false, true, false)).toEqual({ used: false, says: "Not used while the AI uses tools" });
  expect(replyLengthNote(false, false, true)).toEqual({ used: false, says: "Not used while the AI uses tools" });
  // Thinking wins where both hold.
  expect(replyLengthNote(true, true, true)).toEqual({ used: false, says: "Not used: this model decides its own reply length" });
});

test("a lorebook says in grey that it is the persona's or for every chat, and only one the chat took has its ×", () => {
  const book = (over: Partial<ChatLorebook>): ChatLorebook => ({ lorebook_id: 4, reference: "lorebook.w", name: "World", on: true, entries: [], removed: [], trashed: false, taken: false, everywhere: false, persona: false, ...over });
  expect([bookSays(book({ everywhere: true })), bookSays(book({ persona: true, everywhere: true })), bookSays(book({ taken: true })), bookSays(book({ taken: true, everywhere: true }))]).toEqual([
    { why: "every chat", own: null },
    { why: "persona", own: null },
    { why: null, own: 4 },
    // Taken by the chat as well: the user's own add stays the user's to take off.
    { why: "every chat", own: 4 },
  ]);
});

test("a Reply length the chat did not take, as it was busy, goes back to the step it has", async () => {
  const refused = () => Promise.resolve(false);
  const panel = chatPanel({ setReply: refused, setTalk: refused } as unknown as PanelActions);
  const chat = { reply_length: 350, code_mode: false, talk_pause: 4, talk_replies: 10, trashed: false, prompt: { kind: "card" } };
  const view = { chat, characters: [], messages: [], lorebooks: [], persona: null, asking: null, modes: [], model: null, thinks: false, tools: false } as unknown as ChatView;
  panel.show({ view, personas: [], library: [], prompts: [], cardPrompt: null, personality: null, locked: false, talking: false, chosen: null });
  const length = panel.node.querySelector<HTMLInputElement>("#chat-reply-length")!;
  const held = length.value;
  length.value = String(replySteps().length - 1);
  length.dispatchEvent(new Event("change"));
  await new Promise((done) => setTimeout(done));
  expect(length.value).toBe(held);
});
