// Account settings, at `#/settings`, what is often changed (the split into basic and advanced, milestone 70):
// the groups Appearance (theme and chat layout, this browser's own; "Show pictures from other websites", the server's; in the
// desktop app the companion and, once one exists, its figure and size, companion-app.ts), Language (the app's, the AI's), Models (the line to
// Providers, Chat, Images, Voice, Search and Dictation; ../models/models-group.ts), Tools (Web alone; the rest on Advanced, tools.ts), Data (Backup and
// Restore, backup.ts; the folder of cards, card-folder.ts) and the last box: "Advanced" (advanced.ts, which holds the rest), in the desktop app
// "Notifications" (notify-line.ts), "Check for updates" and "Check automatically" (update.ts), "Run setup again" (first run, `#/setup`) and "About Cardwave" (about.ts); after it "Experimental", not in the page until asked for
// (../settings/experimental.ts). Its bar has the account's tabs.
//
// Another account than this computer's has no Backup, no Restore and no folder of cards in Data, as they are the
// database's and this computer's. A line of a
// group is `item` of dom.ts. Traps: `getProvider` of api/client.ts answers after a store that is on its way, so
// this page and "Advanced" each show what the other stored. A store made in another window (the event
// `provider`), and the server heard again after a drop, have Models and its line to Providers read anew; so do the settings changed in
// another window (the event `settings`) every line that shows one.
import { wording } from "../language/language";
import { getLock, getSettings, getStatus } from "../api/client";
import type { EntryView } from "../api/generated/EntryView";
import type { ProvidersView } from "../api/generated/ProvidersView";
import { backupLine } from "../settings/backup";
import { cardFolderLines } from "../settings/card-folder";
import type { ServerEvent } from "../api/generated/ServerEvent";
import { aboutChoice, el, group, item, link, noticeBox, oneAtATime, segmented, selectField, switchBox, type View } from "../dom";
import { setTabsOn, tabsOn } from "../shell/tabs";
import { modelsGroup } from "../models/models-group";
import { lineFiller, settingSwitch } from "../settings/setting-lines";
import { experimentalGroup } from "../settings/experimental";
import { account } from "../account";
import { accountTabs } from "../shell/account-tabs";
import { dictationLine } from "../voice/dictation-setup";
import { searchLine } from "../models/search-setup";
import { companionLine, figureLine, sizeLine } from "../library/companion-app";
import { languageLine } from "../models/language-line";
import { providerName } from "../models/kinds";
import { appLanguageLine } from "../settings/app-language";
import { toolsGroup } from "../settings/tools";
import { updateLines } from "../settings/update";
import { notifyLine } from "../settings/notify-line";
import { voiceLine } from "../voice/voice-setup";
import { chatLayouts, chatLayout, LOOK, messagePictures, setChatLayout, setMessagePictures, setTheme, theme, themes, type Theme } from "../theme";
import { LABELS } from "../setting-labels";
import { comma } from "../format";

/**
 * The group "Appearance": the theme, which is the system's until light or dark is picked, and how a chat draws
 * its messages, as bubbles until plain is picked, and the pictures beside its names, on until switched off, all
 * this browser's own; and "Show pictures from other websites", the
 * server's, off until switched on (the owner, 2026-10-21; narration.ts).
 */
