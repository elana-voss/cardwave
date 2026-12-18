// Account settings, the page "Advanced" (board "Settings › Advanced"), what is seldom changed (the split into basic
// and advanced, milestone 70): the groups "Helper model" (the server's `worker_model`; ../models/models-group.ts),
// "Chat without a character" (`plainGroup`), "Tighter prose" (`fairCopyGroup`: the switch `fair_copy` and the editing
// model, the kind `edits`), Library (`describeLines`), "Tools for the AI" (../settings/tools.ts; the owner,
// 2026-11-15, milestone 144), Data (`dataGroup`: export; the thumbnails keep in check by themselves, so the cache has
// no line), then "Sampling", the account's values for a reply for the chat model, the model presets
// (../settings/presets.ts), and last "Your own CSS" (../settings/own-css.ts) in a box of its own. Each setting stands
// here or in Settings, never in both.
import { wording } from "../language/language";
import { setOff, setFieldOff } from "../off";
import { failureWords } from "../language/errors";
import {
  changeSettings,
  describeCards,
  stopDescribing,
  getDescribing,
  getDescribingAgain,
  getSampling,
  getProviderList,
  getSettings,
  describeAllAgain,
  setSampling,
  stopDescribingAgain,
} from "../api/client";
import type { Describing } from "../api/generated/Describing";
import type { DescribingAgain } from "../api/generated/DescribingAgain";
import type { ExportFormat } from "../api/generated/ExportFormat";
import type { Sampling } from "../api/generated/Sampling";
import type { ServerEvent } from "../api/generated/ServerEvent";
import type { Style } from "../api/generated/Style";
import { crumbs, el, failure, group, item, newest, noticeBox, oneAtATime, reason, savedChoice, selectField, type View } from "../dom";
import { clause, count } from "../format";
import { says } from "../models/kinds";
import { modelName } from "../models/provider-form";
import { modelsGroup } from "../models/models-group";
import { ownCssGroup } from "../settings/own-css";
import { lineFiller, settingSwitch } from "../settings/setting-lines";
import { presetsGroup } from "../settings/presets";
import { textLine } from "../settings/text-line";
import { toolsGroup } from "../settings/tools";
import { field } from "../models/provider-form";
import { LABELS } from "../setting-labels";

/**
 * The sampling values, in the order of the page, with their ranges; whole numbers have none after the point.
 *
 * At `#/settings/advanced`: a page under the settings as the Trash is, with the path "Settings / Advanced", to which
 * the settings' last box leads (`advancedGroup` in settings.ts). Sampling's eight values stand in two columns
 * (`.sampling`), one in a narrow window, each a text field for a number with a decimal point (a whole number's digits
 * alone), kept as it is typed: no Save. A value out of its range, or no number, is red (`.wrong`), with its range
 * under it, and is not kept; the others are, each change a store of all of them (`setSampling`), the last typed going
 * last. A preset put in use, a store in another window (the event `provider`) and the server heard again have the
 * values and the background model read anew, a field typed into since keeping what was typed; the settings changed in
 * another window (the event `settings`) every line that shows one. One store at a time (`oneStore`) for a preset put
 * in use; the presets are read anew after the values, as which is in use goes by them.
 */
export const SAMPLING: { key: keyof Sampling; label: () => string; whole: boolean; min?: number; max?: number; hint?: () => string }[] = [
  { key: "context_size", label: () => wording("advanced-context-size"), whole: true, min: 512, hint: () => wording("advanced-context-hint") },
  { key: "temperature", label: () => wording("advanced-temperature"), whole: false, min: 0, max: 2, hint: () => wording("advanced-temperature-about") },
  { key: "top_p", label: () => wording("advanced-top-p"), whole: false, min: 0, max: 1, hint: () => wording("advanced-top-p-about") },
  { key: "top_k", label: () => wording("advanced-top-k"), whole: true, min: 0, max: 1000, hint: () => wording("advanced-top-k-about") },
  { key: "min_p", label: () => wording("advanced-min-p"), whole: false, min: 0, max: 1, hint: () => wording("advanced-min-p-about") },
  { key: "frequency_penalty", label: () => wording("advanced-frequency"), whole: false, min: -2, max: 2, hint: () => wording("advanced-frequency-about") },
  { key: "presence_penalty", label: () => wording("advanced-presence"), whole: false, min: -2, max: 2, hint: () => wording("advanced-presence-about") },
  { key: "seed", label: () => wording("advanced-seed"), whole: true, hint: () => wording("advanced-seed-about") },
];

