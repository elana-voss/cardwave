## card-block (card/card-block.ts)

card-block-text = { $madeBy } · { $under }

## coding (chat/coding.ts)

coding-the-team = Das KI-Team
coding-open-task = Coding-Aufgabe öffnen
coding-undo-all = Alles rückgängig machen
coding-put-the-folder-back = Den Ordner wieder so herstellen, wie er vor der Aufgabe war?
coding-add-an-export-of = Füge einen Export der Chats als Markdown hinzu, mit einem Test.
coding-c-users-you-projects =
    { $system ->
        [linux] /home/du/Projekte/app
       *[other] C:\Users\du\Projekte\app
    }
coding-start-a-coding-task = Programmieraufgabe starten
coding-start = Starten
coding-goal = Ziel
coding-a-checkpoint-is-kept = Cardwave behält vor jedem Schritt eine Kopie des Ordners, damit sich jeder Schritt rückgängig machen lässt.

## composer (chat/composer.ts)

composer-whoever-is-named-replies = Wer genannt wird, antwortet
composer-the-character-named-in = Der Charakter, der in den neuesten Nachrichten genannt wird, antwortet; wird keiner genannt, einer der anderen per Zufall.
composer-each-replies-in-turn = Alle antworten der Reihe nach
composer-the-characters-reply-one = Die Charaktere antworten nacheinander, in der Reihenfolge der Seitenleiste.
composer-a-random-one-replies = Ein zufälliger antwortet
composer-one-of-the-characters = Einer der Charaktere antwortet per Zufall, nicht der, der zuletzt gesprochen hat.
composer-keep-replying-by-themselves = Charaktere reden von selbst weiter
composer-write-for-me = Für mich schreiben
composer-uses-what-you-typed = Die KI schreibt deine Nachricht; was du getippt hast, lenkt sie und wird nicht gesendet.
composer-improve = Meine Nachricht verbessern
composer-rewrites-what-you-typed = Schreibt um, was du getippt hast
composer-attach-picture-or-document = Bild oder Dokument anhängen
composer-ai-draws-a-picture = Die KI malt ein Bild für den Chat; was du getippt hast, lenkt sie
composer-joins-this-chat = Ein weiterer Charakter tritt diesem Chat bei
composer-add-or-write = Anhängen oder die KI schreiben lassen
composer-message = Nachricht
composer-send = Senden
composer-writing-your-message = Deine Nachricht wird geschrieben…
composer-who-replies = Wer antwortet: { $says }
composer-writes-every-reply = { $name } schreibt jede Antwort.
composer-who-replies-group = Wer antwortet
composer-joined-the-chat = { $name } ist dem Chat beigetreten.
composer-message-improved = Nachricht verbessert.
composer-message-written-for-you = Nachricht für dich geschrieben.
composer-message-2 = Nachricht an { $whom }
composer-replies = { $name } antwortet
composer-remove-the-quote = Zitat entfernen
composer-write-a-message-to-go = Schreib eine Nachricht zum Zitat

## dictate (chat/dictate.ts)

dictate-dictate = Diktieren
mic-none = Es wurde kein Mikrofon gefunden: Schließe eines an und versuch es noch einmal.
mic-not-allowed-desktop = Cardwave darf das Mikrofon nicht benutzen: Erlaube es in den Datenschutzeinstellungen deines Computers unter Mikrofon.
mic-not-allowed-browser = Diese Seite darf das Mikrofon nicht benutzen: Erlaube es in den Einstellungen des Browsers für diese Website.
mic-not-started = Das Mikrofon ließ sich nicht starten: Schließe andere Programme, die es benutzen, und versuch es noch einmal.
mic-not-offered = Unter dieser Adresse bietet der Browser kein Mikrofon an: Nimm eines am Computer, auf dem Cardwave läuft.
dictate-dictation-failed = Diktieren fehlgeschlagen: { $reason }. Versuch es noch einmal.
dictate-writing-what-was-said = Das Gesagte wird aufgeschrieben…
dictate-nothing-was-heard = Es war nichts zu hören.
dictate-stop-dictating = Diktat beenden

## header (chat/header.ts)

header-chat-title = Titel des Chats
header-the-title-was-not = Der Titel wurde nicht gespeichert: { $reason }. Versuch es noch einmal.
header-automatic = Automatisch
header-automatic-sub = Wählt anhand dessen, was du schreibst, einen der Modi unten
header-new-chat-with-these = Neuer Chat mit diesen Charakteren
header-new-chat-with = Neuer Chat mit { $name }
header-add-to-favourites = Zu Favoriten hinzufügen
header-remove-from-favourites = Aus Favoriten entfernen
header-chat-options = Chat-Optionen
header-with = mit { $join }

## messages (chat/messages.ts)

