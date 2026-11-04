# BoxingGPT Design

Stand 28.10.2026 · Quelle der Wahrheit für das Aussehen von BoxingGPT · Entscheidungen dazu: [Spec 0001d](specs/0001-fundament/0001-designsystem.md)

**Verbindlichkeit**: Dieses Dokument und die Entwürfe sind ein Leitfaden, wie BoxingGPT zu etwa 90 % aussehen soll, keine pixelgenaue Vorgabe. Beim Bauen dürfen Details abweichen, wenn Daten, Technik oder Bedienung es verlangen. Fest sind die Regeln aus Abschnitt 1 bis 11 (vor allem Bannliste, Farben, Schrift, Zahlen und Unsicherheit).

**Entwürfe**: Alle Ansichten aus Claude Design liegen in [design/claude-design/](design/claude-design/README.md). Bei Widersprüchen gilt dieses Dokument.

**So nutzt du dieses Dokument (auch für Claude Design):** Abschnitte 1 bis 11 sind die Regeln, die überall gelten. Abschnitt 12 beschreibt jede Ansicht: Zweck, Inhalt, Aufbau, Bedienung, Zustände, Verhalten auf dem Handy. Wer eine Ansicht entwirft, liest zuerst 1 bis 11, dann die Ansicht. Oberflächentexte stehen auf Englisch (Standardsprache), weil sie so im Produkt erscheinen. Abschnitt 13 ist die Prüfliste vor jeder Übergabe.

---

## 1. Haltung

1. **Der Kampf ist der Held.** Jede Ansicht beantwortet eine Frage über einen Kampf oder einen Kämpfer. Dekoration ohne Information gibt es nicht.
2. **Eine große Zahl pro Ansicht.** Meist die Siegwahrscheinlichkeit oder die wichtigste Kennzahl. Diagramm und Tabelle erklären sie.
3. **Rot gegen Blau, gleichwertig.** Die beiden Ecken sind die einzigen kräftigen Farben neben dem Akzent. Keine Seite wirkt bevorzugt.
4. **Ehrliche Unsicherheit.** Was das Modell nicht sicher weiß, sieht man: Bereichsangaben, gestrichelte Konturen, blasse Ziffern. Nie eine Scheingenauigkeit.
5. **Übertragungsgefühl statt App Gefühl.** Die Optik erinnert an eine hochwertige Kampfübertragung und ein Analysepult: dunkel, dicht, präzise, ruhig. Nicht an eine Startup Landingpage.
6. **Zahlen ticken, das Layout steht.** Werte ändern sich live, nichts springt oder verschiebt sich.
7. **Dicht, wo gearbeitet wird; Luft, wo entschieden wird.** Tabellen und Zeitleisten sind eng, Hauptaktionen und die große Zahl haben Raum.

## 2. Bannliste (jedes davon wirkt generiert und ist verboten)

- Verläufe in Lila, Indigo, Blau zu Cyan; farbige Glows und Schatten hinter Karten
- Glassmorphism (milchiges Glas), Bento Grids, schwebende Karten mit weichem Schatten
- Einheitlicher großer Eckenradius auf allem (`rounded-2xl` überall); generell keine Radien, siehe Abschnitt 5
- Zentrierter Hero mit Verlaufsschrift plus drei gleiche Feature Karten mit Icon im runden Kästchen
- Icons in farbigen runden Kästchen über jeder Überschrift; Emojis als Icons
- Pill Badges über Überschriften („New“, „AI powered“), Eyebrow Labels mit Punkten, nummerierte Schritte „01 02 03“
- Inter, Roboto oder Systemschrift als einzige Schrift; ungetunte Space Grotesk; kursives Serif Wort in einer Sans Überschrift
- Standard Tailwind Farben (`indigo-600`, `slate-900`) und überall gleiches Padding (`p-6` auf jedem Block)
- Einblenden beim Scrollen, hüpfende Hover Effekte, zufällige Mikroanimationen
- Grün und Rot für irgendetwas anderes als Gewinn und Verlust oder bestanden und durchgefallen
- Werbefloskeln: „Unlock“, „Empower“, „Transform“, „Supercharge“, „AI powered insights“, „The future of …“
- Platzhalterdiagramme ohne echte Daten; Stockfotos; generische Avatare
- Nur der Normalzustand gestaltet (ohne Laden, leer, Fehler, deaktiviert)
- Eine Stockseitenstruktur (Hero, Features, Social Proof, Pricing, FAQ, Footer) für interne oder Datenseiten

## 3. Farben

Ein Theme, bewusst dunkel. Tokens werden einmal in `web/app/tokens.css` definiert und nirgendwo sonst. Im Code tragen sie die Tailwind 4 Namensräume: aus `--bg-0` wird `--color-bg-0` (Klasse `bg-bg-0`), aus `--text-2` wird `--color-text-2` (Klasse `text-text-2`). Dieses Dokument nutzt die kurzen Namen.

**Grund und Linien** (warmes Fast Schwarz, Hierarchie über Helligkeit statt über Flächen)

