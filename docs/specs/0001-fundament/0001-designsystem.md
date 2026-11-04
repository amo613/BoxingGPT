# 0001d. Designsystem und Oberfläche

## Summary

BoxingGPT bekommt ein eigenes, dunkles Designsystem nach dem Vorbild deines TikTok Projekts: warmes Fast Schwarz, Haarlinien statt Flächen, abgeschrägte Kanten, Archivo und Martian Mono, die rote und die blaue Ecke als gleichwertige Seitenfarben und Gürtelgold als einziger Aktionsakzent. Gebaut wird mit Tailwind CSS 4 und eigenen Komponenten, ohne Komponentenbibliothek. Die vollständige Gestaltung jeder Ansicht steht in [docs/design.md](../../design.md); daraus erzeugt Claude Design die Entwürfe.

## Requirements

**User stories**:
- Als Nutzer will ich Zahlen, Videos und Prognosen auf einen Blick erfassen, ohne dass die Oberfläche wie eine generische KI App aussieht.
- Als Entwickler will ich Farben, Schrift und Abstände an genau einer Stelle ändern.

**Acceptance criteria**:
- **AC-1**: Alle Gestaltungswerte sind einmal in `web/app/tokens.css` im Tailwind 4 Block `@theme` definiert (Farben als `--color-*`, Abstände als `--spacing-*`, Schriften als `--font-*`, Breakpoints als `--breakpoint-*`). Außerhalb von `tokens.css` gibt es keine Farbwerte und keine Abstände außerhalb der Skala; Stylelint (`color-no-hex`, `color-named: never`) und eine ESLint Regel gegen Farbwerte in TSX prüfen das in CI. Koordinaten in SVG Diagrammen sind davon ausgenommen.
- **AC-2**: Die Grundkomponenten aus design.md Abschnitt 9 existieren mit allen Zuständen (normal, Hover, Fokus sichtbar, aktiv, deaktiviert, lädt, leer, Fehler) und sind auf der internen Übersichtsseite `/dev/components` sichtbar.
- **AC-3**: Der Videoplayer zeigt Ereignismarken je Ecke auf einer Zeitleiste; ein Klick springt genau auf das Bild des Ereignisses; Pfeiltasten gehen genau ein Bild vor oder zurück; weitere Tasten: Leertaste, J, K, L, Geschwindigkeit.
- **AC-4**: Liveline ist als eigener Code übernommen (MIT Lizenz beigelegt, eigene Änderungen markiert), bekommt ein vollständiges Farbschema aus den Tokens, eine geteilte Fläche (oberhalb 50 % rot, unterhalb blau) und Marken für Rundenwechsel, Knockdowns und Marktsperren; die Zeichenfläche hat eine Textbeschreibung und eine Tabelle zum Aufklappen.
- **AC-5**: Die festen Diagramme (Rundenspiegel, Trefferraster, Ringkarte) sind eigene SVG Komponenten in derselben Bildsprache und zeigen echte Daten, Lade und Leerzustand.
- **AC-6**: Alle Texte kommen aus Übersetzungsdateien, Englisch als Standard, Deutsch umschaltbar ohne vollständiges Neuladen; Zahlen und Datum folgen der gewählten Sprache.
- **AC-7**: Kleiner Text erreicht auf jedem Hintergrund mindestens 4,5 zu 1, große Schrift und Bedienelemente 3 zu 1; Fokus ist auf jeder Komponente sichtbar, auch an abgeschrägten Kanten; alles ist per Tastatur bedienbar; `prefers-reduced-motion` schaltet Animationen ab. Automatisch geprüft mit axe über Playwright auf `/dev/components`.
- **AC-8**: Keine Ansicht enthält ein Muster der Bannliste aus design.md Abschnitt 2; die Prüfliste in design.md Abschnitt 13 ist für jede gebaute Ansicht abgehakt.

## Decision

**Chosen option**: Tailwind CSS 4 mit eigenen Tokens und eigenen Komponenten, keine Komponentenbibliothek; Liveline für Livekurven; eigene SVG Diagramme; eigener Videoplayer auf dem Browser Video Element; nur dunkles Theme.

