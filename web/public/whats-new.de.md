# 0.5.2

Ein ruhigeres Aussehen für die Texte einer Karte, und Korrekturen.

- Die Texte einer Karte stehen auf einem sanften Hintergrund, ohne Rahmen und Linien dazwischen, in Vorstellung, Details, der Charakterseite neben einem Chat und einer Übersetzung. Der Text, in den du schreibst, hat nur einen Ring um sich.
- In Downtempo, Outrun und Retrowave zeigt ein Feld, in das du schreibst, nicht mehr zwei Rahmen.
- Retrowave verwendet überall die normale Schrift der App, und seine Palmen sind nicht mehr abgeschnitten.
- Neben einem Chat zeigt die Charakterseite nicht mehr „Chat mit dieser Nachricht beginnen“; die eigene Seite des Charakters behält es.
- Vorstellung zeigt die Tokens einer Karte und den Tag der letzten Änderung jeweils in einer eigenen Zeile.
- In Details bleiben der Bereich „Felder“ und seine Schaltfläche erhalten, solange eine Übersetzung angezeigt wird.
- Ein langes Wort in einer Überschrift oder Liste ragt nicht mehr aus seinem Text heraus.

# 0.5.1

Korrekturen für Fehler, die nach 0.5.0 gefunden wurden.

- „App-Design“ und „Farben der Chatnachrichten“ im Menü Ansicht bleiben auch in einem schmalen Fenster ganz sichtbar.
- Führen Zurück oder Vorwärts zu einer Karte, einem Lorebook oder einem Chat, den ein anderer Tab zeigt, wechselt Cardwave zu diesem Tab.
- Ein Rechtsklick-Menü schließt sich, wenn du zurück oder vorwärts gehst oder den Tab wechselst.
- Wird der offene Chat in der Seitenleiste oder ein Lorebook in seinem Editor gelöscht, bleibt der Hinweis „in den Papierkorb verschoben“ mit seinem Rückgängig.
- Prompts, die in einem anderen Fenster geändert, hinzugefügt oder gelöscht werden, erscheinen sofort; ein gelöschter und mit Rückgängig zurückgeholter Eintrag eines Prompts behält seine früheren Versionen.
- Fügt ein anderes Fenster einer Karte einen Teil hinzu oder entfernt einen, wirken „Aus [Sprache] übersetzen“ und die Werkzeuge für die ganze Karte auf den richtigen Text.
- Ein Modell-Download, der ganz am Ende abbrach, beginnt nicht mehr von vorn.
- Beim Entfernen einer Stimme kann das Vorlesen nicht mehr mittendrin beginnen; lässt sich eine Datei nicht entfernen, sagt Cardwave es, und noch einmal Entfernen schließt es ab.
- Listen von Namen verwenden die Trennzeichen deiner Sprache.

# 0.5.0

SillyTavern-Presets lassen sich als Prompts importieren, die Karte einer Figur in einer anderen Sprache lässt sich beim Öffnen eines Chats übersetzen, und gemeinsam erstellte Charaktere folgen mehr Schreibregeln.

- Bibliothek › Prompts listet die Prompts. „SillyTavern-Presets importieren“ unter Erstellen liest Preset-Dateien, auch mehrere auf einmal. Die Einträge eines Prompts lassen sich ein- und ausschalten, verschieben, bearbeiten, hinzufügen und löschen. „Default“ lässt sich nicht ändern; dupliziere es, um einen eigenen Prompt zu machen.
- Eine Karte kann einen eigenen Prompt haben, und ein Chat kann in seinem Seitenbereich einen wählen. Jede Karte ohne eigenen Prompt folgt „Default“.
- Ist die Karte einer Figur in einer anderen Sprache als Cardwave, zeigt der Chat „Dieser Charakter ist auf [Sprache]. Die Karte übersetzen?“ mit „Übersetzen“ und „Nicht jetzt“.
- „Gemeinsam einen Charakter erstellen“ schreibt nach mehr Schreibregeln und prüft jede Begrüßung darauf, was sie dich tun, sehen, fühlen oder sagen lässt. Eine kurze Spielkarte wird wegen ihrer Länge nicht mehr zur Überarbeitung geschickt.
- Unter Einstellungen › Stimmen liest Cardwave mit Kyutais neueren Pocket-TTS-Modellen für Englisch, Französisch, Deutsch, Italienisch, Portugiesisch und Spanisch. Beim Erstellen einer Stimme aus einer Aufnahme steht der Hinweis, nur eine Stimme zu verwenden, die kopiert werden darf.
- Einstellungen › Werkzeuge hat „Namen pro Antwort“ und „Die Tags des Namens an die KI senden“ für das Namenswerkzeug.
- Kann ein Update deine Daten nicht öffnen, sagt Cardwave, welche Version du zuerst installieren sollst. „Trotzdem aktualisieren“ lässt deine Daten unberührt auf dem Computer.
- Konto › Freigabe sagt, wenn andere Geräte Cardwave ohne Verschlüsselung erreichen.
- Viele kleinere Fehler sind behoben.