| Token | Wert | Rolle |
|---|---|---|
| `--bg-0` | `#0B0A09` | Seite |
| `--bg-1` | `#0F0E0D` | Leisten, Seitenpanels |
| `--bg-2` | `#141311` | Videorahmen, hervorgehobene Bereiche |
| `--bg-3` | `#191816` | Hover |
| `--bg-4` | `#1F1D1B` | Chips, Avatare |
| `--bg-5` | `#262421` | Ausgewählte Zeile, Tags |
| `--line-soft` | `#1A1816` | Trennlinien in Tabellen |
| `--line` | `#26231F` | Standard Haarlinie |
| `--line-strong` | `#332F2A` | Rahmen aktiver Bereiche |

**Text**

| Token | Wert | Kontrast auf `--bg-0` | Rolle |
|---|---|---|---|
| `--text` | `#F1EEE8` | sehr hoch | Haupttext, Zahlen |
| `--text-2` | `#958F87` | 6,2 zu 1 (auf `--bg-5` noch 4,7 zu 1) | Labels, Metadaten, unsichere Werte; die hellste erlaubte Farbe für kleinen Text (Mindestgröße 10 px) |
| `--text-faint` | `#6B665F` | 3,5 zu 1 | nur Schrift ab 24 px oder Dekoration, nie kleiner Text |
| `--text-ghost` | `#3C3834` | dekorativ | Deaktiviertes, Hilfslinien |

**Ecken** (gleiche Leuchtdichte, beide 6 zu 1 auf `--bg-0`)

| Token | Wert | Rolle |
|---|---|---|
| `--red` | `#FF4D3D` | rote Ecke: Linien, Marken, Zahlen, Ziffernblitz |
| `--red-dim` | `rgba(255, 77, 61, 0.14)` | Flächen der roten Ecke (Diagrammflächen, Auswahl) |
| `--blue` | `#3C8CFF` | blaue Ecke |
| `--blue-dim` | `rgba(60, 140, 255, 0.14)` | Flächen der blauen Ecke |

**Akzent** (genau einer, sparsam: Hauptaktion, aktiver Tab, Abzeichen, Fokusring)

| Token | Wert | Rolle |
|---|---|---|
| `--gold` | `#C9A55A` | Gürtelgold: Hauptknopf, aktiver Tab, Abzeichen |
| `--gold-hover` | `#D9BA76` | Hover |
| `--gold-dim` | `rgba(201, 165, 90, 0.08)` | Hintergrund aktiver Elemente |
| `--gold-text` | `#0B0A09` | Text auf Gold |

**Signale** (nur in ihrem Zusammenhang)

| Token | Wert | Nur für |
|---|---|---|
| `--live` | `#F1EEE8` mit pulsierendem Ring | Livepunkt neben „LIVE“ (bewusst nicht rot, um nicht mit der roten Ecke zu verwechseln) |
| `--pos` | `#6FD98A` | Gewinn, bestandene Messlatte |
| `--neg` | `#E0557A` | Verlust, gerissene Messlatte; immer mit Minuszeichen oder Text, nie neben Kämpferdaten |
| `--warn` | `#E8A33A` | Warnungen, Countdown unter 60 s, Marktsperre |

Regeln: Kein Grün und Rot außerhalb der Signale. Ecken und Signale nie im selben Element. Neue Farben nur über dieses Dokument.

## 4. Schrift

- **Archivo** (variable Breite und Stärke) für Überschriften, Knöpfe, Tabs und Fließtext.
- **Martian Mono** für alle Zahlen, Labels, Zeiten, Kennungen. Überall `font-variant-numeric: tabular-nums slashed-zero`.

| Stil | Schrift | Größe | Einstellungen | Einsatz |
|---|---|---|---|---|
| `display-xl` | Archivo | clamp(52px, 8vw, 96px) | wdth 62, wght 900, Versalien, Zeilenhöhe 0,8, Laufweite −0,035em | Kämpfernamen im Kopf öffentlicher Seiten |
| `display-l` | Archivo | clamp(40px, 6vw, 72px) | wdth 62, wght 900, Versalien | Seitentitel |
| `display-m` | Archivo | clamp(28px, 3,4vw, 40px) | wdth 64, wght 900, Versalien | Kämpfernamen in Analyseansichten |
| `display-s` | Archivo | 24px | wdth 68, wght 900 | Abschnittstitel |
| `title` | Archivo | 16px | wdth 80, wght 700 | Panel und Tabellentitel |
| `button` | Archivo | 13px | wdth 76, wght 800, Versalien, Laufweite 0,04em | Knöpfe, Tabs |
| `body` | Archivo | 14px | wdth 100, wght 400, Zeilenhöhe 1,45 | Fließtext |
| `small` | Archivo | 12px | wdth 100, wght 400 | Hilfetexte |
| `hero-number` | Martian Mono | clamp(64px, 9vw, 120px) | wght 600 | Die eine große Zahl |
| `number` | Martian Mono | 14px | wght 600 | Werte in Tabellen und Statistiken |
| `label` | Martian Mono | 10px | wght 400, Versalien, Laufweite 0,14em, Farbe `--text-2` | Feldlabels, Spaltenköpfe |
| `meta` | Martian Mono | 11px | Versalien, Laufweite 0,1em, Farbe `--text-2` | Zeitstempel, Quellen |

## 5. Form, Linien, Raster, Dichte

