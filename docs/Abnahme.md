# Spielreview und Abnahme

## Schwimmen, Perlen und das alte Tor (Quellcode nach 3.8.1)

- Anlass war Jonas' Kritik an den Abenteuerinseln: Abwechslung 4 von 10, keine
  echten Geheimnisse, zu viel Schleppen.
- Tests prüfen für alle 60 Inseln: Inselchen, vier Riffe und vier Zeichensteine
  sind da und erreichbar, und jede Insel lässt sich mit den neuen Zielen
  abschließen. Bürger schwimmen nicht und kommen nicht aufs Inselchen.
- Weitere Tests: Eine Perle zählt je Riff einmal, das Tor zahlt einmal, wer die
  Luft aufbraucht, bekommt keine Perle, und ältere Spielstände laden weiter.
- Auf Bildschirmfotos angesehen: Schwimmen, Tauchen, Tor zu und offen,
  Zeichensteine, Kätzchen und Inselkarte in den Salzgärten, dazu das Tauchen
  in der Handy-Vorschau. Die Tore der anderen vier Regionen wurden nur als
  einzelne Modelle angesehen, nicht im Spiel.
- Dabei behoben: Risse im Wasser auf offener See, und ein Kätzchen, das bei
  niedriger Bildrate zurückblieb.
- Tests schreiben nicht mehr in den Abenteuer-Spielstand des Rechners.
- Kein Testspieler hat diesen Stand gespielt. Ob die Inseln jetzt mehr Spaß
  machen, ist also offen.
- 189 Rust-Tests sind bestanden, drei sind ausgeklammert. Alles lief auf einem
  Software-Renderer unter Linux, nicht auf einem echten Gerät.

## Raue See und ein eigenes Spiel je Region (Quellcode nach 3.8.1)

- Neu sind der schwere Modus „Raue See“ und fünf Gassenspiele, die es nur in
  ihrer Region gibt. Der Modus gilt für Häfen, nicht für Abenteuerinseln.
- Ein Rechenspieler hat 119 Häfen (alle außer dem ersten) auf rauer See gespielt,
  einmal umsichtig und einmal sorglos:
  - Umsichtig schafft er alle, ohne Schulden und nie mit mehr als 400 Münzen.
  - Sorglos, also mit Höchstpreisen und ohne Rücklage, gerät er in mehr als 30
    Häfen in Schulden, und mehr als 30 schafft er nicht. Beides prüft ein Test.
- Zwei erfundene Personen, gespielt von KI-Agenten, haben den Stand davor
  ausprobiert. Die Noten zeigen Schwachstellen, sie ersetzen keine Tests mit
  Menschen.
  - Deniz, 29, spielte in Kallisti fünf Tage auf rauer See: Spielspaß 7,
    Abwechslung 7, Verständlichkeit 6, Herausforderung 5 (ohne den Modus zuletzt
    3), Weiterspielen 7. Drei Tage waren spannend, danach fehlte der Druck.
  - Mia, 9, spielte alle fünf Spiele: Wunderlampe 9, Schneeballschlacht 8,
    Mosaik 7, Volle Krüge 5, Laternenwacht 3.
- Danach geändert und von keinem Testspieler mehr gespielt:
  - die Pacht steigt vom vierten bis siebten Tag und ist morgens aufgeschlüsselt,
  - die doppelte Wette nennt Ziel, Gewinn und Verlust vorher,
  - ein Pfeil zeigt bei den Krügen den Weg und bei den Laternen die schwächste,
  - Laternen flackern vor dem Erlöschen und gehen wieder an,
  - Nili tritt beim Vormachen zur Seite, und Dächer vor dem Mosaik werden
    durchsichtig.
- Offen bleiben:
  - Passanten laufen manchmal vor Lampen und Schneemänner.
  - Ob der Druck auf rauer See jetzt bis zum Schluss reicht, ist nicht erspielt.
- 179 Rust-Tests sind bestanden, drei sind ausgeklammert. Formatprüfung und
  Clippy sind sauber. `NILILANE_UI_AUDIT` meldete in den geprüften Abläufen bei
  1280 × 800 und in der Handy-Vorschau nichts.
- Alles lief auf einem Software-Renderer unter Linux. Auf einem echten Gerät
  ist dieser Stand nicht geprüft, auch nicht die Bildrate.

## Spielrunden mit synthetischen Testspielern (Quellcode nach 3.8.1)

Fünf erfundene Personen, gespielt von KI-Agenten, haben das Spiel über
Bildschirmfotos und echte Eingaben bedient. Sie kannten weder Quellcode noch
Dokumentation. Ihre Noten von 1 bis 10 zeigen Schwachstellen, sie ersetzen
keine Tests mit Menschen. Der Rechner lief langsam, Laufspiele waren deshalb
schwerer als auf einem Gerät.

| Person | Spielspaß | Abwechslung | Optik | Verständlichkeit | Weiterspielen |
| --- | --- | --- | --- | --- | --- |
| Mia, 9, Handy | 6 → 7 | 4 → 8 | 7 → 9 | 5 → 5 | 6 → 7 |
| Jonas, 17, Abenteuerinseln | 5 → 6 | 4 → 4 | 7 → 8 | 6 → 5 | 5 → 5 |
| Deniz, 29, Stratege | 5 → 6 → 6 | 4 → 6 → 7 | 7 → 9 → 9 | 6 → 6 → 7 | 5 → 6 → 5 |
| Sabine, 41, Tablet | 5 → 7 | 3 → 8 | 7 → 8 | 6 → 6 | 5 → 7 |
| Renate, 63, späte Häfen | 6 → 7 → 7 | 4 → 5 → 5 | 7 → 9 → 9 | – → 7 → 6 | 5 → 7 → 7 |

Deniz und Renate spielten eine dritte Runde. Die Herausforderung bewertete
Deniz mit 2 → 3 → 3.

- Aus der Kritik entstanden unter anderem: Gassenspiele, Album, vergrabene
  Schätze, Zwischenfälle mit Folgen, die doppelte Wette, das einfache
  Preisfenster, der kürzere Abend, Startmaterial auf den Inseln, eigene
  Sprüche je Region und ein eigener Spielplan je Hafen.
- Dabei gefundene Fehler sind behoben, zum Beispiel:
  - ein Tippfenster öffnete sich unsichtbar im Gassenspiel und hielt es an,
  - Meldungen verdeckten Ergebnisse und Knöpfe,
  - „Zur Gasse“ war bei langen Auftragslisten abgeschnitten,
  - Andenken wurden doppelt angeboten, obwohl es neue gab,
  - ein zweites Tippen in der Garderobe kaufte das Kleid sofort.
- Nach der dritten Runde kamen noch dazu: eigene Danksprüche je Region, andere
  Ziele für Extra und Wette, Einsätze nach Kassenstand und ein Stern für fünf
  Fähnchen. Diese Änderungen hat kein Testspieler mehr gespielt.
