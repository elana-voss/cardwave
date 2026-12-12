// The transport of client.ts: the request, its failures (`ApiError`), the page's mark, and what the areas share. Imported by ../client.ts and the other parts alone; client.ts gives it to the screens.
import type { Code } from "../generated/Code";
import type { Copied } from "../generated/Copied";
import { language, wording } from "../../language/language";
import { type Answered, errorWords, spokenCode } from "../../language/errors";

/** A request the server refused. The message is the UI's words for its code (language/errors.ts), never the server's sentence. */
export class ApiError extends Error {
  /** The error's code, where the answer is the server's. */
  readonly code: Code | null;
  /** What the server's answer gives with its code (the seconds of a wait, ...). */
  readonly details: NonNullable<Answered>["details"];
  /** Whether it is told as Cardwave's own failure ("Something went wrong in Cardwave"), which says nothing more. */
  readonly internal: boolean;
  constructor(
    readonly status: number,
    body: Answered | Code,
  ) {
    const answered = typeof body === "string" ? { code: body } : body;
    super(errorWords(status, answered));
    this.code = answered?.code ?? null;
    this.details = answered?.details ?? {};
    this.internal = spokenCode(status, answered) === "internal";
  }
}

/** Whether a request failed in Cardwave itself, which its words say no more of than that. */
export const isInternal = (error: unknown) => error instanceof ApiError && error.internal;

/** Whether a request failed because it needs a model and the user has no provider yet: the server's 424. */
export const needsSetup = (error: unknown) => error instanceof ApiError && error.status === 424;

/** The page's mark, by which the server knows a change it made. Made of chance, as `crypto.randomUUID` is not there for a page of the home network, which is not a secure context. */
export const PAGE = Array.from({ length: 4 }, () => Math.random().toString(36).slice(2, 10)).join("");

/** Whether a request was refused as the server waits for the password: its 423. */
export const isLocked = (error: unknown) => error instanceof ApiError && error.status === 423;
/** Whether what was asked for is not there (any more): its 404. */
export const isGone = (error: unknown) => error instanceof ApiError && error.status === 404;

/** The header of a 401 that says the page is to sign in (`SIGN_IN` in server/src/api.rs). */
const SIGN_IN = "x-cardwave-sign-in";

/** Whether the page is starting anew. */
let leaving = false;

/** Whether the page has started as an account's: before, it may be asked to sign in, and is shown the sign-in screen anyway. */
let started = false;
export const startedSignedIn = () => void (started = true);

/** The page is to sign in: one that has started starts anew, once, and main.ts asks it to. */
function signedOut(): void {
  if (leaving || !started) return;
  leaving = true;
  location.reload();
}

/** Sends `body` as JSON, or as it is when it is a file. Returns the answer, unless the server refused. `signal` hangs up; `more` is headers of the request's own. */
export async function send(method: string, path: string, body?: unknown, signal?: AbortSignal, more: Record<string, string> = {}, keepalive = false): Promise<Response> {
  const headers: Record<string, string> = { "X-Cardwave-Page": PAGE, ...more };
  const init: RequestInit = { method, headers, signal, keepalive };
  if (body instanceof Blob) {
    init.body = body;
  } else if (body !== undefined) {
    init.body = JSON.stringify(body);
    headers["Content-Type"] = "application/json";
  }
  const res = await fetch(path, init);
  if (res.status === 401 && res.headers.has(SIGN_IN)) signedOut();
  if (!res.ok) {
    // An answer that is not the server's JSON (a proxy's) is worded by its status.
    throw new ApiError(res.status, await res.json().catch(() => null));
  }
  return res;
}

/** [`send`] for an answer that is JSON, or nothing. */
export async function request<T>(method: string, path: string, body?: unknown, signal?: AbortSignal): Promise<T> {
  const res = await send(method, path, body, signal);
  return res.status === 204 ? (undefined as T) : res.json();
}

/** The store of the provider that is on its way, on whichever screen it was started: done when it has been answered. */
export let storing: Promise<unknown> = Promise.resolve();

/** The word a copy's name ends in, in the page's language, which the server puts in the copy's name ("Rig (copy)"). */
export const copied = (): Copied => ({ copy: wording("common-copy-word") });

/** Counts `sent` as the store of the provider that is on its way, until it is answered either way. */
export function store<T>(sent: Promise<T>): Promise<T> {
  storing = sent.catch(() => {});
  return sent;
}

/** `path` with what `query` asks for behind it; what is empty is left out, and a list is asked for item by item. */
export function withQuery(path: string, query: object): string {
  const asked = new URLSearchParams();
  for (const [key, value] of Object.entries(query)) {
    for (const one of [value].flat()) if (one) asked.append(key, one);
  }
  return asked.size ? `${path}?${asked}` : path;
}

/** A file to save, under the name the server gives it. */
export type Download = { name: string; file: Blob };

/** Asks for a file to save; it is called `unnamed` when the server names none. */
export async function download(path: string, unnamed: string): Promise<Download> {
  const res = await send("GET", path);
  const named = /filename\*=UTF-8''([^;]+)/.exec(res.headers.get("Content-Disposition") ?? "");
  return { name: named ? decodeURIComponent(named[1]) : unnamed, file: await res.blob() };
}