# 0.4.2

Einträge im Lorebook lassen sich vor manchen Figuren geheim halten, und ein Bearbeitungsmodell kann die Antwort einer Figur straffen, bevor sie erscheint.

- Unter „Weitere Einstellungen“ eines Lorebook-Eintrags steht „Bekannt bei“: Nur die Figuren, die du dort nennst, kennen den Eintrag. Bleibt das Feld leer, kennen ihn alle.
- „Straffere Sprache“ unter Einstellungen › Erweitert lässt das Bearbeitungsmodell in einem Rollenspiel kürzen, was in der Antwort einer Figur lose ist, bevor sie erscheint.
- „Top K“ und „Min P“ unter Einstellungen › Erweitert, für Modelle auf Dieser Computer.
- Das Fenster des Begleiters zeigt Stoppen statt Senden, während eine Antwort geschrieben wird.
- „In dieser Antwort verwendet“ zeigt die Lorebook-Einträge, Erinnerungen und Werkzeuge in Gruppen; eine lange Gruppe zeigt ihre ersten drei, und „Alle zeigen“ öffnet den Rest.
- Blockiert Windows weiterhin andere Geräte, sagt Konto › Freigabe, wo du Cardwave in der Windows-Firewall erlauben kannst.
- Unter Linux bleibt ein Ordner, in den die Befehle einer Programmieraufgabe geschrieben haben, für die Befehle anderer Projekte geschlossen, auch nachdem der Cache geleert wurde.
- Viele kleinere Fehler sind behoben.

# 0.4.1

Antworten beginnen früher und enden, wie sie sollen, und Befehle in Programmieraufgaben sind strenger abgeschottet.

- Eine Antwort wartet nicht mehr, während die Modellliste geladen wird; das konnte die erste Antwort eines Tages aufhalten.
- Eine Antwort, die an ihrer Längengrenze abbricht, verliert nicht mehr das Ende einer Rede oder ihren letzten ganzen Satz. Kommt beim Fortsetzen nichts mehr, bleibt die Antwort, wie sie war.
- In den Einstellungen sagt die Suche, wie viel noch zu lesen ist, bis sie alles gelesen hat, und erst dann, dass sie bereit ist.
- „Zitieren“ nimmt den Text, den du markiert hast, und ein wartendes Zitat verschwindet mit seinem Chat.
- In einer Programmieraufgabe gilt ein Schritt, dessen Antwort abgeschnitten, unlesbar oder verweigert war, nicht mehr als erledigt.
- Was ein Befehl einer Programmieraufgabe schreibt, öffnet den Befehlen anderer Projekte keinen Ordner mehr.
- Unter Linux beendet das Anhalten eines Befehls einer Programmieraufgabe alles, was er gestartet hat, und Programme aus npm-Paketen mit Scope laufen.
- Webseiten werden mit getrennten Tabellenzellen, den Einrückungen ihres Codes und ihrem richtigen Titel gelesen.
- Wo ein Anbieter das Abschalten des Denkens ablehnt, bleibt die Stufe, die du gewählt hattest.
- Unter Linux sagt dir Cardwave, wenn der Passwortspeicher deines Computers nicht erreichbar ist.
- Viele kleinere Fehler sind behoben.

# 0.4.0

Antworten werden mit zwei Stimmen vorgelesen, dein Computer sagt dir, wenn eine Antwort fertig ist, und die Suche findet die Wörter in deinen Chats.