/** What a value's field holds as its value: `null` for empty, `undefined` where it is no number or out of its range. */
export function valueOf(typed: string, { whole, min, max }: (typeof SAMPLING)[number]): number | null | undefined {
  const text = typed.trim().replace("−", "-");
  if (!text) return null;
  // A whole number takes digits alone: its comma or point may be one of thousands, and "1,000" read as 1 would be kept.
  if (whole && !/^-?\d+$/.test(text)) return undefined;
  const value = Number(text.replace(",", "."));
  if (!Number.isFinite(value)) return undefined;
  if ((min !== undefined && value < min) || (max !== undefined && value > max)) return undefined;
  return value;
}

/** What a value's field shows of the value `key` of `kept`: empty where it has none. */
const textOf = (kept: Sampling, key: keyof Sampling) => (kept[key] === null || kept[key] === undefined ? "" : String(kept[key]));

/** What a value's hint says while it is wrong. */
function range({ whole, min, max }: (typeof SAMPLING)[number]): string {
  if (min !== undefined && max !== undefined) {
    const ends = { min: String(min).replace("-", "−"), max: String(max).replace("-", "−") };
    return whole ? wording("advanced-whole-from-to", ends) : wording("advanced-from-to", ends);
  }
  if (min !== undefined) return wording("advanced-whole-from", { min: String(min) });
  return whole ? wording("advanced-whole") : wording("advanced-number");
}

/**
 * Runs a store unless one is on its way from this page, in which case it is not begun; answers whether it was.
 */
function oneStore(): (store: () => Promise<unknown>) => Promise<boolean> {
  let storing = false;
  return async (store) => {
    if (storing) return false;
    storing = true;
    try {
      await store();
    } finally {
      storing = false;
    }
    return true;
  };
}

/** The part "Sampling": its fields, kept as typed, and `read`, which shows what is stored. */
export function samplingPart() {
  const notice = noticeBox();
  const fields = SAMPLING.map((value) => {
    const input = el("input", { name: value.key, className: "field", type: "text", inputMode: "decimal", autocomplete: "off" });
    setFieldOff(input, true);
    const about = el("small", { className: "hint" }, value.hint?.() ?? "");
    return { ...value, input, about, node: field(value.label(), input, about) };
  });
  /** What each field showed when it was last filled: one that holds otherwise now was typed into. */
  let shown: string[] = fields.map(() => "");
  /** The stores on their way: the answer of one that is not the last is not shown. */
  let sending = 0;

  /** Shows the values `kept`, but in the fields typed into since they were last filled where `typed` says so. */
  function fill(kept: Sampling, typed = false): void {
    // Shut until the first reading: a value typed before it would send the others as empty.
    fields.forEach(({ key, input }, index) => {
      setFieldOff(input, false);
      const text = textOf(kept, key);
      if (!typed || input.value === shown[index]) input.value = text;
      shown[index] = text;
    });
  }

  /** Keeps every value that is right, as it stands now. */
  async function keep(): Promise<void> {
    const values: Sampling = {} as Sampling;
    for (const value of fields) {
      const now = valueOf(value.input.value, value);
      const wrong = now === undefined;
      value.input.classList.toggle("wrong", wrong);
      value.input.ariaInvalid = String(wrong);
      value.about.textContent = wrong ? range(value) : (value.hint?.() ?? "");
      // A wrong value is not kept: the stored one stays.
      (values as Record<string, number | null>)[value.key] = wrong ? (valueOf(shown[fields.indexOf(value)], value) ?? null) : now;
    }
    const mine = ++sending;
    try {
      const kept = await setSampling(values);
      if (mine !== sending) return;
      shown = fields.map(({ key }) => textOf(kept, key));
      notice.replaceChildren();
    } catch (error) {
      if (mine === sending) notice.replaceChildren(failure(reason(error)));
    }
  }
  for (const { input } of fields) input.addEventListener("input", () => void keep());

  const about = el("p", { className: "hint" }, wording("advanced-sampling-about-none"));
  const node = el(
    "section",
    { className: "sampling-part flex f-col" },
    el("div", null, el("h2", { className: "t-heading" }, wording("advanced-sampling")), about),
    notice,
    el("div", { className: "sampling" }, ...fields.map(({ node }) => node)),
  );
  /** Reads what is stored; `typed` keeps what was typed into a field since it was last filled. */
  async function read(typed = true): Promise<void> {
    // The line names the chat model in use; a list that does not come leaves the line as it was.
    void getProviderList().then(
      (view) => {
        const id = says(view, "chat", false);
        const model = id && modelName(id);
        about.textContent = model ? wording("advanced-sampling-about", { model }) : wording("advanced-sampling-about-none");
      },
      () => {},
    );
    try {
      fill(await getSampling(), typed);
    } catch (error) {
      notice.replaceChildren(failure(reason(error)));
    }
  }
  return { node, read };
}