messages-ai = KI
messages-you-2 = Du
messages-writing = Schreibt…
messages-message-and-the-after = Die Nachricht und die { $after } danach gelöscht.
messages-message-deleted = Nachricht gelöscht.
messages-branch-from-here = Ab hier anders weiter
messages-edit-message = Nachricht bearbeiten
messages-quote = Zitieren
messages-stop-reading = Vorlesen beenden
messages-read-aloud = Vorlesen
messages-message-options = Optionen der Nachricht
messages-previous-version = Vorige Fassung
messages-next-version = Nächste Fassung
messages-write-again = Neu schreiben
messages-continue-reply = Diese Antwort fortsetzen
messages-version-of = Version { $at } von { $count }
messages-delete-versions = Löschen, mit allen Versionen ({ $count })
messages-delete-version = Diese Version löschen
messages-continue-uses-what-you = Diese Antwort fortsetzen · die Worte im Feld lenken sie
messages-generate-reply = Antwort erzeugen

## narration (narration.ts)

narration-show-pictures-from-the = Bilder aus dem Web zeigen
narration-a-picture-from-another = Ein Bild von einer anderen Website ist ausgeblendet: Es zu laden verrät dieser Website, dass der Chat geöffnet wurde.
narration-you-can-change-this = Das kannst du jederzeit unter Einstellungen › Darstellung ändern.

## panel (chat/panel.ts)