- Offen bleiben:
  - Für geübte Spieler ist das Spiel zu leicht, und Geld bleibt übrig. Dafür gibt
    es jetzt die Raue See, siehe oben.
  - Die Auftragsarten ähneln sich zwischen den Regionen.
  - Die Abenteuerinseln wirkten auf Jonas und Sabine teils wie Arbeit.
- 175 Rust-Tests sind bestanden, drei sind ausgeklammert. Formatprüfung und
  Clippy sind sauber. `NILILANE_UI_AUDIT` meldete in den geprüften Abläufen
  bei 1280 × 800, 1024 × 640 und in der Handy-Vorschau nichts.
- Alles lief auf einem Software-Renderer unter Linux. Auf einem echten Gerät
  ist dieser Stand nicht geprüft, auch nicht die Bildrate.

## Neue Modelle, Auftraggeber und Medaillen (Quellcode nach 3.8.1)

- Neu geformt sind Nili, Kleidung, Tiere, Bewohner, Pflanzen, Felsen, Hügel
  und die Inseln am Horizont. Symbole und Inselbilder sind Aufnahmen dieser
  Modelle. Modelldateien und glTF-Lader sind entfallen.
- Neu im Ablauf sind Auftraggeber mit Andenken, Ehrengäste, Medaillen, drei
  weitere Tagesextras und Geschenke auf den Abenteuerinseln.
- 161 Rust-Tests sind bestanden, drei Tests für Sichtproben und Bilder sind
  ausgeklammert. Formatprüfung und Clippy sind sauber. Alte Spielstände
  ohne die neuen Felder laden weiter.
- Auf Bildern geprüft wurden Häfen aller fünf Regionen, eine Abenteuerinsel
  bei Tag und Nacht, Titel, Garderobe, Spielhilfe, Medaillen, Dank und
  Ehrengast. Dank, Medaillen, Pause und Abenteuerinsel liefen auch in der
  Handy-Vorschau.
- Dabei gefunden und behoben:
  - die Ankunft des Ehrengasts wurde nicht gemeldet, wenn gerade eine andere
    Meldung stand,
  - die Krone war aus der hohen Kamera kaum zu erkennen,
  - der Rahmen um die Auswahl war am Rand von Fenstern abgeschnitten,
  - Nilis Marker verdeckte die Schrift auf Gebäudeschildern,
  - alle Bewohner wurden schon beim Start geformt. Jetzt entstehen beim Start
    nur die griechischen, die übrigen erst mit ihrer Region.
- Alles lief auf einem Software-Renderer unter Linux. Auf einem echten Gerät
  ist dieser Stand nicht geprüft, auch nicht die Bildrate.

## Modelle, Licht und Spielablauf (erste Runde nach 3.8.1)

- Neu sind Modelle, Oberflächen, Meer und Licht sowie Trinkgeld,
  Glücksbringer, Schwung, goldener Schlag und Schatztruhen.
- 151 Rust-Tests sind bestanden, zwei Fixture-Tests für Sichtproben sind
  ausgeklammert. Formatprüfung und Clippy mit `-D warnings` sind sauber.
- Neue Tests prüfen unter anderem, dass alle Grundformen nach außen zeigen,
  dass Münzen immer erreichbar liegen, dass jede der 60 Inseln erreichbare
  Truhen hat und dass jede Truhe nur einmal zahlt.
- Vorher schlug ein Test wegen eines Zahlenüberlaufs beim Aufbau der Inseln
  fehl. Das ist behoben.
- Gespielt und auf Bildern geprüft wurden Häfen in vier Regionen bei Tag,
  Nacht, Regen, Wind und Sturm, dazu das Abenteuer bei Tag und Nacht, Titel,
  Kampagnenkarte, Einstellungen und Garderobe.
- Dabei gefunden und behoben:
  - „Menü“ war bei 1280 × 800 unten abgeschnitten, wenn Ziele und
    Gästestimmen viel Platz brauchten,
  - Meldungen auf der Insel verdeckten die Vorratsleiste,
  - flache Buchten wurden zu einer weißen Schaumfläche,
  - Münzen lagen halb unter den Dächern der vorderen Häuserreihe.
- Alles lief auf einem Software-Renderer unter Linux. Auf einem echten Gerät
  ist dieser Stand nicht geprüft, auch nicht die Bildrate.

## Oberfläche auf allen Bildschirmen 3.8.1

- 3.8.1 enthält die Quest-Kette aus 3.8.0 und die Korrekturen an der
  Oberfläche. 3.8.0 war nur im Quellcode erschienen: Der Release-Workflow
  fand keine signierten Pakete im `downloads`-Branch und brach ab, die
  verlinkten Releases gab es nicht.
- Auslöser für die Oberflächenarbeit war ein Foto vom Tablet: Auf „Hain des
  Zeus“ lief die Vorratsleiste unter die Auftragskarte. Nachgestellt wurde das
  mit großer Schrift und acht Waren.
- Neuer Prüfmodus `NILILANE_UI_AUDIT`: Er meldet Karten, die sich überlappen,
  aus dem Fenster ragen oder deren Inhalt übersteht, und Knöpfe, die sich
  überdecken oder außerhalb des Fensters liegen. Animierte Knoten, scrollende
  Bereiche und Schilder hinter dem HUD zählen nicht.
- Geprüft wurden acht Formate: 1280 × 800, dasselbe mit großer Schrift,
  1920 × 1080 mit und ohne große Schrift, 1024 × 768, 2560 × 1080 sowie
  die Handy-Vorschau 1600 × 720 mit und ohne große Schrift. In jedem Format
  liefen diese Abläufe:
  - Abenteuer auf „Hain des Zeus“ mit Lauf-HUD, Aufträgen, Lager,
    Inselkarte, Bürgeraufträgen, Gebäude und Pause,
  - Hafen in der Planung mit Laden, Aufträgen und Tagesplan,
  - laufende Tage in Neapolis, Naoshima und Raml Yasmin,
  - Pause, Spielhilfe, Einstellungen und Garderobe,
  - Titel, Kampagnenkarte und Abenteuerkarte.
  Nach dem Zusammenführen mit 3.8.0 liefen Hafen und Abenteuer noch einmal
  in allen acht Formaten.
- Gefunden und behoben wurden:
  - die Vorratsleiste unter der Auftragskarte, auf Tablet und Handy,
  - die Kampagnenkarte, die mit großer Schrift höher als der Bildschirm war
    und deren Reiter rechts überstanden,
  - Ziele und Knöpfe rechts im Hafen, die sich bei 16:9 überdeckten, und der
    Knopf „Menü“, der bei 16:9 mit großer Schrift unten abgeschnitten war,
  - überlappende Symbole auf der Inselkarte,
  - Tagesplan, Lager und Inselkarte, die bei großer Schrift auf 16:9 höher
    als der Bildschirm waren. Alle Dialoge scrollen jetzt bei Bedarf und
    zeigen dann „Weiter unten“; die Inselkarte richtet ihre Größe nach dem
    Bildschirm,
  - „Vorrat auffüllen“, das grundlos in zwei Zeilen umbrach.