const formats = (): [ExportFormat, string][] => ([
  ["sillytavern_v3", wording("advanced-sillytavern-v3")],
  ["ccv4", wording("advanced-ccv4")],
]);

/** The cards describing would read, beside "Describe characters", spoken of as cards, not tokens (Claude,
 * 2026-11-15); nothing while it runs. */
export function describeCost({ waiting, left }: Describing): string {
  if (waiting > 0 || left === 0) return "";
  return wording("advanced-describe-cost", { count: left });
}

/** What the line "Cards described" says of how far the describing has come. */
function describedText({ waiting, left }: Describing): string {
  if (waiting > 0) return wording("advanced-describing", { count: String(waiting) });
  if (left === 0) return wording("advanced-all-described");
  return wording("advanced-not-described", { count: left });
}

/** What the line "Cards described" says: how far describing all again has come, or where it was stopped,
 * else how far the describing has. */
export function describingSays(describing: Describing | null, again: DescribingAgain | null): string {
  if (again && again.waiting > 0) return wording("advanced-describe-again-far", { done: again.done, all: again.done + again.waiting });
  if (again && again.characters === 0) return wording("advanced-no-characters");
  if (describing && describing.waiting > 0) return describedText(describing);
  if (again && again.stopped && again.done < again.characters) return wording("advanced-describe-again-stopped", { done: again.done, all: again.characters });
  return describing ? describedText(describing) : "";
}

/** The temporary line "Interview style" (the owner's yes): which of the three ways the interview asks; Tree at the start. */
function interviewLine(): HTMLElement[] {
  const wrong = el("div", { className: "item-wrong" });
  const options: [Style, string][] = [
    ["tree", wording("advanced-interview-tree")],
    ["cloud", wording("advanced-interview-cloud")],
    ["hybrid", wording("advanced-interview-hybrid")],
  ];
  const choice = savedChoice<Style>(
    LABELS.advanced.interview,
    options,
    wrong,
    () => getSettings().then((settings) => settings.interview_style),
    (style) => changeSettings({ interview_style: style }).then((settings) => settings.interview_style),
  );
  return [item(LABELS.advanced.interview, wording("advanced-interview-about"), choice.node), wrong];
}

/**
 * What a button's server call and a fresh reading share: only the answer to the newest question is shown (a reading
 * sent before a press is older than the press's answer; one sent since, newer), and a reading's failure stands in `why`.
 */
function freshest<T>(get: () => Promise<T>, show: (now: T) => void, why: HTMLElement) {
  const order = newest();
  return {
    read() {
      const mine = order.ask();
      get().then(
        (now) => void (order.take(mine) && show(now)),
        (error) => void (order.take(mine) && why.replaceChildren(failure(reason(error)))),
      );
    },
    async press(call: () => Promise<T>) {
      const mine = order.ask();
      const now = await call();
      if (order.take(mine)) show(now);
    },
  };
}

/** Rewrites a line's failure only when its words changed. */
function showFailed(why: HTMLElement, failed: string) {
  if (why.textContent !== failed) why.replaceChildren(...(failed ? [failure(failed)] : []));
}

/**
 * The two lines of "Library" for the cards the worker model describes: the switch that has it describe each card
 * imported, which is the server's setting and off until it is set, and "Characters described": "Describe characters" describes
 * every character not described yet, "Describe all again" every character not in the Trash anew, a Stop while it runs. The
 * line says how far either has come; why the last that failed did stands under it, each in its own place. The cost
 * stands in the line (tools/needs_measure.py again-cost; no dialog). `read` asks how far anew: when the line is made,
 * and when the server tells of a card queued or described.
 */
