// Settings' last section "Experimental" (docs/nodes-spec.md, section 13): not in the page until five clicks on
// About Cardwave's version line made it appear (`experimental.appeared`, the account's, for good), then one switch,
// "Story director", off at first. While it is off nothing of the story director shows or runs. Until it has appeared
// the section is not in the page at all, not even hidden, so nothing reading the page finds it; nor is it among the
// labels Search Cardwave finds (`web/src/setting-labels.ts`; find.test.ts holds it).
import { wording } from "../language/language";
import { getSettings } from "../api/client";
import { el, group, item, noticeBox, oneAtATime } from "../dom";
import { lineFiller, settingSwitch } from "./setting-lines";

/** The section, put last in `column` once the account's settings say it has appeared; `read` reads them anew. */
export function experimentalGroup(column: HTMLElement): { read(): void } {
  const notice = noticeBox();
  const label = wording("settings-story-director");
  const director = settingSwitch(oneAtATime(notice), label, (s) => s.experimental.nodes, (on) => ({ experimental: { nodes: on } }));
  const node = group(wording("settings-experimental"), null, notice, el("div", { className: "group" }, item(label, wording("settings-story-director-about"), director.toggle)));
  const read = lineFiller(notice)(getSettings, (settings) => {
    if (!settings.experimental.appeared) node.remove();
    else if (node.parentNode !== column) column.append(node);
    director.show(settings);
  });
  read();
  return { read };
}