panel-in-trash = { " " }(im Papierkorb)
panel-remove-from-this-chat = Aus diesem Chat entfernen
panel-chat-details = Details des Chats
panel-in-trash-locked = Im Papierkorb: Stell den Chat wieder her, um ihn zu ändern.
nodes-part = Story-Regie
nodes-dial = Stärke
nodes-dial-off = Aus
nodes-dial-gentle = Sanft
nodes-dial-balanced = Ausgewogen
nodes-dial-bold = Kühn
nodes-dial-total-chaos = Totales Chaos
nodes-rhythm = Wie oft sie läuft
nodes-rhythm-every1 = Bei jeder Antwort
nodes-rhythm-every2 = Bei jeder 2. Antwort
nodes-rhythm-every3 = Bei jeder 3. Antwort
nodes-rhythm-every5 = Bei jeder 5. Antwort
nodes-show = Zeigen, was sie tut
nodes-none = Noch kein Stand der Story-Regie: Die nächste Antwort legt ihn an.
nodes-turn = Zug { $turn }
nodes-goal = Ziel: { $goal }
nodes-phase = Phase: { $phase }
nodes-scene = Szene: { $place }, { $time }; anwesend: { $present }
nodes-characters = Figuren
nodes-pool = Vorrat
nodes-node = { $kind } · Chance { $chance } · Wartezeit { $wait } · Dauer { $lifetime } · still bis { $quiet }
nodes-holds = gilt jetzt
nodes-holds-not = gilt nicht
nodes-record = Dieser Zug
nodes-roll = Wurf bei Wahrscheinlichkeit { $likelihood } (Rate { $rate }, Druck { $pressure }): { $won ->
    [yes] gewonnen
    [no] verloren
   *[other] { $won }
}
nodes-roll-second = Zweiter Wurf bei Wahrscheinlichkeit { $likelihood }: { $won ->
    [yes] gewonnen
    [no] verloren
   *[other] { $won }
}
nodes-ready = Bereit: { $nodes }
nodes-ready-none = Bereit: keiner
nodes-drawn = Gezogen: { $node }
nodes-drawn-none = Gezogen: keiner
nodes-fired = Ausgelöst: { $nodes }
nodes-effects = { $node } änderte: { $changes }
nodes-effects-none = { $node } änderte nichts
nodes-effect-know = weiß { $topic }: { $value } (sicher { $sure })
nodes-effect-flag = Flag { $name }: { $value }
nodes-effect-event = Ereignisprotokoll: { $line }
nodes-effect-goal = Ziel: { $goal }
nodes-effect-phase = Phase: { $phase }
nodes-effect-scene = die Szene wechselt
nodes-phase-ended = Die Phase endete
nodes-scene-ended = Die Szene wechselte
nodes-follow-ups = Neu im Vorrat: { $nodes }
nodes-pushed-out = Verdrängt: { $nodes }
nodes-not-applied = Nicht übernommen: { $changes }
nodes-dropped-no-character = { $character } ist nicht im Chat
nodes-dropped-locked = { $emotion } ist gesperrt
nodes-dropped-flags-full = Flag { $name }: kein Platz für ein neues Flag
nodes-block = Der Block wie gesendet
nodes-block-none = Keiner wurde gesendet
nodes-answer = Die Antwort der Regie
nodes-not-due = In diesem Zug nicht an der Reihe
nodes-setup-run = Der Einrichtungslauf
nodes-outcome = { $outcome ->
    [ran] Es lief
    [failed] Fehlgeschlagen: der Aufruf schlug fehl
    [timed_out] Fehlgeschlagen: Zeit überschritten
    [unreadable] Fehlgeschlagen: die Antwort war nicht lesbar
    [cut] Fehlgeschlagen: die Antwort wurde abgeschnitten
    [played_again] Erneut abgespielt: die behaltene Antwort
   *[other] { $outcome }
}
nodes-unread = Warum sie nicht lesbar war: { $why ->
    [no_object] sie enthält kein JSON-Objekt
    [not_json] ihr Objekt ist kein gültiges JSON
   *[other] { $why }
}
nodes-verdict = { $verdict ->
    [mended] ausgebessert
    [refused] abgelehnt
    [dropped] verworfen
    [cut] gekürzt
   *[other] { $verdict }
}
nodes-why = { $code ->
    [not_a_part] keine Antwort hat diesen Teil
    [not_a_list] keine Liste
    [not_a_text] kein Text
    [not_true_or_false] weder wahr noch falsch
    [not_an_object] kein Objekt
    [unreadable] seine Form war nicht lesbar
    [not_a_phase] keine Phase
    [not_a_time_of_day] keine Tageszeit
    [not_in_pool] kein Knoten des Vorrats heißt so
    [no_text] er hat keinen Text
    [condition_not_a_text] seine Bedingung ist kein Text
    [not_a_value] kein Wert, den ein Knoten ändern kann
    [not_a_flag] kein Flag des Chats oder einer Figur
    [unknown_name] er nennt etwas, das keine Bedingung lesen kann
    [no_character] er nennt eine Figur, die nicht im Chat ist
    [bad_name] ein Name zu lang oder mit anderen Zeichen als Buchstaben, Ziffern und Unterstrichen
    [condition_unreadable] seine Bedingung war nicht lesbar
    [usual_taken] nicht lesbar: der übliche Wert genommen
    [limited] auf die nächste Grenze gesetzt oder durch eine Regel angehoben
    [unknown_word] ein Wort, das nicht dazugehört: der übliche Wert genommen
    [name_missing_or_taken] sein Name fehlte oder war vergeben: einer wurde gegeben
    [scene_change_at_gentle] ein Szenenwechsel, bei { nodes-dial-gentle } weggelassen
    [over_follow_ups] über den meisten Folgeknoten, die ein Knoten trägt
    [follow_up_of_follow_up] ein Folgeknoten unterhalb des Folgeknotens eines Folgeknotens
    [wrong_type] eine Wirkung vom falschen Typ
   *[other] { $code }
}
nodes-left = { $why ->
    [over_count] über der geltenden Zahl an Knoten
    [over_drop] über den meisten zu entfernenden Namen
    [not_asked] von diesem Lauf nicht gefragt
    [quoted] er enthielt ein Anführungszeichen
    [line_too_soon] in einem der zwei Züge davor wurde eine Zeile gezeigt
    [repeated] ein zu entfernender Name, erneut genannt
   *[other] { $why }
}
nodes-no-answer = Keine gespeichert
nodes-start-over = Neu beginnen
nodes-start-over-ask = Den Stand der Story-Regie in jedem Zweig dieses Chats löschen? Das lässt sich nicht rückgängig machen.
panel-as-an-assistant = Persönlichkeit als Assistent
panel-kept-with-the-character = Beim Charakter gespeichert, für jeden Chat mit diesem Charakter.
panel-memory = Erinnerung
panel-move-up = Nach oben
panel-move-down = Nach unten
panel-in-speaking-order = In der Reihenfolge, in der sie sprechen
panel-options-for = Optionen für { $name }
panel-user = { card-user-stand-in }
panel-new-persona = Neue Persona…
panel-not-used-this-model = Nicht genutzt: Dieses Modell bestimmt die Länge seiner Antwort selbst
panel-not-used-while-a = Nicht genutzt, solange die KI Werkzeuge verwendet
panel-very-short = Sehr kurz
panel-short = Kurz
panel-medium = Mittel
panel-long = Lang
panel-very-long = Sehr lang
panel-pause-between-replies = Pause zwischen Antworten
panel-seconds-when-they-reply = In Sekunden; nur solange die Charaktere von selbst reden
panel-replies-in-a-row = Antworten am Stück
panel-by-themselves-then-they = Von selbst, dann hören sie auf
panel-reply-length = Länge der Antworten
panel-small-tools-then-kept = Die KI darf sich kleine Programme schreiben, um etwas nachzuschlagen oder auszurechnen; sie bleiben in jedem Chat nutzbar
panel-the-characters-bring-none = Die Charaktere bringen kein Lorebook mit.
panel-restore = Wiederherstellen
panel-put-back-2 = { $name } zurücklegen
panel-left-out = In diesem Chat nicht genutzt
panel-in-trash-2 = Im Papierkorb
panel-used-in-last-reply = In der letzten Antwort verwendet
panel-used-in-this-reply = In dieser Antwort verwendet
panel-memorized-from-last-reply = Aus der letzten Antwort gemerkt
panel-memorized-from-this-reply = Aus dieser Antwort gemerkt
panel-tools-used = Verwendete Werkzeuge
panel-lorebook-entries = Lorebook-Einträge
panel-memories = Erinnerungen
panel-group-count = { $name } · { $count }
panel-show-all = Alle zeigen
panel-show-fewer = Weniger zeigen
panel-call-not-allowed = nicht erlaubt
panel-call-failed = fehlgeschlagen
panel-call-stopped = gestoppt
panel-tool-dice = Würfel
panel-tool-names = Name für eine neue Figur
panel-tool-web-search = Websuche
panel-tool-read-web-page = Webseite
panel-tool-list-files = Dateien auflisten
panel-tool-read-file = Datei lesen
panel-tool-write-file = Datei schreiben
panel-tool-run-command = Befehl ausführen
panel-tool-coding-task = Programmieraufgabe
panel-tool-make-picture = Bild erstellen
panel-tool-make-tool = Werkzeug erstellen
panel-tool-cardwave = Cardwave
panel-tool-cardwave-help = Cardwave-Hilfe
panel-this-character-has-no = Dieser Charakter hat kein Bild.
panel-show-portrait = Bild des Charakters zeigen
panel-add-lorebook-to-chat = Ein Lorebook zu diesem Chat hinzufügen
panel-portrait-beside = Neben dem Chat
panel-remove-from-this-chat-2 = { $name } aus diesem Chat entfernen
panel-remove-lorebook-from-this = Lorebook { $name } aus diesem Chat entfernen