- Ein neuer Test prüft, dass Kartensymbole auf allen 60 Inseln auch auf der
  kleinsten Karte auseinander rücken und auf der Karte bleiben. Alle 139
  Rust-Tests sind bestanden, Formatprüfung und Clippy mit `-D warnings` sind
  sauber.
- `tools/build-android.sh` hat alle drei Pakete mit dem
  Veröffentlichungszertifikat signiert (`CN=Nililane, O=Nililane`, SHA-256
  `2B:1D:0B:A7:…:A6:54:35:AD`): Tablet `game.nililane` versionCode 25 für
  ARM64 und x86_64, Handy `game.nililane.phone` versionCode 13. Geprüft wurden
  `apksigner verify --print-certs`, `zipalign -c -P 16 4` und die Versionen.
- Die Pakete liegen im `downloads`-Branch (Commit `828d200`); alle Links und
  Prüfsummen liefern HTTP 200. Der Workflow legt die Releases `v3.8.1` und
  `v3.8.1-phone` an.
- Auf einem echten Gerät ist 3.8.1 noch nicht geprüft.

## Leben in den Gebäuden, Aufträge und Bedienung 3.7.0

- Alle 135 Rust-Tests sind bestanden, zwei Fixture-Tests für Sichtproben
  sind ausgeklammert. Formatprüfung und Clippy mit `-D warnings` sind sauber.
  Die Kampagnenprüfung umfasst weiterhin alle 120 Häfen mit drei Sternen und
  alle 60 Abenteuerinseln. Der Testbot erfüllt dabei auch die neuen Ziele.
- Neue Tests prüfen unter anderem:
  - die neuen Hafenziele (Serien, zwei zufriedene Abende, schnelle Hilfe,
    Lieblingstag einer Altersgruppe, Touren an einem Tag, Herold und
    Opfergabe) samt „So geht's“-Hinweisen,
  - die neuen Inselziele (Bürger, Werkstätten gleichzeitig, Warenkette,
    Besuch, Feuer, Handelsfahrten, Erzader, Ernte), alte Inselspielstände
    ohne Zielzähler und die Hinweiszeile,
  - Modelle für jedes Gebäude und jeden Außenposten aller 60 Inseln auf jeder
    Stufe, passend zum Bauplatz.
- Dieser Test hat zwei Abstürze gefunden, die schon in 3.6.1 steckten:
  Römische Inseln mit Außenposten luden ein griechisches Modell, und die Oasen
  hatten kein Lagerhaus. Beides ist behoben. Die Oasen haben ein eigenes
  Lehmlagerhaus mit sechs Stufen bekommen.
- Sichtproben unter Linux mit Mesa-Lavapipe (Vulkan) im Format 1280 × 800:
  - Werkstätten in beiden Spielarten mit Rauch, Funken, Dampf, Wegen nach
    draußen und Höfen, die Haustürszenen der Südreihe im Hafen,
  - die Preiskarten der Backstube, Aufträge in den Häfen 40 und 70, die
    Erklärkarten und die Ausbau-Vorschau,
  - Silberstrand in Rom mit den neuen Zielen und Jasminhang in den Oasen mit
    dem Lagerhaus auf Stufe 1 und 6.
- `tools/build-android.sh` hat mit SDK 36, Build-Tools 36.0.0 und NDK r28c
  alle drei Pakete gebaut und mit dem Veröffentlichungszertifikat signiert
  (`CN=Nililane, O=Nililane`, SHA-256 `2B:1D:0B:A7:…:A6:54:35:AD`):
  - Tablet: `game.nililane`, versionCode 23, ARM64 und x86_64.
  - Handy: `game.nililane.phone`, versionCode 11, ARM64.
  Geprüft wurden `apksigner verify --print-certs`, `zipalign -c -P 16 4` und
  die Versionen im Manifest. Die APKs sind als Update über 3.6.1 und 3.5.1
  installierbar.
- Der Keystore liegt nicht im Repository.
- Die Pakete liegen im `downloads`-Branch (Commit `3d341d3`); alle Links und
  Prüfsummen liefern HTTP 200. Der Workflow
  `.github/workflows/android-release.yml` legt die Releases `v3.7.0` und
  `v3.7.0-phone` an und prüft das Zertifikat erneut.
- Auf einem echten Gerät ist 3.7.0 noch nicht geprüft.

## Signierte Veröffentlichung 3.6.1

- 3.6.1 enthält den Stand von 3.6.0 und ist mit dem bisherigen
  Veröffentlichungszertifikat signiert (`CN=Nililane, O=Nililane`, SHA-256
  `2B:1D:0B:A7:…:A6:54:35:AD`). Für Tablet ARM64, Tablet x86_64 und Handy
  ARM64 hat `apksigner` dieses Zertifikat bestätigt. Es ist dasselbe wie bei
  3.5.1. Die APKs sind damit als Update über 3.5.1 installierbar.
- Versionen: Tablet `game.nililane` versionCode 22, Handy
  `game.nililane.phone` versionCode 10. Die Prüfung mit
  `zipalign -c -P 16 4` war erfolgreich.
- Der Keystore wurde nur zum Signieren in den Arbeitscontainer geladen und
  danach mit `shred` gelöscht. Er liegt nicht im Repository.
- Die Pakete liegen im `downloads`-Branch (Commit `abdbcdb`); alle Links
  liefern HTTP 200. Der Workflow `.github/workflows/android-release.yml` legt
  die Releases `v3.6.1` und `v3.6.1-phone` an und prüft das Zertifikat erneut.
- Auf einem echten Gerät ist 3.6.1 noch nicht geprüft.

## Grafik, Spielgefühl und Spiellogik 3.6.0

- Alle 114 Rust-Tests sind bestanden, ein Fixture-Test für Sichtproben ist
  ausgeklammert. Formatprüfung und Clippy mit `-D warnings` sind sauber. Die
  Kampagnenprüfung umfasst weiterhin alle 120 Häfen mit drei Sternen und alle
  60 Abenteuerinseln, jetzt mit gemischten Rohstoffgebieten, Besonderheiten
  und dem Markt im Handelshafen. Ein Test hält Boden, Pflanzen und Wasser
  jeder Abenteuerinsel unter 200 000 Vertices.
- Neue Tests prüfen unter anderem:
  - die Reparatur beschädigter Hafen- und Inselspielstände samt `.bak`-Kopie,
  - Tagesereignisse auf 120 Häfen über acht Tage,
  - Bürger, die aus fertigen Gebäuden geschoben werden,
  - die Rückkehr von Begegnungen und die Tragkraft mit Speichern,
  - die Preisvorschau gegen den echten Markttag in 24 Häfen,
  - Opfergabe und Herold sowie Einkäufe im Inselmarkt,
  - die Übernahme alter Lautstärke-Schalter in die neuen Stufen,
  - das Blättern durch Reiter, die Klangwarteschlange und das Einschwingen
    der Animationen.