| Thema | Entscheidung | Kurz warum |
|---|---|---|
| Styling | Tailwind CSS 4, Tokens in `@theme` mit Tailwind Namensräumen (etwa `--color-bg-0` ergibt `bg-bg-0`); design.md nutzt die kurzen Namen (`--bg-0`) als Vokabular | Entscheidung: shadcn sieht überall gleich aus |
| Theme | Nur dunkel | Ein Theme richtig, Video und Zahlen wirken darauf am besten |
| Farben | Rot `#FF4D3D` und Blau `#3C8CFF` (gleiche Helligkeit), Akzent Gürtelgold `#C9A55A`, kleinster Text in `--text-2 #958F87` | Ecken wie im Boxen, Akzent kollidiert mit nichts, Kontrast auch auf hellen Flächen |
| Schriften | Archivo und Martian Mono über `next/font/google` mit `axes: ['wdth']` (sonst fehlt die Breitenachse) | Bewährt im TikTok Projekt, Plakatcharakter, tabellarische Ziffern |
| Breakpoints | `--breakpoint-sm: 640px`, `--breakpoint-lg: 1040px`, `--breakpoint-xl: 1440px`; `md` und `2xl` abgeschaltet | Passt zu design.md statt zu den Tailwind Standards |
| Abgeschrägte Kanten | Element ohne eigenen Zuschnitt; `::before` (Linienfarbe) und `::after` (Fläche, 1 px eingerückt) tragen denselben `clip-path`; der Fokus ist eine weitere zugeschnittene Ebene 2 px außerhalb in Gold | `clip-path` auf dem Element selbst würde Rahmen und Fokusring abschneiden |
| Livekurven | Liveline (MIT), eingebettet wie im TikTok Projekt; Farben einmal beim Einbinden aus den CSS Variablen gelesen (`getComputedStyle`) und als vollständiges Farbschema übergeben, nicht über die eingebaute Ableitung aus einer Farbe | Die eingebaute Ableitung setzt feste Grün und Rottöne |
| Feste Diagramme | Eigene SVG Komponenten, Rechenhilfen aus `d3-scale` und `d3-shape` (nur Mathematik) | Kein Bibliothekslook, volle Kontrolle |
| Videoplayer | Browser `<video>`, eigene Zeitleiste, `requestVideoFrameCallback` für die Bildzeit, später `hls.js` für Livestreams; das Video lädt direkt vom Backend | Volle Kontrolle über Marken und Bildgenauigkeit |
| Bildschritt | `pause()`, dann `currentTime = (round(mediaTime × fps) ± 1 + 0,5) / fps`, mit `fps = fps_num / fps_den` aus `media_asset` | Einfaches Addieren von `1 / fps` landet durch Rundung oft auf demselben Bild |
| Übersetzung | `next-intl`: interne Seiten unter `/(app)` mit Sprache aus dem Cookie `NEXT_LOCALE`; spätere öffentliche Seiten unter `/(public)/[locale]` mit Sprache in der Adresse (Spec I); Umschalten über `router.refresh()` | Interne Seiten brauchen keine Sprachadressen, öffentliche schon (Suchmaschinen) |
| Icons | Eigener kleiner Satz aus Linienicons (1,5 px Strich), ungefähr 20 Stück | Die üblichen Iconsätze sind ein Erkennungszeichen generischer KI Apps; bei so wenigen Icons lohnt der Eigenbau |

Runner up: Mantine (viele fertige Bausteine), verworfen wegen Einheitslook und eigenem Styling System.

**Implementation skills**: `tailwind-design-system` (`wshobson/agents`, `~/.claude/skills/tailwind-design-system/`) · `vercel-react-best-practices` (`vercel-labs/agent-skills`, `~/.claude/skills/vercel-react-best-practices/`) · `vercel-composition-patterns` (`vercel-labs/agent-skills`, `~/.claude/skills/vercel-composition-patterns/`) · `nextjs-turbopack` (`affaan-m/ecc`, `~/.claude/skills/nextjs-turbopack/`) · `playwright-cli` (`microsoft/playwright-cli`, `~/.claude/skills/playwright-cli/`) · `vitest` (`antfu/skills`, `~/.claude/skills/vitest/`)

## Feature design

Die Gestaltung (Tokens, Typografie, Komponenten, Diagramme, alle Ansichten) steht vollständig in [docs/design.md](../../design.md). Dieses Teilspec legt fest, wie sie gebaut wird.

