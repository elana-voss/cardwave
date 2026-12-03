// Test-only: a `MessageView` with every field, for the chat tests that build messages. A new field of the type is one
// line here, not an edit in each test file.
import type { MessageView } from "../api/generated/MessageView";

/** A whole assistant reply with nothing in it, `more` laid over it. */
export const reply = (more: Partial<MessageView> = {}): MessageView => ({
  id: 1, parent_id: null, role: "assistant", speaker_id: null, content: "", complete: true, token_count: null, created_at: 0, quote: null,
  swipes: [1], lore: [], memories: [], read: [], picture: false, tokens: 0, task_id: null, context: null, model: null, provider: null, times: null, sent: null, history_start: null, calls: [], attachments: [], ending: "whole",
  ...more,
});

/** Message `id` of a chat's line, answering `id - 1`, its content "Line <id>", `more` laid over it. */
export const message = (id: number, more: Partial<MessageView> = {}): MessageView => reply({ id, parent_id: id - 1, content: `Line ${id}`, swipes: [], ...more });