- Sichtproben unter Linux mit Mesa-Lavapipe (Vulkan) im Format 1280 × 800:
  - Naxos bei Tag und Nacht, die Abendabrechnung, die Preiskarten der
    Backstube, die Einstellungen und die Kampagnenkarte,
  - die Salzgärten mit Siedlung, Küste, Nacht, Inselkarte samt Besonderheit
    und Handy-Vorschau.
  Das Meer zeigt facettierte Wellen, die Laternen ihre Lichthöfe.
- Nicht im Bild geprüft wurden Inselfanfare und Feuerwerk, Opfergabe und
  Herold, Matsuri und Thing sowie die Klänge, denn der Container hat kein
  Audiogerät. Die Klanglogik ist durch Tests abgedeckt.
- Ein letzter Durchgang hat beide HUDs aufgeräumt. Die Sichtproben zeigen
  offene Inselziele zuerst, eine schlanke Zufriedenheitskarte und Tipps, die
  das Zielpanel freilassen. Tests, Clippy und Formatprüfung blieben grün.
- `tools/build-android.sh` hat mit SDK 36, Build-Tools 36.0.0 und NDK r28c
  beide Pakete gebaut:
  - Tablet: `game.nililane`, versionCode 21, ARM64 und x86_64.
  - Handy: `game.nililane.phone`, versionCode 9, ARM64.
  Geprüft wurden `apksigner verify`, `zipalign -c -P 16 4` und die
  16-KiB-Ausrichtung (0x4000) der ELF-Segmente.
- Diese APKs tragen den lokalen Testschlüssel, nicht das bisherige
  Veröffentlichungszertifikat. Sie lassen sich deshalb nicht als Update über
  3.5.1 installieren. Mit dem Release-Keystore müssen sie neu signiert
  werden.
- Veröffentlicht sind die Pakete im `downloads`-Branch (Commit `f3d5961`)
  per Git LFS. Alle drei Download-Links lieferten HTTP 200 mit der
  erwarteten Dateigröße. GitHub-Releases für 3.6.0 ließen sich aus der
  Arbeitssitzung nicht anlegen und fehlen noch.
- Der Wasser-Shader verzichtet auf Schleifen über Arrays, weil Lavapipe daran
  scheiterte. Auf echten Android-Geräten und im Android-Emulator ist 3.6.0
  noch nicht geprüft; der Container hat keine Hardware-Virtualisierung.

## Handelsfracht und Arbeitsaufträge 3.5.1

- In allen fünf Gebieten wurden Importwaren am Anleger gekauft, mit Nili
  getragen, gespeichert, geladen und am Rathaus abgeliefert. Die Prüfung
  zählt die Fracht erst nach der Ablieferung zum Lagerbestand.
- Die Werkstatt pausiert nach dem letzten Stopp. Ein gespeicherter
  Arbeitsgang behält seine Zutaten und seinen Fortschritt. Die
  Fischerhütte setzt den Fang mit einem neu zugeteilten Bürger fort.
- Die offenen Menüs werden sofort aktualisiert, wenn eine Begegnung
  beginnt oder das Handelsschiff zurückkommt.
- Alle 69 Rust-Tests, die Formatprüfung und Clippy sind bestanden.
  Die Kampagnenprüfung umfasst 120 Häfen mit drei Sternen und
  alle 60 Abenteuerinseln.

## Lebendige Siedlungen und Küstenhandel 3.5.0

- Alle 67 automatisierten Tests sind bestanden. In der Kampagnenprüfung
  wurden alle 120 Häfen mit drei Sternen und alle 60 Abenteuerinseln
  abgeschlossen. In den fünf Abenteuerfinalen wurden Handelswaren hergestellt, zum
  Anleger getragen und verschifft. Aus dem Erlös kamen die Baupläne und
  die Baustoffe für die Gebäude auf Stufe zwei.
- In jedem Gebiet wurden die Begegnungen nach dem Start der Partie
  ausgelöst. Die Prüfungen laufen zu den Personen und ihren Zielen,
  verbrauchen die Fracht und schreiben die Belohnungen einmal gut.
  Beim Brand lassen sich Wasserstelle und Küste als Quelle verwenden.
- Die 30 Modelle der fünf Sondergebäude wurden auf eigenständige
  Ausbaustufen und ihre Bauplatzgrenzen geprüft. Eine weitere Prüfung
  erzeugt Arbeitsplätze für alle Gebäudetypen in jeder Kultur.
  Sichtproben in Capua und Sonnenbogen zeigen die Arbeitsplätze in der
  Gasse und im Abenteuer sowie die Auftrags- und Handelsansicht.
- Beide Android-Ausgaben ließen sich im Emulator als Update installieren.
  Die vorhandenen Spielstände waren direkt nach der Installation
  bytegleich. Die ARM64-Dateien sind mit dem bisherigen
  Veröffentlichungszertifikat signiert.

## Handelsaufträge und Handwerk 3.4.0

- Die Kampagnenprüfung hat alle 120 Häfen mit drei Sternen beendet. Dafür
  wurden Gebäude errichtet, Angebote angepasst und Nilis Aufgaben zu Fuß
  erledigt. Bei den Umbauaufträgen zählt die neue Ausbaustufe auf dem
  vorgesehenen Grundstück.
- Die Prüfung aller 60 Abenteuerinseln hat die neuen Grundwaren und
  Meisterstücke in Werkstätten hergestellt, die Ausbauten mit Baumaterial
  beliefert und die Fracht zum Außenposten gebracht. Eine Probe mit einem
  älteren Spielstand erhält die Vorräte und die laufende Baustelle.
- In Capua war „18/22 Portionen Meze“ vollständig zu sehen. Die Aufträge
  konnten im Tablet-Layout nebeneinander und im Handy-Layout untereinander
  gelesen werden. Im Laden ist das aktuelle Auftragsangebot markiert.
- Getestet wurden Lieferungen bei vollem und fast vollem Lager. Der
  Sammler hört sofort auf, und die Restfracht bleibt vor dem Rathaus.
  Auch der Abbruch mitten im Abbau und mit einer Ladung unterwegs wurde
  geprüft. **L3** öffnet und schließt das Lager, auch während eines Ausflugs.
- Alle 62 Rust-Tests, die Formatprüfung und Clippy mit `-D warnings`
  waren erfolgreich. Die beiden ARM64-Pakete verwenden die bestehenden
  Paketkennungen und das bisherige Veröffentlichungszertifikat.

## Lesbare Anzeigen 3.3.1

- Vorratsanzeigen wachsen anhand des tatsächlich gerenderten Textes. Die
  Prüfung umfasst alle 24 Angebote, längere Mengenangaben wie „18/22
  Portionen Meze“ und die Hinweise der Gäste auf Handy und Tablet.