**Value sourcing**

| Aktion | Wert | Quelle |
|---|---|---|
| Jede Ansicht | Farben, Schriften, Abstände | `web/app/tokens.css` (Werte aus design.md Abschnitt 3 bis 6) |
| Jede Ansicht | Sprache | Cookie `NEXT_LOCALE` (Wahl im Umschalter); ohne Wahl Englisch |
| Jede Ansicht | Zahlen und Datumsformat | `Intl` mit `en-US` oder `de-DE` je Sprache |
| Jede Ansicht | Texte | `web/messages/en.json`, `web/messages/de.json` |
| Videoplayer | Bildrate, Dauer, Adresse | `GET /api/v1/media/{id}` (`fps_num`, `fps_den`, `duration_s`, `url`) |
| Videoplayer | aktuelle Bildzeit | `requestVideoFrameCallback` (`mediaTime`) |
| Videoplayer | Ereignismarken | Ereignis API des Backends (Format in Spec B und D); bis dahin leere Zeitleiste |
| Liveline | Farben | CSS Variablen aus `tokens.css`, einmal beim Einbinden gelesen |
| Liveline | Kurvenpunkte | Prognose API (Spec E und G); bis dahin Beispieldaten nur auf `/dev/components` |
| Feste Diagramme | Rundenwerte, Treffer, Positionen | Statistik API (Spec D und E); bis dahin Beispieldaten nur auf `/dev/components` |

**Configuration required**: keine.

**Critical test scenarios**:
- Happy path: Übersichtsseite zeigt jede Komponente in jedem Zustand, axe meldet keinen Verstoß, verifies **AC-2**, **AC-7**.
- Failure case: eine Komponente mit Farbwert im TSX lässt ESLint in CI scheitern, verifies **AC-1**.
- Videoplayer: Klick auf eine Marke landet auf dem richtigen Bild; zehnmal Pfeil rechts ergibt genau zehn Bilder weiter, verifies **AC-3**.
- Fokus: Tabulator über eine abgeschrägte Schaltfläche zeigt den vollständigen goldenen Fokusrahmen, verifies **AC-7**.
- Sprache: Umschalten auf Deutsch ändert Texte und Zahlenformat ohne vollständiges Neuladen, verifies **AC-6**.

## Build plan

1. Tokens in `@theme`, Schriften mit Breitenachse, Breakpoints, Stylelint und ESLint Prüfung, satisfies **AC-1**
2. Grundkomponenten inklusive Kantentechnik und Fokus, alle Zustände, Übersichtsseite `/dev/components`, axe Prüfung, satisfies **AC-2**, **AC-7**, **AC-8**
3. Übersetzung Englisch und Deutsch, Zahlen und Datumsformat, satisfies **AC-6**
4. Videoplayer mit Ereigniszeitleiste, Bildschritt und Tastatursteuerung, satisfies **AC-3**
5. Liveline übernehmen, Farbschema aus Tokens, geteilte Fläche, Marken, Textalternative, satisfies **AC-4**
6. Feste Diagramme (Rundenspiegel, Trefferraster, Ringkarte), satisfies **AC-5**
7. Prüfliste aus design.md auf alle gebauten Ansichten anwenden, satisfies **AC-8**

Schritt 1 kommt vor dem internen Zugang (die Anmeldeseite braucht die Tokens), Schritte 2 bis 7 danach.

## Consequences

**Positive**: Eigenständiger Look, Tokens an einer Stelle, Diagramme und Video sprechen dieselbe Sprache.
**Negative / tradeoffs**: Mehr Eigenbau als mit einer Bibliothek (Dialoge, Auswahlfelder, Tabellen, Icons); Barrierefreiheit müssen wir selbst sicherstellen; die geteilte Fläche in Liveline ist neuer Zeichencode.
**Neutral**: Liveline als eigener Code heißt, Updates aus dem Original übernehmen wir von Hand.

## Follow-up

- [ ] Für zugängliche Grundbausteine ohne Optik (Dialog, Auswahl, Menü) eine kopflose Bibliothek prüfen (zum Beispiel React Aria oder Radix Primitives), damit Tastatur und Screenreader nicht selbst gebaut werden müssen.
