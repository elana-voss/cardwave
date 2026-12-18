// The chat model and the image model stored as first run's "Confirm" stores them (`confirm` in
// web/src/setup/models-step.ts), for a spec that prepares through `request`. Each answers the first refusal,
// else what the server shows of it (`PUT /api/provider`, `GET /api/images`), so a spec asks its `status()`.
// `setSettings` changes the settings and fails the spec itself, with the server's answer, where they are refused.
// `inLanguage` runs a part of a spec in an app language and puts back the one read before, English where none was
// set: the server cannot unset `app_language` (a null is "no change", cw-library settings.rs `change`).
// `chatWith` starts a chat past the page (`POST /api/chats`) with a card's first character or the given ones,
// fails the spec with the server's answer where it is refused, and answers the chat's id; what a spec adds to a chat
// (a message, a patch, a lorebook) it does itself after it. `prompts` reads the prompts stored.
import { expect, type APIRequestContext, type APIResponse } from "@playwright/test";

/** Stores the chat model as first run's "Confirm" does (`PUT /api/provider`). */
export const setProvider = (request: APIRequestContext, stored: object): Promise<APIResponse> => request.put("/api/provider", { data: stored });

/** Picks the image model at the provider of its own address, added where there is none, else at the chat model's. */
export async function setImages(request: APIRequestContext, own: { model: string; base_url?: string; api_key?: string }): Promise<APIResponse> {
  let at: number;
  if (own.base_url !== undefined) {
    const added = await request.post("/api/provider-list", { data: { base_url: own.base_url, api_key: own.api_key } });
    if (!added.ok()) return added;
    at = (await added.json()).id;
  } else {
    const now = await (await request.get("/api/provider-list")).json();
    at = now.kinds.find((kind: { kind: string }) => kind.kind === "chat")?.provider_id;
  }
  const picked = await request.put("/api/kinds/images", { data: { provider_id: at, model: own.model } });
  return picked.ok() ? request.get("/api/images") : picked;
}

/** Changes the given settings (`PATCH /api/settings`); a refusal fails the spec with the server's answer. */
export async function setSettings(request: APIRequestContext, data: object): Promise<void> {
  const set = await request.patch("/api/settings", { data });
  expect(set.status(), await set.text()).toBe(200);
}

/** Runs `run` with the app's language `code`, then puts back the language read before (English where none was set). */
export async function inLanguage<T>(request: APIRequestContext, code: string, run: () => Promise<T>): Promise<T> {
  const before: string | null = (await (await request.get("/api/settings")).json()).app_language;
  await setSettings(request, { app_language: code });
  try {
    return await run();
  } finally {
    await setSettings(request, { app_language: before ?? "en" });
  }
}

/** A character of a card as `POST /api/chats` names it: the card's version and the character's id there. */
export type Cast = { version_id: number; character: string };

/**
 * Starts a chat and answers its id. `who` is a card's number (its first character) or the characters themselves
 * (none: a chat without a character); `extra` is what else the request carries (`persona_id`).
 */
export async function chatWith(request: APIRequestContext, who: number | Cast[], extra: object = {}): Promise<number> {
  let characters = who;
  if (typeof who === "number") {
    const shown = await (await request.get(`/api/cards/${who}`)).json();
    characters = [{ version_id: shown.card.version_id, character: shown.characters[0].id }];
  }
  const response = await request.post("/api/chats", { data: { characters, ...extra } });
  expect(response.status(), await response.text()).toBe(201);
  return (await response.json()).chat.id;
}

/** A prompt as `GET /api/prompt-presets` lists it: Default's id is null; an entry is named, on or off, and of a kind (a slot has no text). */
export interface Prompt {
  id: number | null;
  name: string;
  entries: { name: string; on: boolean; kind: "text" | "slot" | "special"; text?: string }[];
  /** How many cards outside the Trash go by it. */
  cards: number;
}

/** The prompts stored, Default among them. */
export const prompts = async (request: APIRequestContext): Promise<Prompt[]> => (await request.get("/api/prompt-presets")).json();