- **Keine Radien, keine Schatten.** Kanten werden abgeschrägt: oben links und unten rechts, `--chamfer` 10 px für Knöpfe und Chips, `--chamfer-l` 16 px für Panels. Technik: das Element selbst wird nicht zugeschnitten; `::before` (Linienfarbe) und `::after` (Fläche, 1 px eingerückt) tragen denselben `clip-path`, der Fokus ist eine weitere zugeschnittene Ebene 2 px außerhalb in `--gold`. So bleiben Haarlinie und Fokus auch an den Schrägen sichtbar.
- **Haarlinien statt Flächen.** Bereiche trennen sich durch 1 px Linien (`--line`), nicht durch Kartenhintergründe.
- **Abstände** auf einem 4 px Raster: 4, 8, 12, 16, 24, 32, 48, 64. Dicht in Tabellen (Zeilenhöhe 32 px), luftig um die große Zahl.
- **Raster**: 12 Spalten auf dem Desktop, Rand 28 px; 4 Spalten auf dem Handy, Rand 16 px.
- **Breakpoints**: Handy unter 640 px, Tablet 640 bis 1039 px, Desktop ab 1040 px, breit ab 1440 px.
- **Linienstärken in Diagrammen**: Hauptlinie 2 px, Hilfslinien 1 px, Raster 1 px in `rgba(241, 238, 232, 0.06)`.
- **Icons**: eigener kleiner Satz, Linien mit 1,5 px Strich, 16 und 20 px, nie in Kästchen, nie als Dekoration.

## 6. Bewegung

- Ein Easing für alles: `--ease: cubic-bezier(0.22, 1, 0.36, 1)`; Dauer `--tick: 240ms`.
- **Ziffern rollen** in festen Ziffernbreiten (200 bis 300 ms), ohne Layoutverschiebung.
- **Blitzen, halten, abklingen**: Ändert sich ein Wert sprunghaft (Knockdown, großer Wahrscheinlichkeitssprung), blitzt die Zahl in der Farbe der betroffenen Ecke und hält etwa 1 s.
- Diagrammspitze, Wertmarke und Balken teilen sich dieselbe Interpolation.
- Kein Einblenden beim Scrollen, kein Hüpfen. `prefers-reduced-motion`: Werte springen ohne Animation.

## 7. Zahlen und Unsicherheit

- Zahlen stehen rechtsbündig in Tabellen, mit fester Ziffernbreite.
- **Sicher**: normale Darstellung in `--text`.
- **Geschätzt mit Spanne**: Wert in `--text`, Spanne in `--text-2`, etwa `23 ±3`; in Diagrammen als blasser Bereich um die Linie.
- **Unsicher** (Konfidenz unter Schwelle): gestrichelte Kontur, Wert in `--text-2`, Tooltip „Low confidence: counted as thrown only“.
- **Korrigiert von Hand**: kleiner goldener Punkt neben dem Wert, Tooltip mit Person und Zeit.
- **Fehlend**: Gedankenstrich ist verboten; stattdessen `n/a` in `--text-2` mit Grund im Tooltip.
- Prozent ohne Nachkommastelle in Übersichten, mit einer Nachkommastelle in Detailansichten.
- **Kampfergebnisse und Bestwerte nie farbig**: Sieg (W) als gefülltes Kästchen in `--bg-5` mit `--text`, Niederlage (L) als Kontur in `--text-2`, Unentschieden (D) gestrichelt, kein Kampf (NC) in `--text-ghost`. „Best“ und „Worst“ als Textlabels in `--text` und `--text-2`. Grün und Rot gehören an Kämpferdaten nie hin, weil Rot sonst wie die rote Ecke gelesen wird.

## 8. Datenvisualisierung

**Wahrscheinlichkeitskurve (Liveline)**
- Eine Linie in `--text`, 2 px, monotone Spline: die Siegwahrscheinlichkeit der roten Ecke.
- Fläche oberhalb der gestrichelten 50 % Mittellinie in `--red-dim`, unterhalb in `--blue-dim`: man sieht sofort, wer führt.
- Wertmarke an der Spitze (Pill mit abgeschrägten Kanten) mit beiden Prozentwerten.
- Marken: Rundenwechsel als senkrechte Haarlinie mit `R3` im Label Stil; Knockdown als Raute in der Farbe der Ecke, die niederschlug; Marktsperre als schraffiertes Band in `--warn` mit 20 % Deckkraft.
- Keine Kerzen, kein Volumen, kein Gitter dichter als 4 Linien.

**Rundenspiegel**
- Je Runde eine Spalte. Rot nach oben, Blau nach unten, Mittellinie dazwischen.
- Gefüllter Balken = gelandet, Kontur = geworfen; Jab und Power als zwei Stufen der Füllung.
- Aktive Runde hervorgehoben mit `--line-strong` Rahmen; Klick wählt die Runde im Video.

**Trefferraster** (statt Körpersilhouette)
- Matrix: Zeilen Kopf und Körper, Spalten Führhand und Schlaghand, je Zelle gelandet von geworfen und Trefferquote.
- Intensität als Füllung der Eckenfarbe (4 Stufen), Zahlen in Mono.

**Ringkarte**
- Draufsicht auf den Ring: Quadrat mit vier Pfosten, Mittelkreis gestrichelt.
- Aufenthalt je Ecke als Höhenlinien (Konturen, keine Heatmap Kleckse) in der Eckenfarbe.
- Umschalter: ganzer Kampf oder ausgewählte Runde.

**Druckband** (wer drückt gerade)
- Vorzeichenbehaftete Fläche über der Zeit: oberhalb Rot drückt, unterhalb Blau drückt.