- Anzeigen über Gebäuden, Sammelstellen und Zielen bleiben an allen vier
  Bildschirmrändern sichtbar.

## Baustellen und Lieferungen 3.3.0

- Beim Antippen von **Weg anzeigen** auf dem Tablet erschien die Entfernung
  zum Bauplatz. Die Spur nutzt begehbare Wege. Ein Zielzeichen bleibt auch
  über einem verdeckten Ziel sichtbar. Die Routenprüfung läuft um das Rathaus.
- Auf Kleions Ufer ließ sich ein Wohnhof vormerken, obwohl kein Holz im
  Lager lag. Bei 72 von 72 belegten Lagerplätzen legte Nili sechs Holz
  direkt auf der Baustelle ab. Anschließend holte sie Stein am Rathaus,
  brachte ihn zur Baustelle und baute den Wohnhof. Zwischen Abladen und
  Fertigstellung waren die Stapel und der Baufortschritt zu sehen.
- In der Simulation holen Bautrupps Material aus dem Lager und tragen es
  zum Bauplatz. Zwei Arbeiter stellen das Gebäude früher fertig als einer.
  Auf allen 60 Abenteuerinseln wurden Gebäude und Ausbauten über Baustellen
  errichtet und die Inselziele samt Lieferungen erfüllt. Alle 120 Hafeninseln
  bestehen die Kampagnenprüfung.
- Bürger können in allen fünf Gebieten zum Außenposten laufen. Ein Test
  speichert auf dem Hinweg, lädt erneut und prüft eine einzige Zustellung
  sowie die Rückkehr des Bürgers. Nili kann Lieferungen am Rathaus packen.
- Die Siedlungsbilanz nach Kleions Ufer zeigte Belegung, Einwohner und
  Vorräte. Das Ende der Insel und die Belohnung werden vor der Wahl zum
  Bleiben oder Weiterreisen gespeichert.
- Die x86_64-APKs liefen im Android-Emulator. Das Tablet-Update ließ den
  vorhandenen Abenteuer-Spielstand beim Installieren bytegleich. Das
  Einstellungsmenü dunkelte im Handyformat mit simuliertem Displayausschnitt
  die linke, rechte und untere Bildschirmkante ab. Die ARM64-Pakete sind
  mit dem bisherigen Android-Zertifikat signiert.

Alle 54 Rust-Tests, die Formatprüfung und Clippy mit `-D warnings` waren erfolgreich.

## Abenteuer-Logistik 3.2.0

- **Einstieg.** Auf Kleions Ufer zeigte der Abbau einen Arbeitsbalken
  und einen fallenden Baum. Nili trug zehn Holz zum Rathaus. Der
  Bestand stand vorher auf null und nach dem Abladen auf zehn. Der
  Stumpf blieb am Weg sichtbar.
- **Kampagne.** Die Spielsimulation beendet alle 60 Inseln mit
  Abbauwegen, Lagergrenzen, laufender Produktion, Bauplänen und 95
  Lieferungen. Die späteren Testpartien nutzen zusätzliche Speicher
  und sortieren Überschüsse aus. Alle 120 Hafeninseln bestehen
  weiterhin die Kampagnenprüfung.
- **Spielstände.** Ein voller Rohstoffspeicher nimmt nur die freie
  Menge auf. Nilis Restfracht bleibt erhalten. Der Test lädt einen
  Bürger auf dem Rückweg und einen laufenden Fischfang erneut. Beide
  Ladungen werden einmal eingelagert. Die älteren Vorräte lassen sich
  mit dem erweiterten Warenverzeichnis laden.
- **Handy-Ausgabe.** Die signierte APK verwendet dieselbe Paket-ID und
  dasselbe Zertifikat wie die vorherige Handy-Fassung. Das Update auf
  3.2.0 lief im Android-Emulator. Das Startmenü und der Einstieg in die
  Abenteuerkampagne reagierten auf Touch. Der Tablet-Spielstand im
  Emulator blieb bytegleich. Auf einem physischen S24 Ultra steht der
  Durchlauf noch aus.
- **Tablet-Ausgabe.** Im Android-Emulator im Format 800 × 600 ließ sich
  3.2.0 über 3.0.0 installieren. Der Hafen- und der Abenteuer-Spielstand
  waren unmittelbar nach dem Update bytegleich. Der virtuelle
  Xbox-Controller öffnete die Abenteuerkarte und setzte Kleions Ufer
  mit zehn bereits eingelagerten Einheiten Holz fort. Für die ARM64-APK
  wurden Paketkennung, Signatur und 16-KiB-Ausrichtung geprüft.

Alle 48 Rust-Tests und Clippy mit `-D warnings` sind erfolgreich.
[Abbauen und Abladen auf Kleions Ufer](bilder/handy-abenteuer.jpg)

## Handy-Ausgabe 3.1.0

- **Oberfläche.** Das Handy-Layout wurde im Querformat 1300 × 600 geprüft.
  In Naxos wurden Tagesplan, Gästebuch und Backstuben-Ausbau geöffnet.
  Auf Kleions Ufer blieb die Insel beim Gehen sichtbar und die Ortsaktion
  wechselte in Reichweite des Holzes zu „Sammeln“.
- **Steuerung.** Der erste Kontakt am Rand des Sticks hielt Nili an Ort
  und Stelle. Das Ziehen bewegte Nili und beim Loslassen blieb sie stehen.
  Rust-Tests prüfen die Auswahl mit dem zweiten Finger und das Wischen
  über einer Schaltfläche ohne versehentliche Auswahl.
- **Installation.** Der x86_64-Testbuild öffnete das Handy-Startmenü im
  Android-Emulator neben der Tablet-Ausgabe. Der Tablet-Spielstand war
  nach der Installation bytegleich. Das ARM64-Paket wurde auf Paket-ID,
  Architektur, Signatur und Ausrichtung geprüft. Der Praxistest auf einem
  physischen Galaxy S24 Ultra steht aus.

[Handy-Oberfläche auf Kleions Ufer](bilder/handy-abenteuer.jpg)

## Abenteuerkampagne 3.0.0

- **Einstieg.** Auf Kleions Ufer wurden Rohstoffe gesammelt, ein Wohnhof
  und ein Sägewerk gebaut und Bürger für die Produktion und zum Sammeln
  eingeteilt. Die Backstube schloss die erste Insel ab. Anschließend
  wurde das Tal der Oliven freigeschaltet und gestartet. Die Einführung öffnet die passende Baukategorie und gibt
  dem empfohlenen Bauplan den Controller-Fokus. Die Ortsaktion folgt
  dem markierten Tutorialziel, sobald Nili in Reichweite ist. Der
  Touch-Stick sitzt unten links, getrennt von den Vorräten.
  Die Einführung wurde auf der Karte erneut gestartet. Danach war der
  vorhandene Siedlungsspielstand bytegenau identisch. Die Gebietsschalter
  der Garderobe passen im Tabletformat in den Rahmen. Der Kauf und das
  Speichern der Maulbeertoga wurden im Spiel geprüft.