## pictures (chat/pictures.ts)

pictures-open-the-picture = Das Bild öffnen
pictures-change-prompt = Beschreibung bearbeiten
pictures-save-picture = Bild speichern
pictures-picture-options = Optionen des Bildes
pictures-prompt = Beschreibung
pictures-make-again = Neu erstellen

## split (chat/split.ts)

split-open-card-page = Charakterseite öffnen
split-hide-card-editor = Charakterseite ausblenden
split-card-editor = Charakterseite
split-changes-are-used-from = Änderungen gelten ab der nächsten Antwort
split-this-card-is-in = Dieser Charakter ist im Papierkorb.

## stats (chat/stats.ts)

stats-chat-history = Frühere Nachrichten
stats-story-director = Story-Regie
stats-reply-statistics = Über diese Antwort
stats-context-used = Wie viel von dem, was die KI lesen kann, belegt ist
stats-sent-to-the-ai = An die KI gesendet · { $count } Tokens
stats-in-all = { $seconds } insgesamt
stats-to-the-first-word = { $seconds } bis zum ersten Wort · { $all }

## talk (chat/talk.ts)

talk-the-characters-stopped-after = Die Charaktere haben nach { $asked } Antworten aufgehört.
talk-go-on = Weiter

## title (chat-title.ts)

title-new-chat = Neuer Chat

## chat (companion/chat.ts)

chat-open-in-cardwave = In Cardwave öffnen
chat-compact-chat = Mit deiner Begleitung chatten
chat-read-replies-aloud = Antworten vorlesen
chat-reading-start = Frühere Nachrichten werden nicht mehr an die KI gesendet
chat-no-voice = Keine Stimme eingerichtet: wähle eine unter Einstellungen › Stimmen
chat-the-card-has-no = Diese Karte hat keinen Charakter zum Chatten. Wähle mit „Charakter wechseln“ einen anderen.
chat-message = Nachricht an { $name }

## main (companion/main.ts)

main-open-chat = Chat öffnen
main-figure-hint = Doppelklick zum Chatten, Rechtsklick für mehr
main-walk-around = Herumlaufen
main-sit-still = Stillsitzen
main-change-character = Charakter wechseln
main-hide-until-tomorrow = Bis morgen ausblenden
main-quit-companion = Begleitung schließen

## dialogs (dialogs.ts)

dialogs-folder-on-this-computer = Ordner auf diesem Computer

## dom (dom.ts)

dom-text = { $name }: { $reason }
dom-keep-all = Alle Änderungen behalten
dom-chosen-by-you = Von dir gewählt
dom-address-copied = Adresse kopiert.
dom-the-browser-did-not = Kopieren war hier nicht erlaubt; markiere den Text und drücke Strg+C

## edit-form (edit-form.ts)

edit-form-from-to = Von { $least } bis { $most }
edit-form-a-whole-number-from = Eine ganze Zahl ab { $least }

## load (figures/load.ts)

load-this-figure-has-no = Cardwave kann diese Figur nicht bewegen. Figuren für Mixamo, VRChat, Unity oder Ready Player Me gehen.

## format (format.ts)