**Ereigniszeitleiste unter dem Video**
- Zwei Spuren: Rot oben, Blau unten; Runden als Segmente mit Pausen als Lücken.
- Jeder Schlag ein Strich: Höhe = Wirkung, gefüllt = gelandet, Kontur = geblockt, blass = verfehlt.
- Knockdown als Raute, Clinch als graues Band, Korrektur als goldener Punkt.
- Abspielkopf als 1 px Linie in `--text`; Zoom per Mausrad, Ziehen zum Verschieben.

## 9. Komponenten

Jede Komponente hat alle Zustände: normal, Hover, Fokus (2 px Rahmen in `--gold`, 2 px Abstand, an abgeschrägten Kanten mitgeschrägt, siehe Abschnitt 5), aktiv, deaktiviert, lädt, leer, Fehler.

| Komponente | Beschreibung |
|---|---|
| Button primär | Gold Fläche, `--gold-text`, `button` Stil, abgeschrägt; nur eine pro Ansicht |
| Button sekundär | Haarlinienrahmen, Text `--text` |
| Button ruhig | nur Text, Unterstreichung bei Hover |
| Tabs | Text in `button` Stil; aktiver Tab mit 2 px Goldlinie unten |
| Segmentschalter | für Rundenwahl und Ansichtswechsel, Haarlinienrahmen, aktives Segment `--bg-5` |
| Chip / Tag | `--bg-4`, `meta` Stil, abgeschrägt |
| Eckenmarke | 3 px senkrechter Balken in Eckenfarbe vor dem Namen, kein gefülltes Badge |
| Eingabefeld, Auswahl, Suche | Unterlinie statt Kasten, Label über dem Feld im `label` Stil |
| Tabelle | dicht (32 px), Kopf im `label` Stil, klebender Kopf, Sortierung per Klick, Zeilenhover `--bg-3` |
| Panel | Haarlinienrahmen, abgeschrägt mit `--chamfer-l`, Titel im `title` Stil |
| Statistikblock | Label oben, Zahl darunter, optional Differenz in Eckenfarbe |
| Zahlenticker | rollende Ziffern mit fester Breite |
| Wahrscheinlichkeitsbalken | geteilter Balken Rot gegen Blau, Prozente an beiden Enden |
| Videoplayer | siehe Abschnitt 8, Bedienleiste unten in `--bg-1` |
| Toast | unten rechts, Haarlinie, verschwindet nach 5 s, Fehler bleiben bis geschlossen |
| Dialog / Seitenblatt | Desktop Dialog mittig, Handy Bottom Sheet; Abdunkelung `rgba(0,0,0,0.6)` |
| Ladezustand | Skelettlinien in `--bg-3`, kein Spinner außer in Knöpfen |
| Leerzustand | ein Satz, was fehlt, und die eine Aktion dazu; keine Illustration |
| Fehlerzustand | was passiert ist, was man tun kann, Kennung für den Support |
| Statuspunkt | Auftragsstatus des Backends (`queued`, `running`, `succeeded`, `failed`, `cancelled`) plus `live`, immer mit übersetztem Text, nie nur Farbe |

## 10. Texte und Ton

- Englisch als Standard, Deutsch umschaltbar. Texte kurz, sachlich, boxkundig.
- Begriffe: Thrown, Landed, Jab, Power, Head, Body, Round, Knockdown, Clinch, Corner, Red, Blue, Win probability, Method, Distance.
- Gute Beispiele: „Red lands 41 % of power punches“, „Round 7: Blue outlanded 18 to 9“, „No video linked to this bout yet“.
- Verboten: Floskeln aus Abschnitt 2, Ausrufezeichen, „AI“ als Verkaufsargument.

## 11. Zugänglichkeit

- Text mindestens 4,5 zu 1, große Schrift und Bedienelemente mindestens 3 zu 1.
- Fokus immer sichtbar; alles per Tastatur bedienbar; Reihenfolge folgt dem Lesefluss.
- Farbe nie als einziges Signal: Ecken tragen immer auch „Red“ und „Blue“ beziehungsweise den Namen, Status immer auch Text.
- Diagramme haben eine Textalternative (Zusammenfassung plus Tabelle auf Wunsch).

---

## 12. Ansichten

Gliederung nach Bauabschnitten im Scope. Jede Ansicht nennt das zugehörige Feature (F) aus dem Scope.

### Rahmen

**12.0 App Rahmen** (F6, F7)
- Desktop: schmale Navigationsleiste links (Icons plus Text bei Hover): Bouts, Fighters, Data, Models, Admin. Oben rechts: Suche (Kämpfer, Kämpfe), Sprache EN/DE, Nutzermenü.
- Handy: untere Leiste mit denselben Einträgen, Suche als Vollbild.
- Kein Logo in Riesengröße; Wortmarke „BOXINGGPT“ in `display-s` oben links.

### Slice 1: Durchstich (intern)

**12.1 Anmeldung** (F7)
- Zweck: Einladung annehmen und anmelden.
- Inhalt: Wortmarke, ein Satz („Invite only. Sign in to continue.“), Knopf „Continue with Google“ (primär), Knopf „Use passkey“ (sekundär, für alle, die schon einen Passkey angelegt haben).
- Aufbau: links eine ruhige Fläche in `--bg-1` mit einer Haarlinienzeichnung des Rings in Draufsicht (kein Bild aus fremden Kampfvideos), rechts das Formular; auf dem Handy nur das Formular.
- Zustände: Konto nicht eingeladen („This account has no invite.“), Passkey nicht gefunden, Fehler beim Anbieter (allgemeiner Text mit Anfragekennung).

