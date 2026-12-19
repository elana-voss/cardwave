// Runs the desktop app for a test (this folder's debug build, or a given program such as the installed one) on
// a scratch folder in `CARDWAVE_DATA_DIR` with a throwaway database key, which `restart` keeps, driven through
// tauri-driver (WebDriver; 2.1.0 by `cargo install tauri-driver --locked`). Nothing may listen on port 4455.
// Windows: an `msedgedriver` of the installed WebView2's version, which updates itself: compare `msedgedriver
// --version` with `reg query "HKLM\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"
// /v pv`; a new one from `https://msedgedriver.microsoft.com/<version>/edgedriver_win64.zip` (signed by
// Microsoft); both in `%USERPROFILE%\.cargo\bin` (a hook refuses writing there: a newer one goes into
// `.checklists/edgedriver<version>/`, put first on `PATH`). Linux: WebKitWebDriver, under Xvfb with Openbox and
// `GDK_BACKEND=x11` (`tools/wsl.sh desktop-test`); downloads go to the scratch folder (its own `user-dirs.dirs`).
//
// Node 24 runs these `.ts` files as they are, only stripping types: no constructor parameter properties or
// enums; imports name their file with `.ts`. The window opens without an address, so on first run on `#/setup`;
// a hidden file field takes a path through WebDriver's "element value"; tauri-driver's environment reaches the
// app, and on Windows it passes `ms/cdp/execute` on to WebView2.
import { spawn, spawnSync, type ChildProcess } from "node:child_process";
import { randomBytes } from "node:crypto";
import { existsSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";

const root = resolve(import.meta.dirname, "..", "..");
export const WINDOWS = process.platform === "win32";
const PORT = 4455;
const NATIVE_PORT = 4456;
const DRIVER = `http://127.0.0.1:${PORT}`;
/** The key WebDriver names an element by. */
export const ELEMENT = "element-6066-11e4-a52e-4f735466cecf";

type Element = string;

/** This folder's debug build of the app (`CARGO_TARGET_DIR` moves it). */
export function debugProgram(): string {
  return join(process.env.CARGO_TARGET_DIR ?? join(root, "target"), "debug", WINDOWS ? "cardwave.exe" : "cardwave");
}

async function call<T>(method: string, path: string, body?: unknown): Promise<T> {
  const res = await fetch(DRIVER + path, {
    method,
    headers: { "content-type": "application/json" },
    body: body === undefined ? undefined : JSON.stringify(body),
  });
  const { value } = (await res.json()) as { value: T & { error?: string; message?: string } };
  if (!res.ok) throw new Error(`${method} ${path}: ${value?.error}: ${value?.message}`);
  return value;
}

/** Asks again until `ask` has an answer; says what was waited for when none comes. */
export async function until<T>(what: string, ask: () => Promise<T | null | undefined | false> | T | null | undefined | false, ms = 15_000): Promise<T> {
  let last: unknown;
  for (const end = Date.now() + ms; Date.now() < end; await sleep(100)) {
    try {
      const answer = await ask();
      if (answer) return answer;
    } catch (error) {
      last = error;
    }
  }
  throw new Error(`waited ${ms} ms for ${what}${last ? `: ${last}` : ""}`);
}

/** What the app is started as: its program, else this folder's debug build (built first); and, for a restart, its folder and key. */
export interface Start {
  exe?: string;
  scratch?: string;
  key?: string;
}

/** The running app: its window, and the scratch folder all of it is kept in. */
export class Desktop {
  readonly scratch: string;
  /** Where the app keeps its database. */
  readonly data: string;
  /** Where the window saves files. */
  readonly downloads: string;
  private readonly exe: string;
  private readonly key: string;
  private readonly driver: ChildProcess;
  private readonly session: string;

  private constructor(exe: string, scratch: string, key: string, driver: ChildProcess, session: string) {
    this.exe = exe;
    this.scratch = scratch;
    this.key = key;
    this.driver = driver;
    this.session = session;
    this.data = join(scratch, "data");
    this.downloads = join(scratch, "downloads");
  }

  /** Starts the app (`given.exe`, else the UI and the app built first) on a new scratch folder, or on `given.scratch` with its `key`. */
  static async start(given: Start = {}): Promise<Desktop> {
    for (const [command, args] of given.exe
      ? []
      : ([
          ["npm", ["--prefix", "web", "run", "build"]],
          ["cargo", ["build", "-p", "cardwave-desktop"]],
        ] as const)) {
      const built = spawnSync(command, args, { cwd: root, stdio: "inherit", shell: command === "npm" });
      if (built.status !== 0) throw new Error(`${command} ${args.join(" ")} failed`);
    }
    const exe = given.exe ?? debugProgram();
    // A driver left over from a run that was cut short would answer in place of
    // the new one, with that run's folder and key.
    if (await call("GET", "/status").then(() => true, () => false)) {
      throw new Error(`port ${PORT} is in use: end the tauri-driver of an earlier run first`);
    }

    const scratch = given.scratch ?? join(tmpdir(), `cardwave-desktop-test-${process.pid}`);
    if (!given.scratch) rmSync(scratch, { recursive: true, force: true });
    mkdirSync(join(scratch, "downloads"), { recursive: true });
    // The app takes its folder and key from here, and so never opens the user's
    // own data. Should it ever look there all the same, this key does not fit.
    const key = given.key ?? randomBytes(32).toString("hex");
    const env: NodeJS.ProcessEnv = { ...process.env, CARDWAVE_DATA_DIR: scratch, CARDWAVE_DB_KEY: key, CARDWAVE_USER: "local" };
    if (!WINDOWS) {
      // Linux: the Downloads folder is the one XDG's user-dirs.dirs names, which both WebKitGTK and the app read.
      env.XDG_CONFIG_HOME = join(scratch, "config");
      mkdirSync(env.XDG_CONFIG_HOME, { recursive: true });
      writeFileSync(join(env.XDG_CONFIG_HOME, "user-dirs.dirs"), `XDG_DOWNLOAD_DIR="${join(scratch, "downloads")}"
`);
    }
    // On Linux in a process group of its own, so that `stop` ends WebKitWebDriver and the app with it.
    const driver = spawn("tauri-driver", ["--port", String(PORT), "--native-port", String(NATIVE_PORT)], { env, stdio: ["ignore", "inherit", "inherit"], detached: !WINDOWS });
    let failed: Error | undefined;
    driver.on("error", (error) => (failed = new Error(`cannot start tauri-driver (is it installed and on PATH?): ${error.message}`)));
    // A run that is cut short takes the driver and the app with it.
    process.once("exit", () => stop(driver, scratch));
    try {
      await until("tauri-driver", async () => {
        if (failed) throw failed;
        return (await call<{ ready: boolean }>("GET", "/status")).ready;
      });
      const capabilities = { alwaysMatch: { browserName: "wry", "tauri:options": { application: exe } } };
      const { sessionId } = await call<{ sessionId: string }>("POST", "/session", { capabilities });
      const desktop = new Desktop(exe, scratch, key, driver, sessionId);
      // Files are saved without asking, into the scratch folder and not the user's Downloads (Linux: by user-dirs.dirs).
      if (WINDOWS) await desktop.send("POST", "/ms/cdp/execute", {
        cmd: "Browser.setDownloadBehavior",
        params: { behavior: "allow", downloadPath: desktop.downloads },
      });
      return desktop;
    } catch (error) {
      stop(driver, scratch);
      throw error;
    }
  }

  private send<T>(method: string, path: string, body?: unknown): Promise<T> {
    return call<T>(method, `/session/${this.session}${path}`, body);
  }

  /** Closes the app and removes its scratch folder, unless it is `kept`. */
  async close(kept = false): Promise<void> {
    // The session may be gone with its window already; the driver is ended either way.
    await this.send("DELETE", "").catch(() => {});
    stop(this.driver, kept ? undefined : this.scratch);
  }

  /** Closes the app and starts it again on the same folder and key, as the user opens it again. */
  async restart(): Promise<Desktop> {
    await this.close(true);
    return Desktop.start({ exe: this.exe, scratch: this.scratch, key: this.key });
  }

  /**
   * The first shown element that matches, once there is one; with `hidden`, the first at all (a file field, which
   * the page never shows). A screen keeps parts it does not show (first run's steps, a switch's other side, the
   * narrow window's bar) with the same texts and addresses; a click on one of those is "not interactable", so the
   * first shown one is taken, as Playwright's getByRole does.
   */
  find(css: string, hidden = false): Promise<Element> {
    return until(css, () => this.shown({ using: "css selector", value: css }, hidden));
  }

  /** The first shown element of this kind with exactly this text, once there is one (`find` says why shown). */
  findText(tag: string, text: string): Promise<Element> {
    // XPath has no escapes: a text with a double quote in it is put together from its parts.
    const quoted = text.includes('"') ? `concat(${text.split('"').map((part) => `"${part}"`).join(`, '"', `)})` : `"${text}"`;
    const value = `//${tag}[normalize-space()=${quoted}]`;
    return until(`${tag} “${text}”`, () => this.shown({ using: "xpath", value }));
  }

  /** The first element the query finds that is shown, or with `hidden` the first at all. */
  private async shown(query: { using: string; value: string }, hidden = false): Promise<Element | undefined> {
    const all = await this.send<Record<string, string>[]>("POST", "/elements", query);
    for (const one of all) if (hidden || (await this.displayed(one[ELEMENT]))) return one[ELEMENT];
    return undefined;
  }

  /**
   * WebDriver's "displayed", but for one mistake of WebKitWebDriver (Linux): it calls hidden any element with its own
   * `overflow` other than `visible` that holds only text, such as a `fitText` line (a card's title in the library;
   * measured in 250 on a plain `<div style="overflow:hidden">`). Such one is judged in the page as shown when it
   * is rendered, visible and not transparent, and has a size; Windows' driver has no such mistake and is asked alone.
   */
  private async displayed(element: Element): Promise<boolean> {
    if (await this.send<boolean>("GET", `/element/${element}/displayed`)) return true;
    if (WINDOWS) return false;
    return this.run<boolean>(
      `const e = arguments[0], box = e.getBoundingClientRect();
       return getComputedStyle(e).overflow !== "visible" && ![...e.children].length
         && e.checkVisibility({ opacityProperty: true, visibilityProperty: true }) && box.width > 0 && box.height > 0;`,
      { [ELEMENT]: element },
    );
  }

  text(element: Element): Promise<string> {
    return this.send("GET", `/element/${element}/text`);
  }

  click(element: Element): Promise<void> {
    return this.send("POST", `/element/${element}/click`, {});
  }

  /** Types into a field; a file field takes the file's path. */
  type(element: Element, text: string): Promise<void> {
    return this.send("POST", `/element/${element}/value`, { text });
  }

  /** Moves the mouse onto an element. */
  hover(element: Element): Promise<void> {
    const move = { type: "pointerMove", duration: 0, origin: { [ELEMENT]: element }, x: 0, y: 0 };
    return this.send("POST", "/actions", { actions: [{ type: "pointer", id: "mouse", parameters: { pointerType: "mouse" }, actions: [move] }] });
  }

  /** Presses on an element with a mouse button (0 the left, 2 the right), `times` in a row. */
  press(element: Element, button = 0, times = 1): Promise<void> {
    const move = { type: "pointerMove", duration: 0, origin: { [ELEMENT]: element }, x: 0, y: 0 };
    const clicks = Array.from({ length: times }, () => [{ type: "pointerDown", button }, { type: "pointerUp", button }]).flat();
    return this.send("POST", "/actions", { actions: [{ type: "pointer", id: "mouse", parameters: { pointerType: "mouse" }, actions: [move, ...clicks] }] });
  }

  /** Presses on the middle of an element, moves the mouse by `dx`, `dy` in `steps` steps and lets go. */
  drag(element: Element, dx: number, dy: number, steps = 6): Promise<void> {
    const start = { type: "pointerMove", duration: 0, origin: { [ELEMENT]: element }, x: 0, y: 0 };
    const moves = Array.from({ length: steps }, () => ({ type: "pointerMove", duration: 30, origin: "pointer", x: Math.round(dx / steps), y: Math.round(dy / steps) }));
    const actions = [start, { type: "pointerDown", button: 0 }, ...moves, { type: "pointerUp", button: 0 }];
    return this.send("POST", "/actions", { actions: [{ type: "pointer", id: "mouse", parameters: { pointerType: "mouse" }, actions }] });
  }

  /** The app's windows, by WebDriver's handles. */
  windows(): Promise<string[]> {
    return this.send("GET", "/window/handles");
  }

  /** Drives the window `handle` from now on. */
  switchTo(handle: string): Promise<void> {
    return this.send("POST", "/window", { handle });
  }

  /** Shows another page in the window. */
  go(url: string): Promise<void> {
    return this.send("POST", "/url", { url });
  }

  /** Writes a PNG picture of what the window shows to `file`. */
  async screenshot(file: string): Promise<void> {
    writeFileSync(file, Buffer.from(await this.send<string>("GET", "/screenshot"), "base64"));
  }

  /** The address of the page in the window. */
  url(): Promise<string> {
    return this.send("GET", "/url");
  }

  /** Waits until the page is there: its toast is, empty and so not shown under WebKitGTK. */
  async pageIsThere(): Promise<void> {
    await this.find("#toast", true);
  }

  /** Waits until the window shows the app's own page (an address), not the start-up one without. */
  appPage(): Promise<boolean> {
    return until("the app's page", async () => (await this.url()).startsWith("http"));
  }

  /** Runs a script in the page and returns what it returns. */
  run<T>(script: string, ...args: unknown[]): Promise<T> {
    return this.send("POST", "/execute/sync", { script, args });
  }
}

/** Ends tauri-driver with the driver and app it started, then removes the scratch folder, where one is named. */
function stop(driver: ChildProcess, scratch?: string): void {
  if (driver.pid && WINDOWS) spawnSync("taskkill", ["/pid", String(driver.pid), "/T", "/F"], { stdio: "ignore" });
  if (driver.pid && !WINDOWS) {
    try {
      process.kill(-driver.pid, "SIGKILL");
    } catch {
      // The group is gone already.
    }
  }
  if (scratch && existsSync(scratch)) rmSync(scratch, { recursive: true, force: true, maxRetries: 20, retryDelay: 250 });
}