- **Spielentwicklung.** Der Kampagnentest löst alle 60 Inselziele mit
  Vorräten, Baukosten, Ausbau, Produktionsketten und Bauplanaufträgen.
  Er sucht mit den Spielkollisionen Wege zu den Rohstoffen und
  Auftragsorten und speichert jede abgeschlossene Insel für einen
  erneuten Ladevorgang. Überlappende Rohstoffplätze wurden korrigiert.
  Die 90 Werkstattmodelle aller fünf Gebiete passen in ihre Bauplätze
  und unterscheiden sich in jeder Stufe. Auch die 120 Häfen bleiben
  Teil der automatisierten Prüfung.
- **Spielkritik.** Spätere Inseln kombinieren Bergpfade, Warenlieferungen,
  Gebäudeausbau und andere Vorratsziele. Im Spiel wurde die Lieferung
  in Theras Aschefeldern abgegeben. Der Bestand sank um zwölf Mahlzeiten
  und der Bauplan wurde freigeschaltet. Die Tag- und Nachtansicht wurde
  in bebauten Siedlungen geprüft. Getrennte Vegetationsflächen lassen
  sich beim Rendern außerhalb der Kamera ausblenden.
- **Veröffentlichung.** Die signierten ARM64- und x86_64-APKs haben
  Paketversion 14 und verwenden das Zertifikat der bisherigen Version.
  Auf dem Android-Emulator im Tabletformat 800 × 600 wurden die
  Installation über 2.7.0, der Einstieg über Touch, das Gehen mit dem
  Touch-Stick, Sammeln mit der Xbox-A-Taste und die Inselkarte mit X
  geprüft. Das bisherige Hafen-Save blieb bytegenau erhalten.
  Der ARM64-Build wurde als Paket geprüft. Der Praxistest auf einem
  physischen Tablet steht aus.

Alle 41 Rust-Tests und Clippy mit `-D warnings` liefen erfolgreich.
Die 65 Abenteuer-Musikdateien wurden als verschiedene Stereoaufnahmen
im gepackten Vorbis-Format geprüft.

## Hafenreisen 2.7.0

Die Kampagnenprüfung baut und versorgt alle 120 Häfen durch ihre regulären
Bau-, Preis-, Ausbau- und Hafenaktionen. Sie steuert Nili zu Abholorten
und Zielen, setzt Preise und Angebote und lädt den Spielstand nach jedem
Hafenabschluss erneut. Alle Häfen erreichten drei Sterne.

Die Kampagnenkarte bietet nach zwölf Inseln den Weg ins nächste Gebiet
und die optionale Weiterfahrt in der bisherigen Region. Ein Test wechselt
mit einer noch laufenden Schicht zwischen den Routen und lädt beide
Fortschritte. Der Android-Emulator erreichte mit der A-Taste Ostia
unmittelbar nach Kallisti.

Die Modellprüfung rendert die sechs Stufen aller 67 regionalen
Gebäudevarianten. Sie hat unter anderem durchstoßene Dächer, überlagerte
Vordächer und ungestützte Aufbauten sichtbar gemacht. Die Ausbaustufen
haben jetzt durchgehende Fassaden und Dächer. Die Laufwege und die Maße
der Modelle wurden ebenfalls geprüft. Am Tabletformat war die
Vorratsanzeige mit „7/7 Laibe“ um 20:36 und 20:52 lesbar.
Ein eigener Test schließt einen kurzen Auftrag gegen Ende der Schicht ab.

## Frühere Abnahme · 2.4.0

## Einstieg als neuer Spieler

Auf Naxos zeigt der Einstieg den Bauplatz, den Preis und den Tagesstart.
Beim Eintreffen der Fähre und bei den ersten Gästestimmen hält die Uhr an.
Ein heller Ausschnitt markiert den jeweiligen Ort, daneben zeigt die
Hinweisbox die nächste Aktion. Auf Amorgos folgen der Brunnen und die
Wasserlieferung. Auf Delos folgen Töpferei, Nachschub und Ausbau.

Bei der Wahl einer Nili-Tour zeigen zwei Schilder Abholort und Ziel.
Die Punktspur und das Schild über Nili folgen der Arbeit. Krüge, Kisten,
Fahne, Zweige und Treibgut gehören zu unterschiedlichen Bewegungen.
Die Lieferung wird bei ihrer Ankunft einmal abgerechnet. Gesehene
Hinweise und laufende Touren werden gespeichert.

Das Tutorial lässt sich auf der Kampagnenkarte in beiden Regionen neu
starten. Die Übungsreise beginnt auf Naxos und speichert ihren Fortschritt
separat. Nach Delos oder über **Übung beenden** führt der Weg zurück in
die Kampagnenkarte.

## Veröffentlichung

Die signierte APK enthält ARM64 und x86_64 und verwendet dieselbe Paket-ID
und dasselbe Veröffentlichungszertifikat wie 1.0.0. Android 8 und Vulkan 1.1
sind die Mindestvoraussetzungen. Modelle, Schriften, Bilder und Musik liegen
im Offline-Paket. Die README führt zur APK und ihrer SHA-256-Prüfsumme.
[Asset-Herkunft](../assets/QUELLEN.md)

## Spielentwicklung

- 48 Häfen lassen sich mit regulären Bau-, Preis-, Ausbau- und Hafenaktionen
  abschließen. Die Kampagne schaltet jeden Hafen nach dem vorherigen frei.
  Ostia wird nach Korinth verfügbar.
- Eine 1.0-Gasse behält beim Laden ihre Parzellen, Preise, Vorräte,
  Tageszeit, Bitten vom Kai und Sternrekorde. Neue Bauplätze ergänzen die
  bisherigen Platznummern. Laufende Touren bleiben im Autosave erhalten
  und werden nach dem Laden genau einmal abgerechnet.
- Ein gegliederter Laufzyklus setzt die Füße der Gäste auf, abgerundete
  Wegpunkte geben die Blickrichtung vor. Die Figur läuft von der Wohnung
  oder Fähre zur Straße, dann zum konkreten Laden und wieder zurück.
  Baugerüste, Ausbauteile und Staub verschwinden nach der Animation.
- Die Referenzstrategien ergeben bei Normaltempo gut fünf Stunden
  geöffnete Gasse für Griechenland und gut sechs für Rom. Planung,
  Tourenauswahl, Berichte und Wiederholungen kommen dazu. Rund acht
  Stunden pro Reise bleiben das Ziel für einen ersten Durchlauf.

## Oberfläche und Bedienung