**12.1b Einladung annehmen** (F7)
- Erreichbar nur über den Einladungslink. Inhalt: Wortmarke, „You were invited to BoxingGPT.“, Knopf „Continue with Google“.
- Ohne gültiges Ticket: „This page only works with an invite link.“ und kein Formular.

**12.1c Konto** (F7)
- Name und Mail (nur lesen), Abschnitt „Passkeys“ mit „Add passkey“ und Liste vorhandener Passkeys, Knopf „Sign out“.

**12.2 Bouts (Kampfliste)** (F9)
- Zweck: Alle Kämpfe mit Video und Analysestand sehen, neuen Kampf hochladen.
- Inhalt je Zeile: Datum, Rot (Name, Bilanz), Blau (Name, Bilanz), Regelwerk (Pro, Amateur), Ergebnis, Videostatus, Analysestatus mit Fortschritt, Prognose Rot in Prozent.
- Aufbau: Kopf mit Titel „Bouts“, Filter (Status, Profi oder Amateur, Zeitraum), Hauptknopf „Upload video“. Darunter die dichte Tabelle, keine Karten.
- Zustände: leer („No bouts analysed yet. Upload a fight video to start.“), Analyse läuft (Fortschrittsbalken in der Zeile), Analyse fehlgeschlagen (Grund und „Retry“).
- Handy: Zeilen als zweizeilige Einträge (Namen oben, Status und Prozent unten).

**12.3 Upload und Zuordnung** (F9, F8)
- Zweck: Video hochladen und einem Kampf aus der Datenbank zuordnen.
- Schritt 1: Datei wählen oder ziehen; Anzeige von Dauer, Auflösung, Bildrate nach dem Einlesen.
- Schritt 2: Kampf suchen (Namen beider Kämpfer, Datum) oder neuen Kampf anlegen; Regelwerk.
- Nach der Analyse, falls nötig: Ecken bestätigen mit je drei Bildausschnitten beider Kämpfer, vorgeschlagenem Namen und Ecke; ein Klick bestätigt, ein Klick tauscht (Spec 0004a).
- Schritt 3: Zusammenfassung und „Start analysis“.
- Zustände: Upload läuft (Fortschritt, abbrechbar), Datei ungeeignet (Grund), Kampf nicht gefunden (anlegen).

**12.4 Kampfanalyse (Kernansicht)** (F9, F10; erweitert durch F16 bis F22, F25, F26)
- Zweck: Einen Kampf verstehen: Video, Schläge, Runden, Prognose.
- Kopf: links Rot (Eckenmarke, Name in `display-m`, Bilanz in Mono), rechts Blau gespiegelt; Mitte: Datum, Ort, Regelwerk, Ergebnis. Darunter der Wahrscheinlichkeitsbalken vor dem Kampf („Pre fight: Red 58 %“).
- Hauptbereich Desktop: links das Video (16:9) mit Ereigniszeitleiste darunter; rechts ein Panel mit Tabs: „Rounds“ (Rundenspiegel plus Tabelle je Runde), „Strikes“ (Trefferraster, ab Slice 4), „Ring“ (Ringkarte, ab Slice 4), „Forecast“ (Wahrscheinlichkeitskurve, ab Slice 5), „Corrections“ (ab Slice 4).
- Slice 1 Umfang: nur „Rounds“ mit geworfenen Schlägen je Runde und Kämpfer; Trefferspalten erscheinen erst, wenn das Treffermodell da ist (bis dahin nicht angezeigt statt leer).
- Bedienung: Klick auf eine Zahl oder Marke springt im Video; Rundenwahl synchronisiert Video, Zeitleiste und Panel; Tastatur siehe Spec 0001d AC-3.
- Zustände: Analyse läuft (Video spielbar, Zahlen erscheinen nach und nach mit Status), Video fehlt, Analyse fehlgeschlagen, Ecken unbestätigt (Zahlen nur je Ecke, Hinweis mit Knopf „Confirm corners“).
- Zeitleiste: Abschnittsarten als schmales Band (Ringansicht, Wiederholung, Publikum), Runden, Knockdowns; Abschnitte und Runden lassen sich von Hand richtigstellen.
- Handy: Video oben fixiert, darunter Tabs als Segmentschalter, Zeitleiste vereinfacht (nur Runden und Knockdowns).

**12.5 Fighters (Kämpferliste intern)** (F8, F22)
- Inhalt je Zeile: Name, Profi oder Amateur, Gewichtsklasse, Bilanz (S, N, U, KO), Rating mit Unsicherheit, letzter Kampf, Anzahl analysierter Kämpfe, Verifikationsstufe (nie ein Quellenname, Spec 0003).
- Filter: Profi oder Amateur, Gewichtsklasse, Land, „has analysed bouts“.
- Zustände: Konflikte vorhanden (Hinweis mit Link zur Prüfliste).