- Vorlesen nutzt jetzt zwei Stimmen: was eine Figur sagt, in ihrer eigenen Stimme, den Rest in der Standardstimme. Eine Figur ohne Stimme bekommt von selbst eine passende; eine andere wählst du auf der Seite Stimmen unter „Stimmen der Charaktere“.
- Während du in einem anderen Programm bist, sagt dir dein Computer, wenn eine Antwort fertig oder fehlgeschlagen ist oder ein Werkzeug auf deine Erlaubnis wartet. „Benachrichtigungen“ in den Einstellungen schaltet das aus.
- Die Chatliste zeigt drei graue Punkte an einem Chat, dessen Antwort gerade geschrieben wird, und einen blauen Punkt, bis du die neue Antwort geöffnet hast.
- Die Suche (Strg+K) findet jetzt auch Wörter in den Nachrichten deiner Chats, unter „Nachrichten“.
- Auf der Seite Chats archiviert „Auswählen“ mehrere Chats auf einmal oder verschiebt sie in den Papierkorb.
- Neu im Menü einer Nachricht: „Zitieren“ übernimmt sie in deine nächste Nachricht.
- Die Seite einer Figur zeigt die Bilder aller ihrer Chats, mit einem Filter nach Chat. Ein Bild öffnet sich groß, mit Pfeilen und einem Link zu seinem Chat.
- Neu im Menü einer Figur: „Diesen Charakter spielen“ macht sie zu einer deiner Personas.
- Unter „In dieser Antwort verwendet“ listet die Seitenleiste des Chats jetzt auch die Erinnerungen, die eine Antwort verwendet hat, und darunter, was aus ihr gemerkt wurde.
- Ein Chatmodell, das keine Bilder sehen kann, bekommt jetzt von jedem eine Beschreibung, und in einem längeren Chat werden ältere Bilder als kurze Beschreibungen gesendet, was Tokens spart. Die Einrichtung wählt ein Hilfsmodell, das Bilder sieht, wo dein Anbieter ein günstiges hat.
- Claude mit deinem eigenen Anthropic-Schlüssel hat jetzt Denkstufen, Prompt-Caching und Werkzeuge, und seine Wörter erscheinen, während sie geschrieben werden.
- Die Tokens einer Antwort sind jetzt die eigene Zählung deines Anbieters, und der Chat richtet seine älteren Nachrichten danach. In einem langen Chat mit offener Seitenleiste zeigt die Zeile „Frühere Nachrichten werden nicht mehr an die KI gesendet“, ab wo die KI liest.
- Konto › Freigabe zeigt einen QR-Code zum Scannen mit dem Handy und sagt, wenn die Windows-Firewall andere Geräte blockiert: „In diesem Netzwerk erlauben“ lässt sie herein.
- „Namen für neue Figuren“ hat eine größere Liste, vergibt nie einen Namen, den es im Chat schon gibt, und lässt die Namen weg, die du unter „Ausgeschlossene Namen“ in Einstellungen › Erweitert einträgst.
- Jede ausgegraute Schaltfläche und Menüzeile sagt, warum sie ausgegraut ist, und „Kopieren“ in Über Cardwave kopiert die Version.

# 0.3.3

Cardwave weiß jetzt, wie viel jede KI auf einmal liest, und du wählst, wie viel sie nachdenkt, und färbst deine Chats.