function describeLines(): { lines: HTMLElement[]; read(): void; readSwitch(): void } {
  const wrong = el("div", { className: "item-wrong" });
  const attempt = oneAtATime(wrong);
  const label = LABELS.advanced.describe;
  const { toggle, show: showSwitch } = settingSwitch(attempt, label, (s) => s.describe_imported, (on) => ({ describe_imported: on }));
  const says = el("span", { className: "meta" });
  const cost = el("span", { className: "meta" });
  const why = el("div", { className: "item-wrong" });
  const whyAgain = el("div", { className: "item-wrong" });
  const button = setOff(el("button", { type: "button", className: "btn btn-secondary on-box" }, wording("advanced-describe-cards")), wording("off-wait"));
  const againButton = setOff(el("button", { type: "button", className: "btn btn-secondary on-box" }, wording("advanced-describe-again")), wording("off-wait"));
  let describing: Describing | null = null;
  let again: DescribingAgain | null = null;
  const say = () => {
    if (describing || again) says.textContent = describingSays(describing, again);
  };
  const cards = freshest(
    getDescribing,
    (now) => {
      describing = now;
      // While it runs the button is Stop, as "Describe all again"'s is.
      button.textContent = now.waiting > 0 ? wording("advanced-describe-again-stop") : wording("advanced-describe-cards");
      setOff(button, now.waiting === 0 && now.left === 0 ? wording("off-all-described") : null);
      cost.textContent = describeCost(now);
      say();
      showFailed(why, now.waiting === 0 && now.failure ? wording("advanced-failed", { count: now.failed, failure: clause(failureWords(now.failure)) }) : "");
    },
    why,
  );
  const characters = freshest(
    getDescribingAgain,
    (now) => {
      again = now;
      const running = now.waiting > 0;
      againButton.textContent = running ? wording("advanced-describe-again-stop") : wording("advanced-describe-again");
      setOff(againButton, !running && now.characters === 0 ? wording("off-no-cards") : null);
      say();
      showFailed(whyAgain, !running && now.failure ? wording("advanced-describe-again-failed", { count: now.failed, failure: clause(failureWords(now.failure)) }) : "");
    },
    whyAgain,
  );
  const refused = el("div", { className: "item-wrong" }); // its own place: the readings rewrite `why` and `whyAgain`
  const pressing = oneAtATime(refused);
  button.onclick = () => pressing(() => cards.press(describing && describing.waiting > 0 ? stopDescribing : describeCards));
  againButton.onclick = () => pressing(() => characters.press(again && again.waiting > 0 ? stopDescribingAgain : describeAllAgain));
  const read = () => {
    cards.read();
    characters.read();
  };
  const readSwitch = () =>
    void getSettings().then(showSwitch, (error) => wrong.replaceChildren(failure(reason(error))));
  readSwitch();
  read();
  const switchLine = item(label, wording("advanced-describe-about"), toggle);
  const describedLine = item(LABELS.advanced.described, says, button);
  says.after(cost, el("span", { className: "meta" }, wording("advanced-describe-again-about")));
  switchLine.append(wrong);
  describedLine.append(againButton, refused, why, whyAgain);
  return {
    lines: [switchLine, describedLine],
    read,
    readSwitch,
  };
}

/**
 * The group "Chat without a character": the one text every such chat's AI is told (the owner, 2026-10-18), its
 * `{{date}}` and `{{time}}` filled in at each message.
 */
export function plainGroup(): { node: HTMLElement; read(): void; left(): void } {
  const notice = noticeBox();
  const told = textLine({ label: LABELS.advanced.told, says: wording("advanced-told-about") }, (settings) => settings.plain_prompt, (text) => ({ plain_prompt: text }), notice);
  const read = () => void getSettings().then(told.reading(), () => {});
  read();
  return { node: group(wording("advanced-plain"), null, notice, el("div", { className: "group" }, told.node)), read, left: told.save };
}

/**
 * The group "Tighter prose": the switch that has each new reply of a character in a roleplay edited before it
 * shows (FairCopy, milestone 214), and under it the editing model's line, the chat model's until one is picked.
 * The switch and the model line share the group's notice.
 */