**12.6 Kämpferprofil intern** (F22, F10, F23)
- Kopf: Porträt (nur echte, freigegebene Fotos vom Kämpfer oder Veranstalter, sonst ein Monogramm aus den Initialen, nie ein generischer Avatar), Name in `display-m`, Spitzname, Land, Gewichtsklasse, Auslage, Größe, Reichweite, Alter oder „age unknown“; Bilanz groß in Mono; Rating mit Spanne.
- Abschnitte: „Form“ (letzte 10 Kämpfe als Ergebnisleiste), „Career stats“ (Statistikblöcke: Output pro Runde, Trefferquote Jab und Power, kassiert pro Runde, Defensive), „By round“ (Leistung nach Rundennummer als Linie), „Best and worst rounds“ (Liste mit Sprung ins Video), „Bouts“ (Tabelle), „Data quality“ (Vertrauensstufe und Markierung „disputed“ je Angabe, ohne Quellen).
- Zustände: keine analysierten Kämpfe (nur Bilanzdaten, Hinweis).

**12.7 Data: Import** (F8, F11)
- Zweck: Importläufe und Konflikte überblicken.
- Inhalt: Liste der Läufe (neutraler Name wie „Profile refresh“, Zeit, Dauer, Status, neue, geänderte, unveränderte, übersprungene Datensätze, Hinweise nach Code), Abrufstand je Anschluss (pausiert bis, Grund, offene Abrufe je Tiefe), Prüfliste mit Widersprüchen (Feld, Wert A mit Stufe, Wert B mit Stufe, Vorschlag) und Abgleichsvorschlägen (beide Kämpfer nebeneinander mit Belegen und Punktwert); Auflösen, Zusammenführen oder Ablehnen per Auswahl mit Begründung.
- Regel: nie Quellennamen, Quelladressen oder Fundstellen (Entscheidung vom 29.10.2026, Spec 0003).

**12.8 Admin** (F7)
- Slice 1: Nutzerliste mit Name, Mail, Rolle (jetzt alle Admin), zuletzt aktiv; nur lesen, ruhig, tabellarisch.
- Später (Spec I): Einladungen verschicken, Rollen ändern, Einstellungen. Bis dahin Einladungen über das Clerk Dashboard.

### Slice 2: Daten verbreitern

**12.9 Data: Videosuche** (F12)
- Je Kampf die gefundenen Videos: Vorschaubild (aus unserem Speicher), Titel, Dauer, Auflösung, Bildrate, Zuordnungswert, Art (Kampf, Abend, Zusammenschnitt), Status mit Grund, Hinweis „youth“ falls Jugendkampf, Hinweis „suspect“ nach der Nachprüfung. Kanal, Link und Rechteinhaber erscheinen nie (Quellen nur intern, Spec 0003 und 0006a).
- Kopfzeile: belegter Speicher gegen Budget, Pausen je Plattform.
- Aktionen: jetzt suchen, zuordnen, verwerfen mit Grund, Link hinzufügen, löschen (nur Admin, mit Bestätigung, entfernt alle Kopien).
- Zustände: noch nicht gesucht, Suche läuft, keine Treffer, Plattform pausiert, Speicher voll.

**12.10 Data: Vergleichsdaten** (F13)
- Je Kampf: veröffentlichte Schlagzahlen je Runde und Anbieter, Punktzettel je Richter, Knockdowns und Abbruch mit Zeit, Schlussquoten, jeweils mit Vertrauensstufe, ohne Quelle; fehlende Werte als `n/a` mit Grund, noch nicht gesuchte als „unchecked“.

### Slice 3: Lernen und Messen

**12.11 Labeling Status** (F14)
- Übersicht des Markierens: Runden je Stand (ausgewählt, markiert, in Prüfung, geprüft), Kontrollmenge, offene Prüfaufgaben in Label Studio, Leitfadenversion, Übereinstimmung Claude gegen dich je Merkmal (ist ein Schlag, Hand, Technik, Ziel, Ergebnis, Wucht) mit Änderungsanteil, Intervall und Status (`ok`, `inconclusive`, `weak`, `insufficient` und die Stufen danach) als Tabelle mit Ampel nur über Text und Zahlen; dazu das Alter des Stands (Spec 0006b).

**12.12 Models (Messstand)** (F15, F27)
- Liste der Modellversionen: Name, Version, Datum, Datenversion, Messlatten bestanden oder gerissen (`--pos` und `--neg` mit Text).
- Detail einer Version: Schlagzahl gegen veröffentlichte Zahlen (Streudiagramm mit Diagonale), Anteil Runden innerhalb ±15 %, Wucht Messlatte (Rang des Knockdown Schlags), Kalibrierkurven der Prognosen je Kampfphase, Vergleich zur Vorversion.

### Slice 4: Analyse vertiefen

Erweitert 12.4 um die Tabs „Strikes“, „Ring“, „Corrections“ und die volle Zeitleiste.

**12.13 Strikes Tab** (F17, F18)
- Trefferraster, Verteilung der Techniken (Jab, Cross, Hook, Uppercut, Overhand) je Kämpfer als gespiegelte Balken, Wirkungsverteilung (stärkste 10 Schläge mit Sprung ins Video).

**12.14 Ring Tab** (F20)
- Ringkarte, Zeit in Ringmitte und an den Seilen, Druckband, Distanzverlauf.

**12.15 Corrections Tab und Korrekturverlauf** (F21)
- Ausgewähltes Ereignis bearbeiten (Ecke, Typ, Ziel, Ergebnis, Zeit); Liste aller Korrekturen mit Person, Zeit, alt und neu; Rückgängig je Korrektur.