Die Kampagnenkarte zeigt Größe und Küstenform. Im Baumenü stehen Kosten
und Ertrag neben den Gebäudebildern. Die Preisstufen zeigen, wie viele
erwartete Gäste genug Geld haben. Der Ausbau zeigt Vorrat oder Kapazität
vorher und nachher. Wetterkarten zeigen Änderungen bei Wasser und
Fährgästen. Die Texte in allen 48 Häfen sind kürzer. Die Spielhilfe
verbindet Controller-Symbole mit kurzen Hinweisen und bebilderten Abläufen.

Die Zufriedenheitskarte zeigt Anteil und Anzahl erfüllter Wünsche. Die
Gesichter, Warenbilder und Texte tauchen über den Gästen auf, sobald sie
das Ziel erreicht haben. Über **View**, **F** oder per Tipp öffnet sich das
Gästebuch. Dort führen Filter zum jeweiligen Grund und Karten zum
betroffenen Laden. Zum Preis steht das Budget des Gastes. Gespeicherte
Stimmen stehen am Folgemorgen noch zur Verfügung. Die Bestandsübersicht
während des Tages berücksichtigt die noch anstehenden Wünsche.

## Abgleich mit Minami Lane

| Mechanik | Stand in Nililane |
| --- | --- |
| Einzelne Gästereaktionen als Entscheidungshilfe | Sprechblasen in der Gasse, Gründe und Gastbudget im Gästebuch, Sprung zum betroffenen Laden. |
| Sortimente und verschiedene Gästewünsche | Backstuben, Töpfereien und Tavernen zeigen erwartete Käufe der drei Altersgruppen und bieten passende Spezialitäten. |
| Straßengestaltung | Unterschiedliche Küsten, Bauplätze und sichtbare Ausbauten. Frei platzierbare Bepflanzung und Dekoration ist offen. |
| Kleine Aufgaben während des Tages | Nili wird bei Lieferungen, Gästeführung, Ofenbränden und Hilfe nach Unwettern direkt gesteuert. |
| Freies Bauen | Nach dem Kapitelabschluss kann man im Hafen weiterspielen. Ein eigener Einstieg ohne Kampagnenziele ist offen. |