format-today = Heute
format-comma = { ", " }
format-day-at = { $day }, { $time }
format-yesterday = Gestern
format-kb = { $kb } KB
format-seconds = { $seconds } s

## downloaded (models/downloaded.ts)

downloaded-set-up = Einrichten
downloaded-text = { $action }: { $toLowerCase }
downloaded-local = Auf diesem Computer

## fit-models (models/fit-models.ts)

fit-models-cancel = { $name } abbrechen
fit-models-download = { $name } herunterladen
fit-models-model-menu-delete = Menü des Modells: { $name } löschen
fit-models-delete-this-model = Dieses Modell von diesem Computer löschen? Das gibt { $size } frei.
fit-models-gb-of-memory = { $round } GB Arbeitsspeicher · { $folder }
fit-models-downloading = { $fits } · wird heruntergeladen { $percent } %
fit-models-downloaded = { $fits } · heruntergeladen
fit-models-model-deleted = Modell „{ $name }“ gelöscht.

## images-setup (models/images-setup.ts)

images-setup-image-model = Bildmodell
images-not-set-up = Bilder deiner Charaktere · nicht eingerichtet

## kinds (models/kinds.ts)

kinds-chat-model = Chatmodell
kinds-models-from-all-your = Modelle aller deiner Anbieter, die Text schreiben. Das gewählte schreibt die Chats, egal von welchem Anbieter es kommt.
kinds-models-from-all-your-2 = Modelle aller deiner Anbieter, die Text schreiben. Das gewählte ist das Hilfsmodell, egal von welchem Anbieter es kommt.
kinds-models-from-all-your-edits = Modelle aller deiner Anbieter, die Text schreiben. Das gewählte ist das Lektoratsmodell, egal von welchem Anbieter es kommt.
kinds-images-model = Bildmodell
kinds-models-from-all-your-3 = Modelle aller deiner Anbieter, die Bilder machen. Das gewählte macht die Bilder, egal von welchem Anbieter es kommt.
kinds-search-model = Suchmodell
kinds-models-on-this-computer = Modelle auf diesem Computer und aller deiner Anbieter, die Texte nach ihrer Bedeutung finden. Das gewählte übernimmt die Suche, egal woher es kommt.
kinds-models-on-this-computer-2 = Modelle auf diesem Computer und aller deiner Anbieter, die Nachrichten vorlesen. Das gewählte liest die Nachrichten vor, egal woher es kommt.
kinds-loading-models = Modelle werden geladen…
kinds-couldnt-load-the-models = Die Modelle ließen sich nicht laden.
kinds-search-the-models = Die Modelle durchsuchen
kinds-use-this-model = Dieses Modell verwenden
kinds-model = Modell
kinds-type-unknown = Nicht bekannt, ob es das kann
kinds-this-computer = Ein Programm auf diesem Computer
kinds-asking-the-provider = Der Anbieter wird gefragt…
kinds-own-on-this-computer = { $own } · auf diesem Computer
kinds-none-of-the-kind = Keiner deiner Anbieter hat ein Modell, das das kann.

## language-line (models/language-line.ts, settings/app-language.ts)

language-line-taken-from-this-computer = Wie auf diesem Computer, bis du eine andere wählst
language-line-follows-the-app = Folgt der Sprache der App, bis du sie änderst

## models-group (models/models-group.ts)

models-group-not-configured = Nicht eingerichtet
models-group-no-longer-offered = Dein Anbieter bietet dieses Modell nicht mehr an: Wähle ein anderes.

## provider-form (models/provider-form.ts)

provider-form-a-key-is-saved = Ein Schlüssel ist gespeichert
provider-form-asking-the-provider-for = Der Anbieter wird nach seinen Modellen gefragt…
provider-form-the-provider-lists-no = Der Anbieter führt keine Modelle auf. Gib den Namen des Modells genau so ein, wie ihn die Seite des Anbieters schreibt.
provider-form-no-image-models = Der Anbieter führt kein Modell auf, das Bilder macht. Gib den Namen des Modells genau so ein, wie ihn die Seite des Anbieters schreibt.
provider-form-text = { $action }: { $what }
provider-form-test-passed = { " " }· Test bestanden
provider-form-testing = { " " }· wird getestet…
provider-form-is-saved = ····{ $key_end } ist gespeichert
provider-form-or-type-the-models = { $listedCount }{ $have }. Oder gib den Namen des Modells genau so ein, wie ihn die Seite des Anbieters schreibt.
provider-form-test-failed = Der Test ist fehlgeschlagen: { $failed }. Prüfe den Schlüssel und die Adresse.
provider-form-test-failed-own = Der Test ist fehlgeschlagen: { $failed }. Wähle ein anderes Modell oder lade dieses noch einmal herunter.

## search-setup (models/search-setup.ts)