### Slice 5: Prognose vertiefen

**12.16 Forecast Tab: vor dem Kampf** (F23, F24)
- Die große Zahl: Siegwahrscheinlichkeit Rot und Blau, Unentschieden klein darunter.
- Methode: drei Zeilen je Kämpfer (KO/TKO, Decision, other) als Balken.
- Runde des Abbruchs: Verteilung über die Runden als Balken, „goes the distance“ als eigener Balken.
- „Why“: die fünf wichtigsten Einflussgrößen in Worten mit Richtung (etwa „Red lands 9 more power punches per round on average“).

**12.17 Forecast Tab: Kampfverlauf** (F26)
- Wahrscheinlichkeitskurve (Sieg Rot, Unentschieden, Sieg Blau) synchron zum Video, Marktstatus als Band (offen, gesperrt mit Grund: Knockdown, Unterbrechung, keine Daten, von Hand), Knockdowns und Rundengrenzen als Marken. Der Abspielkopf im Video steuert die Kurve. Hinweis `unvalidated`, solange das Modell den Prüfstand nicht bestanden hat (Spec 0007a).

**12.18 Rundenwertung** (F25)
- Je Runde unsere Wertung (10 zu 9 usw.) neben den offiziellen Punktzetteln der Richter, Abweichungen markiert, Summe unten.

### Slice 6: Ganze Abende

**12.19 Abendansicht** (F28)
- Lange Zeitleiste des ganzen Abends mit erkannten Kämpfen als Blöcke, darunter die Kampfkarte; Zuordnung per Ziehen korrigierbar; Unsicheres gestrichelt.

### Slice 7: Live

**12.20 Livekontrolle** (F29 bis F31)
- Für uns oder den Veranstalter. Oben: „LIVE“ mit Livepunkt, Verzögerung der Verarbeitung in Sekunden, Sender verbunden, Bilder je Sekunde, Bitrate, „Eingang offline“ bei Ausfall (Spec 0008).
- Sitzung: QR Code und Link für die Kameraseite (wahlweise ohne Sicherung), Adresse für Encoder, Prüfliste des Aufbaus, Knöpfe „Live gehen“, „Kampf beginnt“ (Kampf aus der Karte), „Kampf vorbei“, „Sitzung beenden“; Vorschau per WebRTC mit weniger als einer Sekunde Verzögerung.
- Mitte: Video mit Livezeitleiste, rechts die Wahrscheinlichkeitskurve live und der aktuelle Marktstatus groß.
- Unten: Ereignisfeed (neueste oben), jedes Ereignis korrigierbar mit einem Klick, Sperrgrund bei Sperre, Liste der Sperren dieses Kampfes, Knopf „Lock“ zum Sperren von Hand (Aufheben nur für eigene Sperren von Hand). Rundenpausen bleiben offen (Spec 0007b).
- Zustände: Signal verloren (Markt automatisch gesperrt, deutlicher Hinweis in `--warn`), Verzögerung über Schwelle.

**12.21 Kameraseite im Handybrowser** (F32, keine App, Spec 0008c)
- Setup: Kamerabild im Querformat mit Rahmen „ring in frame“, Prüfliste live (Ring vollständig, Höhe und Winkel, 1080p 60 fps, Akku über Schwelle, Speicher frei, Gerät ruhig); Startknopf erst aktiv, wenn alles erfüllt.
- Aufnahme: Bildschirm gedimmt, oben Zeit, Livestatus, Upload oder Streamqualität; Stopp mit Bestätigung.
- Nach der Aufnahme: „Sicherung hochladen“ mit Fortschritt; der Bildschirm bleibt dabei an, nach einem Neuladen geht es weiter.
- Grenzen des Browsers: Bildschirm muss an bleiben (die Seite hält ihn wach), Warnung, wenn die Seite in den Hintergrund gerät; Akkustand ist auf dem iPhone nicht sichtbar, deshalb Hinweis „Ladekabel anschließen“.

### Slice 8: Plattform (öffentlich)

**12.22 Öffentliches Kämpferprofil** (F35)
- Wie 12.6, aber öffentlich: Name in `display-xl`, Bilanz, Rating, Statistiken, beste und schlechteste Runden mit kurzen Clips, kommende Kämpfe. Keine internen Quellenhinweise, keine Korrekturen.
- Suchmaschinen: Titel und Beschreibung je Kämpfer, Vorschaubild mit Name und Bilanz im Designsystem.
- Jugendkämpfer: erscheinen wie alle anderen (Entscheidung vom 29.10.2026); nur Märkte und Wetten gibt es für ihre Kämpfe nicht. Datenschutzprüfung in Feature 34.

**12.23 Eventseite** (F36)
- Kopf: Eventname, Datum, Ort, Veranstalter; Kampfkarte als Liste (Hauptkampf oben) mit beiden Namen, Gewichtsklasse, Prognose; Status je Kampf (upcoming, live, result).
- Bei live: Hinweis und Sprung zum Stream.

**12.24 Upcoming (Kalender)** (F36)
- Liste nach Datum gruppiert, Filter Profi oder Amateur, Land, Gewichtsklasse; keine Kalenderkacheln.