function appearanceGroup(): { node: HTMLElement; read(): void; left(): void } {
  // Theme and Chat layout show what was chosen, also in the title bar's view menu, until the page is left; a
  // choice pressed here marks itself, and redrawing then would drop the pressed pill's focus. The theme is a select
  // field, its eight choices too many for pills (Claude, 2026-11-06), which keeps its own focus.
  const themeField = selectField(themes().map(([value, label]) => ({ value, label })), theme(), (to) => setTheme(to as Theme), { ariaLabel: LABELS.settings.theme });
  const layouts = () => segmented(LABELS.settings.chatLayout, chatLayouts(), chatLayout(), setChatLayout);
  let layoutNode = layouts();
  const themeAbout = el("span", { className: "meta" });
  const sayTheme = () => (themeAbout.textContent = aboutChoice(theme() !== "system", wording("settings-theme-about")));
  sayTheme();
  const watching = new AbortController();
  document.addEventListener(LOOK, () => {
    themeField.value = theme();
    sayTheme();
    if (layoutNode.contains(document.activeElement)) return;
    layoutNode.replaceWith((layoutNode = layouts()));
  }, { signal: watching.signal });
  const figure = figureLine();
  const size = figure && sizeLine(figure.notice);
  // The companion's figure and size are hidden until a companion exists (Claude, 2026-11-15).
  for (const line of [figure?.node, size?.node]) if (line) line.hidden = true;
  const companion = companionLine((exists) => [figure?.node, size?.node].forEach((line) => line && (line.hidden = !exists)));
  const notice = noticeBox();
  const web = settingSwitch(oneAtATime(notice), LABELS.settings.webPictures, (s) => s.web_pictures, (on) => ({ web_pictures: on }));
  const readWeb = lineFiller(notice)(getSettings, web.show);
  // The tabs, this browser's own, on at first (the owner, 2026-11-15); the switch shows them at once.
  const tabs = switchBox({ checked: tabsOn(), ariaLabel: LABELS.settings.tabs });
  tabs.onchange = () => setTabsOn(tabs.checked);
  // The pictures beside each message's name, this browser's own, on at first (the owner, 2026-11-17).
  const pictures = switchBox({ checked: messagePictures(), ariaLabel: LABELS.settings.msgPictures });
  pictures.onchange = () => setMessagePictures(pictures.checked);
  const node = group(
    wording("settings-appearance"),
    null,
    notice,
    figure?.notice ?? null,
    el(
      "div",
      { className: "group" },
      item(LABELS.settings.theme, themeAbout, themeField.node),
      item(LABELS.settings.chatLayout, wording("settings-layout-about"), layoutNode),
      item(LABELS.settings.msgPictures, wording("settings-msg-pictures-about"), pictures),
      item(LABELS.settings.webPictures, wording("settings-web-pictures-about"), web.toggle),
      item(LABELS.settings.tabs, wording("settings-tabs-about"), tabs),
      companion?.node ?? null,
      figure?.node ?? null,
      size?.node ?? null,
    ),
  );
  const read = () => {
    companion?.read();
    figure?.read();
    size?.read();
    readWeb();
  };
  read();
  return { node, read, left: () => watching.abort() };
}

/**
 * The group "Language": the language of the app (app-language.ts), then the language the AI writes in, which follows
 * it until changed. A chat uses a card in it where the card has it, and its replies are asked in it (chats/inputs.rs).
 */
function languageGroup(): { node: HTMLElement; read(): void } {
  const app = appLanguageLine();
  const line = languageLine();
  const node = group(wording("settings-language"), null, app.notice, line.notice, el("div", { className: "group" }, app.node, line.node));
  return { node, read: line.read };
}

/**
 * The group "Data": Backup and Restore (backup.ts), then the folder of cards (card-folder.ts); what Export writes is
 * Settings › Advanced's. The Trash is the rail's alone (Claude, 2026-11-15).
 */
function dataGroup(home: () => HTMLElement): { node: HTMLElement; read(): void } {
  const notice = noticeBox();
  const backup = backupLine(home);
  const cards = cardFolderLines(home, oneAtATime(notice));
  // The database's backup is this computer's account's. The password is Profile's alone (the owner, 2026-10-15).
  for (const line of backup.nodes) line.hidden = true;
  void account().then(({ local }) => backup.nodes.forEach((line) => (line.hidden = !local)), () => {});
  const fill = lineFiller(notice);
  fill(getLock, ({ password: on }) => backup.show(on))();
  const read = fill(getSettings, cards.show);
  read();
  const node = group(
    wording("settings-data"),
    null,
    notice,
    el(
      "div",
      { className: "group" },
      ...backup.nodes,
      ...cards.nodes,
    ),
  );
  return { node, read };
}