search-setup-not-downloaded = Nicht heruntergeladen
search-setup-ready = Bereit
search-setup-on-this-computer-download = { $name } · auf diesem Computer · { $bytes } Download
search-setup-the-librarys-search-then = Die Suche der Bibliothek findet Charaktere dann danach, worum es bei ihnen geht, nicht nur nach ihren Wörtern.
search-setup-reading-left = { " " }· wird gelesen, noch { $left }
search-setup-reading-left-2 = Wird gelesen · noch { $left }

## find (shell/find.ts)

find-pages = Seiten
find-messages = Nachrichten
find-page = Seite

## search-panel (shell/search-panel.ts)

search-panel-nothing-found-for = Nichts gefunden für „{ $asked }“.
search-panel-show-all = Alle { $count } zeigen
search-panel-open-in-a-new = In neuem Tab öffnen
search-panel-what = Charaktere, Chats und ihre Nachrichten, Lorebooks, Erinnerungen, Dokumente und Seiten

## advanced (views/advanced.ts)

advanced-sillytavern-v3 = SillyTavern V3
advanced-ccv4 = Character Card V4

## chat (views/chat.ts)

chat-your-next-message-starts = Deine nächste Nachricht geht ab der markierten Nachricht anders weiter.{ " " }
chat-this-chat-is-in = Dieser Chat liegt im Papierkorb. Stell ihn wieder her, um weiterzuschreiben.
chat-hide-side-panel = Seitenleiste ausblenden
chat-show-side-panel = Seitenleiste einblenden
chat-show-card-editor = Charakterseite zeigen
chat-set-up-a-model = Ein Modell einrichten
chat-the-characters-keep-replying = Die Charaktere antworten von selbst weiter: { $asked } von { $talk_replies } Antworten.{ " " }

## chats (views/chats.ts)

chats-last-message = Letzte Nachricht
chats-date-started = Begonnen am
chats-no-chats-yet = Noch keine Chats.
chats-search-chats = Chats durchsuchen
chats-couldnt-load = Deine Chats ließen sich nicht laden.
chats-chat-character-or-card = Chat oder Charakter finden
chats-with = mit { $others }
chats-from = unter Charaktere als { $join }
chats-select = Auswählen
chats-select-chats = Chats auswählen
chats-selected = { $count ->
    [one] 1 ausgewählt
   *[other] { $count } ausgewählt
}
chats-select-all = Alle auswählen
chats-select-none = Keine auswählen
chats-select-first = Erst einen Chat auswählen
chats-done-archived = { $count ->
    [one] 1 Chat archiviert.
   *[other] { $count } Chats archiviert.
}
chats-done-unarchived = { $count ->
    [one] 1 Chat aus dem Archiv geholt.
   *[other] { $count } Chats aus dem Archiv geholt.
}
chats-done-trashed = { $count ->
    [one] 1 Chat in den Papierkorb verschoben.
   *[other] { $count } Chats in den Papierkorb verschoben.
}

## coding-task (views/coding-task.ts)

coding-task-checkpoints = Rückgängig-Punkte
coding-task-put-the-folder-back = Den Ordner auf den Stand „{ $toLowerCase }“ zurücksetzen?
coding-task-none-yet = Noch keine
coding-task-changed-files = Geänderte Dateien
coding-task-text = { " " }· { $stepSays }
coding-task-team-started = { $folder } · Team { $team } · begonnen { $format } ·{ " " }
coding-task-steps = Schritte
coding-task-undone = { $detail } · rückgängig gemacht

## documents (views/documents.ts)

documents-no-documents-yet-a = Noch keine Dokumente. Füge hier eines hinzu oder hänge eines in einem Chat an.
documents-needs-an-owner = Ein Dokument gehört zu einer Figur oder einem Chat. Lege zuerst eines davon an.
documents-what-they-are = Die KI liest diese Dateien, wenn sie antwortet: die eines Charakters in jedem Chat mit diesem Charakter, die eines Chats in diesem Chat.
documents-found-by-meaning-once = Die KI findet die passenden Stellen nach Bedeutung, sobald die Suche eingerichtet ist.
documents-set-up-search = Suche in den Einstellungen einrichten
documents-no-document-found = Kein Dokument gefunden.
documents-search-documents = Dokumente durchsuchen
documents-name-chat-or-character = Name, Chat oder Charakter
documents-document-deleted = Dokument gelöscht.
documents-for-the-character = Für den Charakter{ " " }
documents-for-the-chat = Für den Chat{ " " }

## memories (views/memories.ts)