**12.25 Stream mit Livestatistik** (F37)
- Desktop: Video groß, rechts Livestatistik (Rundenspiegel live, Wahrscheinlichkeitsbalken, letzte Ereignisse). Handy: Video oben, Statistik als Tabs darunter.
- Bezahlschranke: Preis, was man bekommt, ein Knopf (Stripe Checkout); nach Bezahlung sofort Stream; Käufer sehen die Aufzeichnung 30 Tage (Spec 0010a).
- Wettschein seitlich (Desktop) oder als Blatt von unten (Handy) für Kämpfe mit Wettangebot (12.33).

**12.26 Konto und Rollen** (F33)
- Profil, Rolle (Fan, Kämpfer, Veranstalter), Profil oder Veranstalter suchen und beanspruchen auf drei Wegen (Nachweis hochladen, Code im Social Media Profil, Einladung eines Veranstalters annehmen), Status der Prüfung, offene Teilnahmeanfragen mit „Ja, ich nehme teil“ und „Nein“, eigene Angaben und Porträt (Kämpfer), „Konto löschen“ (Spec 0009a).

**12.27 Rechtliches** (F34)
- Datenschutz, Nutzungsbedingungen, Impressum als ruhige Textseiten im `body` Stil mit Inhaltsverzeichnis; Cookie Hinweis als schmale Leiste unten, nicht als Vollbild, mit „Annehmen“ und „Ablehnen“ gleich groß; „Cookie Einstellungen“ im Fuß (Spec 0009b).

**12.28 Kennzahlen** (F38, intern)
- Wenige Statistikblöcke (aktive Personen je Tag, Woche, Monat, neue Konten, Ansprüche, Zuschauer und Zuschauerminuten je Event, Wiederkehr als Wochenkohorten, meistbesuchte Seiten) mit Verlauf; keine Dekoration; eigene Zählung (Spec 0009e).

### Slice 9: Wettanbindung (intern und Partner)

**12.29 Partnerkonsole** (F39)
- Zugangsschlüssel verwalten (einmal im Klartext, Drehen mit 24 Stunden Übergang, Sperren), gebuchte Produkte, Feedstatus (verbunden, Nachrichten pro Minute, letzte gesendete Nummer je Kampf), Dokumentation des Formats, Testkanal (Spec 0010b, nur intern).

**12.30 Integritätsmonitor** (F40)
- Liste auffälliger Kämpfe mit Grund, Schweregrad (Text plus `--warn`), Belegstellen im Video, Status der Prüfung.

**12.31 Erlösaufteilung** (F41)
- Je Event: Einnahmen nach Quelle, Aufteilung Plattform, Veranstalter, Kämpfer, nachvollziehbar mit Rechenweg und Status (berechnet, freigegeben, ausgezahlt, zurückgehalten); Gewinn und Verlust in `--pos` und `--neg`; Veranstalter sehen ihre Events, Kämpfer ihre Zeilen im Konto (Spec 0010d).

**12.32 Live now** (F37, F36; öffentlich, auf Wunsch des Projektinhabers ergänzt)
- Zweck: alle gerade laufenden Kämpfe auf einen Blick, getrennt nach Profi und Amateur.
- Oben der wichtigste Livekampf groß: beide Namen, Runde und Zeit, Siegwahrscheinlichkeit als große Zahl mit Kurve, Kennzahlen der laufenden Runde, Knopf „Watch live“.
- Darunter zwei Spalten „Pro“ und „Amateur“: je Kampf Event, Runde und Zeit, beide Namen, Wahrscheinlichkeitsbalken; danach „Later today“ und „Just finished“.
- Hinweise unten: Profikämpfe mit Livestream; Jugendkämpfe erscheinen ohne Wettangebot.
- Handy: Segmentschalter Pro und Amateur, Liste darunter.

**12.33 Wetten auf der Liveseite** (F42, Spec 0010e)
- Auf der Liveseite (12.25, 12.32) direkt wetten: Märkte zum laufenden Kampf (Sieger, Methode, Runde, Rundengewinner), Quoten live, Wettschein seitlich am Desktop, als Bottom Sheet auf dem Handy, Bestätigung in zwei Schritten.
- Marktstatus sichtbar: bei Sperre (Knockdown, Unterbrechung, Signalverlust) Quoten ausgegraut mit Grund in `--warn`, keine Annahme.
- Die Wette nimmt der Wettpartner über unsere Partnerschnittstelle an (zuerst das eigene Wettsystem auf Solana mit USDC); vor der ersten Wette Wallet verbinden und Berechtigung beim Partner prüfen (Alter, Standort); vor jeder Unterschrift die entschlüsselten Werte (Einsatz, Token, Empfänger); Jugendkämpfe haben nie Märkte.

---

## 13. Prüfliste vor jeder Übergabe

- [ ] Nichts aus der Bannliste (Abschnitt 2)
- [ ] Nur Farben aus Abschnitt 3, keine festen Werte im Code
- [ ] Alle Zahlen in Martian Mono mit tabellarischen Ziffern
- [ ] Eine große Zahl, eine Hauptaktion pro Ansicht
- [ ] Unsicherheit sichtbar (Abschnitt 7)
- [ ] Alle Zustände gestaltet: lädt, leer, Fehler, deaktiviert
- [ ] Handy Ansicht geprüft
- [ ] Kontrast, Fokus und Tastatur geprüft (Abschnitt 11)
- [ ] Texte englisch und deutsch, ohne Floskeln