[Spielbeschreibung des Minami-Lane-Teams](https://doottinygames.itch.io/minami-lane)

GamesRadar+ hebt die kleinen Tätigkeiten während des Tages und die
persönlichen Gästestimmen hervor. Games Asylum beschreibt, wie
unterschiedliche Geschmäcker die Auswahl im Laden beeinflussen.
Gamereactor nennt die Wiederholung von Bauen und Warten als Schwäche.
Nililane erweitert deshalb die Eingriffe am laufenden Tag und zeigt bei
Spezialitäten, für welche Altersgruppe sich eine Änderung lohnt.
[GamesRadar+](https://www.gamesradar.com/games/management/i-finally-tried-minami-lane-after-seeing-over-5-000-positive-reviews-and-within-4-hours-its-already-the-chillest-management-game-ive-ever-played/) · [Games Asylum](https://www.gamesasylum.com/2025/07/10/minami-lane-review/) · [Gamereactor](https://www.gamereactor.eu/minami-lane-1578993/)

## Kampagnenprüfung in 2.3

| Reise | Häfen mit drei Sternen | Spielstand geladen |
| --- | --- | --- |
| Griechenland | 24 von 24 | Nach jedem Hafen |
| Rom | 24 von 24 | Nach jedem Hafen |

Die Simulation beginnt jeden Hafen mit den vorgesehenen Gebäuden und
Münzen. Sie baut und erweitert Läden, stellt Preise ein, wählt Hafenpläne,
schickt Nili los und wertet den Abend aus. Der nächste Hafen öffnet sich
nach dem Abschluss. Die Prüfung umfasst die Aufträge, den Zeitbonus und
die Bitten vom Kai.

In Delos liefert die Töpferei auf Stufe 2 bei knappem Wasser zunächst
weniger Schalen. Der Einstieg markiert dann zuerst einen Brunnenplatz.
Die Ausbauvorschau zeigt solche Engpässe auch in den übrigen Häfen an.
Puteoli erreicht mit zwei Gasthäusern drei Sterne bis zum 23. Tag.
Der Hafentipp nennt die beiden Häuser und ihren Wasserbedarf.

## Kampagnenprüfung in 2.5

Die Kampagnenprüfung steuert Nili über den Laufkorridor und den Steg zu
beiden Übergabepunkten. Die Marktuhr läuft während Weg und Arbeit weiter.
Die Referenzpartien erreichen drei Sterne in allen 48 Häfen und laden
jeden abgeschlossenen Hafen erneut aus dem Spielstand. Weitere Prüfungen
decken Wetterwechsel, Gästezahlen, Spezialitätenerlös, Kräutergärten,
wiederholte Gästetouren und abgelaufene Aufträge ab.

Der Vergleich mit den Referenzpartien ergibt 206 Tage in Griechenland und
326 Tage in Rom. Das entspricht bei Normaltempo rund 6½ und 11½ Stunden
reiner Marktzeit. Dazu kommen Planung und Menüs. Die 4:3-Prüfung der
Gebäudeansicht zeigt selbst mit großer Oberfläche alle neun Angebote,
die Preise und die Zurück-Taste gleichzeitig. [Gebäudeansicht](bilder/angebote.jpg)

Die Tagesnotizen greifen die Rückmeldungen als Grundlage für die nächste
Planung auf. Die Referenz für Ladenentscheidungen und die Kombination
aus Bevölkerungs-, Zufriedenheits- und Umsatzzielen waren die Berichte
über Minami Lane. [Siliconera](https://www.siliconera.com/review-minami-lane-feels-neighborly/) · [Missionsübersicht](https://www.trueachievements.com/game/Minami-Lane/walkthrough/3)

## Musik und Auftragsstart in 2.5.2

Die 48 Partituren und ihre Abendfassungen sind als Vorbis-Aufnahmen im
Android-Paket enthalten. Alle 96 Dateien lassen sich dekodieren und sind
dem passenden Hafen zugeordnet. Die Prüfung misst Pegel und Loop-Übergänge.
Die Tagesstücke liegen bei rund −19 LUFS, die Abendfassungen bei −20,5 LUFS.

Im Android-Emulator hat ein Tipp auf die markierte Backstube von Naxos
den Auftrag geöffnet. Nilis Position blieb bei Auftragsbeginn erhalten
und die Hafenuhr lief weiter. Der Spielstand war nach der Installation
über Version 2.5.1 bytegleich. 28 Rust-Tests sind bestanden.

## Prüfungen

- Formatierung, Clippy mit Warnungen als Fehler und 20 Rust-Tests
  einschließlich der drei Einstiegsinseln und des erneuten Ladens während
  einer Bitte vom Kai. Die Prüfung der Fährmodelle misst den Abstand von
  Rumpf und Rudern zum Steg bei vier Wellenstärken.
- In 2.4 erreichen die Fußwege alle Gebäude und Anleger der 48 Häfen.
  Eine gespeicherte manuelle Lieferung hält die Hafenuhr an, lässt sich
  fortsetzen und wird einmal abgerechnet. In der Kampagnensimulation
  ließen sich erneut alle 48 Häfen mit drei Sternen abschließen.
- Im 4:3-Format wurden Ofenbrand und Kistenbergung ab dem letzten
  Arbeitsschritt gespielt. Beim Klick auf eine Backstube erschienen
  Vorrat, erwartete Gäste und Wasserbedarf. Die Auswahl der Honigfladen
  brachte in einem Vergleichslauf zwei Punkte zusätzliches Ansehen bei
  gleicher Verkaufszahl.
- In der Garderobe blieben nach Purpurtoga und Fischerhut von 36 freien
  Sternen 16 übrig. Beide Stücke erschienen am Modell. Die Sternrekorde
  beeinflussen die Freischaltung auch nach dem Kauf.
- Der Vergleich der Android-Aufnahmen im 4:3-Format zeigt ruhige Dachkanten
  und Schatten im Startmenü von 2.3.2. Menschen und Schiffe bewegen sich
  weiter. Die Aufnahmen stammen aus dem Vulkan-Emulator.
- Die Installation über 2.3.1 hat den Spielstand bytegenau erhalten.
  Auf der Kampagnenkarte startete eine simulierte Y-Taste Naxos an Tag 1.
  Der bestehende Naxos-Spielstand an Tag 3 blieb separat gespeichert.
- In der Desktop-Fassung ließ sich die Übung von der römischen
  Kampagnenkarte aus starten. Die aus der Simulation erzeugten
  Abschlussberichte führten von Naxos über Amorgos nach Delos und
  anschließend zurück zur Karte. Der reguläre Hafen und die
  Sternrekorde blieben bei jedem Übergang erhalten.
- Der Liegeplatz wurde bei Sonne auf Naxos und bei Sturm in Capua im
  4:3-Format geprüft. In Capua entfernte sich die Fähre mit gesetztem Segel,
  sobald der Landgang weg war. Im Titelbild ist der Steg mit der ganzen
  Fähre zu sehen. [Titelbild](bilder/faehre.jpg)
- Gerenderte Stichproben in Griechenland und Rom im Querformat. In Kythnos
  öffnete ein Tipp auf die Sprechblase die passende Stimme. Der Preisfilter
  führte zur Stoa und die Zurück-Taste zur ausgewählten Rückmeldung.
- Android 15 mit Vulkan und simulierten Gamepad-Eingaben. Nach der
  Installation über 1.0.0 haben A und Y den vorhandenen Tag samt Bauplätzen,
  Brotpreis und Verkaufszahlen fortgesetzt. In Amorgos haben R3,
  Steuerkreuz und A einen Wasserlauf ausgewählt und zur Backstube
  geschickt. Der Betrieb erhielt die Lieferung einmal.
- Für 2.1 wurde im Android-15-Emulator im 4:3-Format ein laufender Tag
  aus 2.0 fortgesetzt. Simulierte Gamepad-Eingaben öffneten mit View das
  Gästebuch tagsüber und in der Abendabrechnung. B führte zur Abrechnung
  zurück, A zum nächsten Morgen. Die Gästestimmen blieben gespeichert.
- Für 2.2 hat die Installation über 2.1 den Spielstand bytegenau erhalten.
  Im Android-15-Emulator im 4:3-Format führten simulierte Gamepad-Eingaben
  durch den bebilderten Einstieg, den Bau der Backstube, den günstigen
  Brotpreis, den Tagesstart und die erste Bitte vom Kai. In der Desktop-Prüfung
  lieferte Nili auf Amorgos einmal Wasser an die markierte Backstube.
  Die Vorratskarten von Capua blieben in der großen UI lesbar.
- In der Desktop-Fassung hielten die neuen Hinweise den Spieltag auf Naxos
  an. Auf Amorgos brachten die markierte Quelle und das Lieferziel Nili
  zur Backstube. In Delos zeigte die Ausbauvorschau im 4:3-Format mit
  großer Oberfläche zunächst 5 → 3 Schalen. Nach dem Brunnenbau zeigte
  sie 5 → 7 Schalen und der Ausbau gelang. In Capua lieferte Nili die
  Gästeführung, die Schattentour und das Kai-Räumen jeweils einmal ab.
- Für 2.3 öffnete die simulierte A-Taste im Android-15-Emulator den ersten
  Naxos-Hinweis im 4:3-Format. Die Prüfung in diesem Durchlauf reichte bis
  zu diesem Hinweis. Die Installation von 2.3.1 über 2.3.0 hat den
  vorhandenen Spielstand bytegenau erhalten.
- APK-Signatur v2 und v3, 16-KiB-Ausrichtung beider Bibliotheken und
  SHA-256-Abgleich des GitHub-Downloads.
- Der Test auf einem physischen Android-Tablet steht noch aus.

## Japan und die nordischen Häfen in 2.6.0

- **Erster Einstieg.** In Japan und den nordischen Häfen folgen die neuen
  Systeme über mehrere Kapitel. Die Tempelglocke erhält einen Marker in der
  Gasse und eine eigene Aktion in Reichweite von Nili. Die Bootshauskarten
  vergleichen Proviant, früheste Rückkehr und Silberertrag. An einem
  begehbaren Bootshaus war die erste verfügbare Abfahrt vorausgewählt und
  ließ sich direkt bestätigen. Die Hafenuhr lief währenddessen weiter.
- **Kampagne und Fortschritt.** 96 von 96 Häfen erreichen in den
  Referenzpartien drei Sterne. Nach der Abendabrechnung werden Spielstand und
  nächster Hafen geprüft. Japans geöffnete Gassen dauern bei Normaltempo
  8 Stunden und 14 Minuten, die nordischen 9 Stunden und 33 Minuten.
  Planung, Menüs und Wiederholungen kommen hinzu.
- **Simulation.** Die 31 Rust-Tests decken die manuelle Bewegung zu den
  Einsatzorten, Tempelbesuche, kostenfreies Gebet, die beiden Freischaltungen,
  Kleidung, Warenvorräte und bei Sturm verzögerte Handelsfahrten ab. Der
  Spielstand speichert Proviantabzug, Rückkehrtag und einmalige Auszahlung.
- **Oberfläche.** Im Querformat 4:3 zeigt die Garderobe Japan und Nordisch
  auf eigenen Karten. Gesperrte Artikel zeigen Sternpreis und Hafen.
  [Japan](bilder/japan.jpg) · [Nordische Häfen](bilder/nordische-haefen.jpg)
- **Android.** Die APKs für ARM64 und x86_64 enthalten je alle 192 Musikaufnahmen offline. Signatur und 16-KiB-Ausrichtung sind
  geprüft. Die Installation über 2.5.2 hat den vorhandenen Spielstand
  bytegleich erhalten. Im Emulator haben A-Tastendrücke von Rom nach
  Tomonoura und von Awajishima nach Borg geführt.
