// The banner over a chat whose character's card is in another language than the AI writes in (docs/design.md,
// Chat, "A character in another language"): "This character is in [language]. Translate the card?" with Translate
// and Not now, as the server offers it (`translationOffer`), and only where a model is set. Translate runs the card
// page's translation (../card/translate-texts.ts), its lorebook too, and keeps it without the review; meanwhile the
// banner tells how far it is, with Stop, and the whole chat waits (`act`, `s.translating`, drawn from the start).
// The server greets the card's chats anew; this chat is read again. Not now declines it for good.
// Traps: Stop, a failure (the chat's red line) or leaving the chat (`stop`) keeps the card as it was and shows the
// offer again, at any point until the translation is sent to be kept (`halt`, made before the card is read);
// Translate again asks only for the texts not yet translated, while the card is unchanged (`last`). The offer is
// read again on the chat's or its card's event (another window translated or declined it), and a reading sent
// before a decline or a keep is not taken (`readings`), nor is any while a translation runs. The offer goes once the user has written in the chat.
import { cardLorebooks, declineTranslation, getCardEdit, getChat, getProvider, keepTranslation, listLanguages, translationOffer } from "../api/client";
import type { Language } from "../api/generated/Language";
import type { ServerEvent } from "../api/generated/ServerEvent";
import type { TranslationOffer } from "../api/generated/TranslationOffer";
import { ownLore } from "../card/lore-own";
import { kept, progress, startOrResume, translateAll, type Run, type Stopped } from "../card/translate-texts";
import { el, newest } from "../dom";
import { languageName, wording } from "../language/language";
import { act, failed, type Screen } from "./screen";

export interface Offer {
  node: HTMLElement;
  /** Asks the server whether the chat offers a translation. */
  read(): Promise<void>;
  draw(): void;
  /** Stops a translation on its way: the chat is left. */
  stop(): void;
  /** Reads the offer again where another window may have translated or declined it. */
  onEvent(event: ServerEvent): void;
}

export function translateOffer(s: Screen): Offer {
  const node = el("div", { className: "banner chat-wrap translate-offer", role: "status", hidden: true });
  let offer: TranslationOffer | null = null;
  let into: Language | null = null;
  let from: Language | null = null;
  let run: Run | null = null;
  /** Stops the translation on its way, from before its run is made; the run's own `stop`. */
  let halt: AbortController | null = null;
  const readings = newest();
  /** The app's languages and whether a model is set, each asked once; again after a failed asking, and the model, once it was found set, until the provider's event. */
  let languages: Promise<Language[]> | null = null;
  let model: Promise<boolean> | null = null;
  const stop = () => halt?.abort();
  /** The run that stopped, and the card's version it was of. */
  let last: Stopped | null = null;
  const draw = () => {
    const written = !!s.view?.messages.some((message) => message.role === "user");
    node.hidden = !offer || !into || !from || s.unset || !!s.view?.chat.trashed || (written && !run);
    if (node.hidden || !offer || !into || !from) return node.replaceChildren();
    const name = languageName(into.code, into.name, true);
    const button = (words: string, onclick: () => void, kind = "btn-secondary") => el("button", { type: "button", className: `btn ${kind}`, onclick }, words);
    if (run) node.replaceChildren(el("span", null, wording("card-languages-translating-into", { name, doing: progress(run) })), button(wording("gen-stop"), stop));
    else node.replaceChildren(el("span", null, wording("chat-translate-offer", { name: languageName(from.code, from.name, true) })), button(wording("card-languages-translate"), () => void translate()), button(wording("interview-persona-not-now"), () => void notNow(), "btn-quiet"));
  };
  const translate = () =>
    act(s, async () => {
      const card = offer?.card_id;
      if (card === undefined || !into) return;
      const language = into;
      const mine = (halt = new AbortController());
      s.translating = true;
      s.render();
      try {
        const [edit, lorebooks] = await Promise.all([getCardEdit(card), cardLorebooks(card)]);
        if (mine.signal.aborted) return;
        const lorebook = ownLore(lorebooks).length > 0;
        const now = startOrResume(language, edit, lorebook, edit.version, last, mine);
        run = now;
        last = { run: now, version: edit.version };
        draw();
        await translateAll(card, now, draw);
        // Stopped as the last text came: not kept. Once sent, the card is translated, and the chat shows that.
        if (mine.signal.aborted) return;
        await keepTranslation(card, kept(now, edit.version));
        offer = null;
        readings.take();
        last = null;
        // The card is translated: a chat not read now is read on the server's greeting (the chat's event), no failure of the translation.
        s.view = await getChat(s.chatId).catch(() => s.view);
      } catch (error) {
        if (!mine.signal.aborted) failed(s, error);
      } finally {
        run = null;
        halt = null;
        s.translating = false;
      }
    });
  const notNow = () =>
    act(s, async () => {
      if (!offer) return;
      await declineTranslation(offer.card_id);
      offer = null;
      readings.take();
    });
  return {
    node,
    read: async () => {
      // While the card is translated the banner tells how far it is: no reading, which may find no offer, takes it away.
      if (halt) return;
      const mine = readings.ask();
      const asks = (languages ??= listLanguages());
      // Only "a model is set" is kept: the page's own change of the model sends it no event.
      const sets = (model ??= getProvider().then((provider) => !!provider));
      void sets.then((set) => set || (model = null), () => {});
      const [now, set, known] = await Promise.all([translationOffer(s.chatId), sets, asks]).catch(() => {
        // A failed asking is made again by the next reading.
        languages = model = null;
        return [null, false, []] as const;
      });
      // Translate may have begun while the reading was on its way.
      if (halt || !readings.take(mine)) return;
      offer = set ? now : null;
      // A code the app does not list is named by itself.
      const named = (code: string): Language => known.find((one) => one.code === code) ?? { code, name: code };
      into = now && named(now.into);
      from = now && named(now.from);
      draw();
    },
    draw,
    stop,
    onEvent(event) {
      if (event.type === "provider") {
        model = null;
        void this.read();
      } else if ((event.type === "chat" && event.id === s.chatId) || (event.type === "card" && event.id === offer?.card_id)) void this.read();
    },
  };
}