/**
 * The last box: a line that is a link to the page "Advanced", which names what that page has; one to the page
 * "About Cardwave", with the version; between them, in the desktop app "Notifications" (notify-line.ts) with Windows' setting
 * under it, "Check for updates" and "Check automatically" (update.ts), and
 * "Run setup again", which opens first run.
 */
function advancedGroup(home: () => HTMLElement): { node: HTMLElement; left(): void } {
  const version = el("span", { className: "meta" });
  void getStatus()
    .then((status) => (version.textContent = wording("settings-version", { version: status.version })))
    .catch(() => (version.textContent = wording("settings-licences")));
  const updates = updateLines(home);
  const notify = notifyLine();
  const node = group(
    null,
    null,
    notify?.notice ?? null,
    updates?.notice ?? null,
    el(
      "div",
      { className: "group" },
      link("#/settings/advanced", LABELS.settings.advanced, wording("settings-advanced-about")),
      notify?.line ?? null,
      notify?.windows ?? null,
      ...(updates?.lines ?? []),
      link("#/setup", LABELS.settings.setup, wording("settings-setup-about")),
      link("#/settings/about", LABELS.settings.about, version),
    ),
  );
  return { node, left: () => notify?.left() };
}

/** Providers' grey line: "Set up: [their names]", this computer's as "this computer"; without one, what the page is for. */
export function providersSaid(providers: EntryView[]): string {
  if (!providers.length) return wording("settings-providers-about");
  const names = providers.map((provider) => (provider.folder !== null ? wording("settings-this-computer") : providerName(provider.name)));
  return wording("settings-providers-named", { names: names.join(comma()) });
}

/** The line to Providers, told each list Models reads; until then, and where none is read, it says what the page is for. */
function providersLine(): { node: HTMLElement; say(list: ProvidersView): void } {
  const says = el("span", { className: "meta" }, providersSaid([]));
  const node = link("#/settings/providers", LABELS.settings.providers, says);
  return { node, say: (list) => (says.textContent = providersSaid(list.providers)) };
}

export function settingsView(): View {
  const node = el("section", { className: "main" });
  const voice = voiceLine(() => node);
  const search = searchLine(() => node);
  const dictation = dictationLine(() => node);
  const providers = providersLine();
  const models = modelsGroup({
    title: wording("settings-models"),
    lead: [providers.node],
    onList: providers.say,
    kinds: [
      ["chat", wording("settings-the-chat-model")],
      ["images", wording("settings-the-image-model")],
    ],
    more: [
      { ...voice, kind: "voice" },
      { ...search, kind: "search" },
    ],
    foot: [dictation.node],
  });
  const tools = toolsGroup(() => node, "web");
  const [appearance, language, data] = [appearanceGroup(), languageGroup(), dataGroup(() => node)];
  const tabs = accountTabs("#/settings");
  const advanced = advancedGroup(() => node);
  const column = el("div", { className: "page-col" }, appearance.node, language.node, models.node, tools.node, data.node, advanced.node);
  node.append(tabs.node, column);
  const experimental = experimentalGroup(column);
  /** Every line that shows a setting reads it anew. */
  const settled = () => {
    for (const group of [appearance, language, tools, voice, data, experimental]) group.read();
  };
  return {
    node: node,
    // What was stored in another window, and what may have been stored while the server was not heard.
    onEvent: (event: ServerEvent) => {
      if (event.type === "provider") models.read();
      if (event.type === "search") search.read();
      if (event.type === "dictation") dictation.read();
      if (event.type === "voice") voice.read();
      if (event.type === "settings") settled();
    },
    onConnected: () => {
      settled();
      models.read();
      search.read();
      dictation.read();
    },
    left: () => {
      tabs.left();
      appearance.left();
      advanced.left();
    },
  };
}