- In Einstellungen › Anbieter bietet ein Modell, das mehr oder weniger nachdenken kann, jetzt Aus, Leicht, Normal oder Gründlich an, für jedes Modell gemerkt. Wo ein Anbieter das Nachdenken für ein Modell nicht ausschalten kann, sagt Cardwave es dir.
- Neu im Ansichtsmenü: „Farben der Chatnachrichten“ (Aus, Hell oder Dunkel) zeigt Gesprochenes in Anführungszeichen, Kursives, Fettes, Links und Code in eigenen Farben, im Chat einer Figur und im Begleiter.
- Eine Antwort, die an ihrer Längengrenze abbricht, endet jetzt beim letzten ganzen Satz. Eine Antwort, die an der eigenen Grenze der KI stoppt, bleibt so, wie sie kam, mit einer grauen Zeile darunter, die es sagt, und „Diese Antwort fortsetzen“ macht beim letzten Wort weiter.
- Wenn das Hilfsmodell das Gedächtnis eines Chats nicht behalten kann, sagt dir der Chat, warum.
- Lange Chats mit einem Claude-Modell über OpenRouter oder NanoGPT kosten weniger und antworten schneller, durch Prompt-Caching.
- In einer Programmieraufgabe stehen die Zeilen jedes Schritts in deiner Sprache, und Webseiten werden genauer gelesen.
- Jede Antwort passt zu dem, was ihr Modell lesen kann. Cardwave nimmt die Größe aus seiner eingebauten Modellliste oder fragt eine KI auf deinem Computer (LM Studio, Ollama oder KoboldCpp) oder in deinem lokalen Netz selbst. Bisher bekam jedes Modell 128.000 Tokens.
- Ein langer Chat mit einem Modell, das mehr liest, behält jetzt mehr von seinem Verlauf.
- Wo die Größe einer KI nicht bekannt ist, sagt es dir die Antwort, und du legst sie einmal als Kontextgröße in Einstellungen › Erweitert fest. Bis dahin wird nichts gesendet.
- Die Kontextgröße in Einstellungen › Erweitert begrenzt jetzt, was an jedes Modell gesendet wird.

# 0.3.2

Das Gesicht des Begleiters wird lebendig, und er antwortet auf deine Berührung.

- Eine 3D-Figur mit Gesichtsformen blinzelt, schaut dich an und zeigt ihre Gefühle und ihre Stimme im Gesicht, bei VRM, GLB und FBX.
- Ohne Stimme bewegen sich die Lippen des Begleiters trotzdem, während eine Antwort hereinkommt.
- Klicke auf den Kopf des Begleiters, eine Hand oder einen anderen Teil seines Körpers: Er schreckt auf, und die Figur antwortet in ihrer Sprechblase. Ein Doppelklick öffnet weiterhin den Chat.
- In jeder Größe steht, liegt und geht der Begleiter mit den Füßen auf dem unteren Fensterrand und rutscht beim Gehen nicht mehr.
- Eine VRM-Figur, die du hinzufügst, nennt ihren Urheber.
- Die Seitenleiste des Chats listet jedes Werkzeug, das eine Antwort benutzt hat, unter „In dieser Antwort verwendet“.
- Neu in Einstellungen › Erweitert › Werkzeuge für die KI: „Namen für neue Figuren“ lässt die KI den Namen jeder neuen Figur aus einer großen Liste nehmen, passend zu Kultur, Epoche und Genre.

# 0.3.1

Eine kleine Korrektur für Linux.

- Wenn das Vorlesen unter Linux nicht starten kann, bittet dich Cardwave jetzt, es neu zu installieren, statt nach einem Teil von Microsoft zu fragen, den es unter Linux nicht gibt.

# 0.3.0

Cardwave unter Linux.

- Cardwave läuft unter Linux: Die Release-Seite hat ein AppImage, das auf den meisten Linux-Computern läuft, und ein .deb, das sich unter Ubuntu und Debian installiert.
- Auch unter Linux werden Gesichter auf deiner Grafikkarte gefunden, das Mikrofon funktioniert in Cardwaves Fenster, und die Programmierwerkzeuge der KI führen Befehle aus.
- Kleine Korrekturen: Die Knöpfe oben auf einer Seite passen in ein schmales Fenster, und das Kontomenü bleibt offen, während deine Konten laden.

# 0.2.0

Cardwave auf dem Handy und viele Korrekturen.

- Cardwave von überall öffnen: Mit Tailscale zeigt Konto › Freigabe die Adresse, unter der es sich auf dem Handy oder einem anderen Computer öffnet, und jeder Bildschirm passt auf ein Handy.
- Erinnerungen gehören zu einer Figur und deiner Persona: Wechselt ein Chat die Persona, beginnen neue Erinnerungen, und beim Zurückwechseln sind die alten wieder da.
- Der Begleiter bewegt sich mehr: viel mehr Bewegungen, nach seiner Stimmung gewählt, und vier weitere Gefühle: ängstlich, verspielt, schüchtern und müde.
- 3D-Figuren werden mit WebGPU gezeichnet, wo dein Computer es kann.
- Eine Sicherung lässt sich gleich beim ersten Start wiederherstellen, und eine wiederhergestellte Sicherung behält ihr Passwort.
- Aufgeräumtere Einstellungen: Die Werkzeuge der KI stehen jetzt unter Erweitert, und die Tabs lassen sich unter Einstellungen › Darstellung ausschalten.
- Die Texte einer Figur zeigen „Zum Bearbeiten klicken“, wenn du auf sie zeigst, und das Symbol in der Taskleiste füllt sein Feld.
- Viele Korrekturen aus einer Suche durch die ganze App.