memories-nothing-remembered-yet = Noch keine Erinnerungen.
memories-come-from-chats = Erinnerungen entstehen aus deinen Chats: Alle 20 Nachrichten behält Cardwave, was sich jeder Charakter merken soll. Hier kannst du sie ändern oder löschen.
memories-no-memory-found = Keine Erinnerung gefunden.
memories-search-memories = Erinnerungen durchsuchen
memories-text-chat-or-character = Text, Chat oder Charakter
memories-known-by = Bekannt bei
memories-known-by-hint = Wer im Chat das weiß und es ansprechen kann.
memories-you = du
memories-you-alone = Du
memories-edit-memory = Erinnerung bearbeiten
memories-memory-deleted = Erinnerung gelöscht.
memories-from-the-chat = { " " }· Aus dem Chat{ " " }
memories-from-your-chat-with = { " " }· Aus deinem Chat mit{ " " }
memories-because = denn { $end }
memories-so = Folge: { $end }

## dictation-setup (voice/dictation-setup.ts)

dictation-setup-on-this-computers-graphics = { $name } · auf der Grafikkarte dieses Computers · { $bytes }
dictation-setup-the-microphone-beside-the = Das Mikrofon neben dem Nachrichtenfeld schreibt dann auf, was du sagst, auf Deutsch, Englisch und in anderen Sprachen. Was du sagst, bleibt auf diesem Computer.

## make-voice (voice/make-voice.ts)

make-voice-my-voice = Meine Stimme
make-voice-make-voice = Stimme erstellen
make-voice-choose-a-file = Eine Datei wählen
make-voice-record = Aufnehmen
make-voice-play-back = Abspielen
make-voice-record-again = Neu aufnehmen
make-voice-the-recording-is-too = Die Aufnahme ist zu kurz: mindestens { $SHORTEST } Sekunden.
make-voice-cardwave-cant-read-choose = Cardwave kann „{ $name }“ nicht lesen. Wähle eine WAV- oder MP3-Datei.
make-voice-recording = Aufnahme
make-voice-a-short-recording-of = Eine kurze Aufnahme einer einzelnen Person, die deutlich spricht: 10 bis { $LONGEST } Sekunden. WAV oder MP3.
make-voice-consent = Verwende nur deine eigene Stimme oder die von jemandem, der ausdrücklich zugestimmt hat, dass sie nachgebildet wird.
make-voice-give-the-voice-a = Gib der Stimme einen Namen.

## voice-setup (voice/voice-setup.ts)

voice-setup-made-from-your-recording = Aus deiner Aufnahme erstellt
voice-setup-on-this-computer-download = Auf diesem Computer · { $bytes } Download
voice-setup-play-a-sample-of = Eine Hörprobe von { $name } abspielen
voice-setup-stop-the-sample-of = Die Hörprobe von { $name } anhalten
voice-setup-messages-are-read-aloud = Nachrichten werden auf Englisch vorgelesen, auf diesem Computer.
voice-setup-use-this-voice = Diese Stimme verwenden
voice-setup-hello-im-this-is = Hallo, ich bin { $name }. So klingen deine Nachrichten, wenn sie vorgelesen werden.

## voice (voice/voice.ts)

voice-the-voice-stopped-answering = Die Stimme antwortet nicht mehr. Versuch es noch einmal oder wähle unter Einstellungen › Stimmen eine andere Stimme.
voice-this-window-cannot-play = Dieses Fenster kann keinen Ton abspielen: { $reason }. Prüfe die Tonausgabe dieses Geräts.

## Von Hand geschrieben: Mehrzahl, Bedingungen und Zahlen

client-backup-failed = Die Sicherung konnte nicht erstellt werden. Prüfe, ob in den Ordner geschrieben werden kann, und versuch es dann noch einmal.
composer-tokens-of = { NUMBER($used, useGrouping: "auto") } von { NUMBER($size, useGrouping: "auto") } Tokens
header-chat = Chat
header-chat-archived = Chat archiviert.
header-chat-unarchived = Chat ist zurück aus dem Archiv.
messages-tokens = { $count ->
    [one] 1 Token
   *[other] { NUMBER($count, useGrouping: "auto") } Tokens
  }
dom-texts-changed-by-ai = { $count ->
    [one] 1 Text
   *[other] { $count } Texte
  } von KI geändert
format-days-ago = { $count ->
    [one] vor 1 Tag
   *[other] vor { $count } Tagen
  }
format-weeks-ago = { $count ->
    [one] vor 1 Woche
   *[other] vor { $count } Wochen
  }
format-months-ago = { $count ->
    [one] vor 1 Monat
   *[other] vor { $count } Monaten
  }
format-years-ago = { $count ->
    [one] vor 1 Jahr
   *[other] vor { $count } Jahren
  }
format-mb = { NUMBER($mb, minimumFractionDigits: 1, maximumFractionDigits: 1) } MB
format-gb = { NUMBER($gb, minimumFractionDigits: 1, maximumFractionDigits: 1) } GB
fit-models-fits = Läuft auf diesem Computer
fit-models-too-large = Zu groß für diesen Computer
fit-models-sized = { $size } · { $says }
fit-models-used-for = { $fits } · verwendet für { $kinds }
provider-form-models = { $count ->
    [one] 1 Modell
   *[other] { NUMBER($count, useGrouping: "auto") } Modelle
  }