export function fairCopyGroup(): { node: HTMLElement; read(): void; readModels(): void } {
  const notice = noticeBox();
  const tighten = settingSwitch(oneAtATime(notice), LABELS.advanced.tighten, (s) => s.fair_copy, (on) => ({ fair_copy: on }));
  const models = modelsGroup({
    title: wording("advanced-tighten"),
    kinds: [["edits", wording("advanced-the-editor")]],
    lead: [item(LABELS.advanced.tighten, wording("advanced-tighten-about"), tighten.toggle)],
    notice,
  });
  const read = lineFiller(notice)(getSettings, tighten.show);
  read();
  return { node: models.node, read, readModels: models.read };
}

/**
 * The group "Data" of Advanced: what Export writes (its format, and whether a CCV4 card holds each text's
 * earlier versions).
 */
function dataGroup(): { node: HTMLElement; read(): void } {
  const notice = noticeBox();
  const attempt = oneAtATime(notice);
  const format = selectField(
    formats().map(([value, label]) => ({ value, label })),
    formats()[0][0],
    (value) => {
      let ran = false;
      void attempt(async () => {
        ran = true;
        try {
          kept = (await changeSettings({ export_format: value as ExportFormat })).export_format;
        } finally {
          // A choice the server did not take is not shown as made.
          format.value = kept;
        }
      }).then(() => {
        // An action the runner dropped (another is on its way) took nothing either.
        if (!ran) format.value = kept;
      });
    },
    { id: "export-format", wide: true },
  );
  setOff(format.field, wording("off-wait"));
  const historyLabel = LABELS.advanced.history;
  const history = settingSwitch(attempt, historyLabel, (s) => s.export_history, (on) => ({ export_history: on }));
  /** The format the server holds. */
  let kept: ExportFormat;
  const read = lineFiller(notice)(getSettings, (settings) => {
    format.value = kept = settings.export_format;
    setOff(format.field, null);
    history.show(settings);
  });
  read();
  const node = group(
    wording("advanced-data"),
    null,
    notice,
    el(
      "div",
      { className: "group" },
      item(
        el("label", { className: "item-label", htmlFor: format.field.id }, LABELS.advanced.format),
        el("span", { className: "meta" }, wording("advanced-format-about")),
        format.node,
      ),
      item(historyLabel, wording("advanced-history-about"), history.toggle),
    ),
  );
  return { node, read };
}

export function advancedView(): View {
  const alone = oneStore();
  const sampling = samplingPart();
  const presets = presetsGroup(() => node, {
    alone,
    stored: () => void sampling.read(false),
  });
  const background = modelsGroup({
    title: wording("advanced-helper"),
    kinds: [["background", wording("advanced-the-helper")]],
  });
  const plain = plainGroup();
  const fairCopy = fairCopyGroup();
  const described = describeLines();
  // The group "Library": the lines of the cards the background model describes (the owner, 2026-10-15).
  const library = group(wording("advanced-library"), null, el("div", { className: "group" }, ...described.lines, ...interviewLine()));
  const tools = toolsGroup(() => node, "ai");
  const data = dataGroup();
  const own = ownCssGroup(() => node);
  // A page under the settings, as the Trash is.
  const node = el(
    "section",
    { className: "main main-form" },
    el(
      "header",
      { className: "pbar" },
      crumbs([wording("page-settings"), "#/settings"], wording("page-advanced")),
    ),
    el("div", { className: "page-col mt-12" }, background.node, plain.node, fairCopy.node, library, tools.node, data.node, sampling.node, presets.node, own.node),
  );
  // The presets are read after the values, as which is in use goes by them.
  const reread = (typed = true) => void sampling.read(typed).then(presets.read);
  reread(false);
  /** Every line that shows a setting reads it anew. */
  const settled = () => {
    plain.read();
    fairCopy.read();
    tools.read();
    data.read();
    described.readSwitch();
    own.read();
  };
  return {
    node: node,
    left: () => {
      plain.left();
      tools.left();
      own.left();
    },
    onEvent(event: ServerEvent) {
      if (event.type === "presets") void presets.read();
      if (event.type === "provider") {
        reread();
        background.read();
        fairCopy.readModels();
      }
      if (event.type === "descriptions") described.read();
      if (event.type === "settings") settled();
    },
    onConnected: () => {
      reread();
      background.read();
      fairCopy.readModels();
      described.read();
      settled();
    },
  };
}