# 0.1.3

Kleine Korrekturen.

- Wird Cardwave gestartet, während es schon offen ist, kommt sein Fenster nach vorn; kann es nicht starten, weil andere Programme seine Ports belegen, sagt es das.
- Besser lesbar: die Worte auf blauen Schaltflächen und die Hinweise auf leere Felder im dunklen Design, deine Initialen im hellen Design.
- Chats: Würfel, Zufallswahlen und Variablen in einer gesendeten Nachricht bleiben in jeder späteren Antwort, wie sie waren.
- Datum und Uhrzeit in der Bibliothek und auf der Seite eines Charakters folgen deiner Sprache.
- Das Diktat hört auch ein einzelnes kurzes Wort, und lange Sätze ohne Satzzeichen werden ganz vorgelesen.

# 0.1.2

Weitere Korrekturen aus einer dritten Testrunde.

- Erinnerungen: Was du geändert oder gelöscht hast, bleibt, wenn eine frühere Nachricht bearbeitet wird, und ein umbenannter Charakter oder eine umbenannte Persona behält, woran sie sich erinnern.
- Chats: Während des Sendens getippte Worte bleiben im Feld, das Diktat behält seine letzten Worte, wenn du den Tab wechselst, und Daten in Begrüßungen folgen deiner Sprache.
- Klarere Meldungen, wenn ein Modell auf diesem Computer seinen Test nicht besteht, wenn der Server eines Downloads versagt und wenn die Suche nach Updates nicht abgeschlossen werden kann.
- Tabs passen in ein schmales Fenster, wie auch immer es schmal wurde.

# 0.1.1

Korrekturen aus einer zweiten Testrunde.

- Backups: Eine Wiederherstellung wartet auf Arbeit, die noch läuft, und eine Backup-Datei trägt dein eigenes Datum.
- Erster Start: Ein in den Einstellungen hinzugefügter Anbieter geht weiter zur Wahl seiner Modelle, ein abgelehnter Schlüssel wird als abgelehnt gemeldet, und eine neue Einrichtung mit korrigiertem Schlüssel behält einen Anbieter.
- Chats: Ein Charakter, der für das Modell zu lang ist, wird gemeldet statt weggelassen; angehängte Bilder werden einmal verkleinert und bleiben angehängt, wenn du den Chat verlässt.
- Der Passwortbildschirm und die Anmeldung anderer Geräte in deiner Sprache, und Einstellungen, die auf die Breite eines Handys passen.
- Viele kleinere Korrekturen an Texten, Tabs, Bildern und Importen.

# 0.1.0

Cardwave, von Grund auf neu gemacht: Chatte mit den Charakteren deiner Bibliothek, mit Modellen auf diesem Computer oder bei einem Anbieter.

- Deine Bibliothek: Importiere SillyTavern- und CCV4-Karten oder erstelle eigene, und finde sie über ihre Worte oder ihre Bedeutung.
- Chats mit einem Charakter oder mehreren, die abwechselnd oder von selbst antworten, mit Versionen, anderen Verläufen, Personas und Lorebooks.
- Jeder Anbieter: Füge einen API-Schlüssel ein, und Cardwave erkennt, von wem er ist, oder wähle ein GGUF-Modell auf diesem Computer.
- Erinnerungen: Charaktere behalten, was in deinen Chats geschah.
- Stimmen: Antworten werden auf diesem Computer vorgelesen, in der eigenen Stimme jedes Charakters, und Diktieren.
- Werkzeuge, so wie du sie einschaltest: Websuche, die Dateien eines Ordners, Bilder.
- Zwölf Sprachen, ein helles und ein dunkles Erscheinungsbild, ein Passwort und Sicherungen.