provider-form-listed = { $count ->
    [one] 1 Modell
   *[other] { NUMBER($count, useGrouping: "auto") } Modelle
  } aufgeführt
provider-form-listed-not-all = { $count ->
    [one] 1 Modell
   *[other] { NUMBER($count, useGrouping: "auto") } Modelle
  } aufgeführt; der Rest ließ sich nicht laden
provider-form-have = ; { NUMBER($count, useGrouping: "auto") } enthalten „{ $part }“
coding-task-verdict-passed = Urteil des Prüfers: bestanden
coding-task-verdict-not-passed = Urteil des Prüfers: nicht bestanden
documents-words = { $count ->
    [one] 1 Wort
   *[other] { NUMBER($count, useGrouping: "auto") } Wörter
  }
memories-known-by-everyone = Allen bekannt
memories-known-by-these = Bekannt bei { $names }
memories-known-by-nobody = Niemandem bekannt
lore-tools-entries-changed-by-ai = { $count ->
    [one] 1 Eintrag
   *[other] { $count } Einträge
  } von KI geändert
coding-failed-with-error = Fehlgeschlagen: { $error }
coding-planner-doing = Planer: { $what }
coding-step-doing = Schritt { $begun } von { $planned } · { $who }: { $what }
coding-worker = Arbeiter { $number }
coding-plans = Plant die Schritte
coding-planned = { $steps ->
    [one] 1 Schritt geplant
   *[other] { $steps } Schritte geplant
  }
coding-fixes = Behebt, was der Prüfer gefunden hat
coding-checks-step = Prüft Schritt { $step }
coding-checks-all = Prüft jeden Schritt und führt die Tests aus
coding-verdict-tests = { $said } · { $tests }
coding-show-plan = Den Plan zeigen
coding-before-step = Vor Schritt { $step }
coding-before-fix = Vor der Korrektur
coding-looking-at-folder = Sieht sich den Ordner an
coding-looking-at = Sieht sich { $target } an
coding-reading = Liest { $target }
coding-writing = Schreibt { $target }
coding-running-command = Führt aus: { $target }
coding-installing = Installiert: { $target }
coding-searching-web = Sucht im Web: { $target }
coding-files = { $files ->
    [one] 1 Datei
   *[other] { $files } Dateien
  }
coding-no-files-changed = Keine Dateien geändert
coding-lines-files = { $lines } · { $files }
coding-output-cut-off = (Die Antwort hat die Längengrenze des Modells erreicht.)
coding-output-plan = Der Plan:
coding-output-tests = Tests: { $command }
coding-output-refused = Du hast das nicht erlaubt.
coding-output-cut-text = … (gekürzt auf { $kept } von { $whole } Zeichen)
coding-output-empty-folder = Der Ordner ist leer.
coding-output-more = [{ $more } weitere]
coding-output-wrote = { $size } in { $path } geschrieben.
coding-output-no-results = Keine Ergebnisse für „{ $query }“.
coding-output-exit-code = Exit-Code { $code }.
coding-output-stopped-after = Nach { $seconds } s angehalten.
coding-output-drive-refused = (Die Sandbox lässt keinen Befehl das Laufwerk lesen.)
messages-copy-refused = Kopieren war hier nicht erlaubt; markiere den Text und drücke Strg+C
panel-book-persona = Persona
panel-book-every-chat = alle Chats
stats-model = Modell
stats-response-time = Antwortzeit
stats-context = Kontext
stats-context-says = { $used } von { $size } Tokens belegt · { $free } frei
documents-the-chat = dem Chat
models-download-recommended = Findet Charaktere danach, worum es in ihnen geht · { $size } Download · empfohlen
search-model-name = Findet Charaktere danach, worum es in ihnen geht
models-downloading = { $name } · wird heruntergeladen, { $percent } %
models-on-this-computer = { $name } · Dieser Computer{ $reading }
voice-setup-voice-download = Liest Antworten vor · { $name } ({ $about }) · { $size } Download
voice-setup-downloading = Wird heruntergeladen, { $percent } %
panel-persona-default = Für neue Chats
panel-prompt-about = Was die KI bekommt, und in welcher Reihenfolge
panel-prompt-cards = { $name } (der Karte)
panel-prompt-default-cards = Standard (der Karte)
panel-prompt-each-own = Jede Figur ihren eigenen
panel-who-you-are-in-this-chat = Wer du in diesem Chat bist
panel-use-in-this-chat = In diesem Chat verwenden
panel-click-a-reply = Klicke auf eine Antwort, um zu sehen, was sie verwendet hat.
chat-translate-offer = Dieser Charakter ist auf { $name }. Die Karte übersetzen?
