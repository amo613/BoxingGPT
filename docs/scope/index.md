# Scope: BoxingGPT

BoxingGPT macht aus normalen Kampfvideos (Upload, später live) Kampfdaten auf Ebene einzelner Schläge für beide Boxer und rechnet daraus kalibrierte Prognosen vor und während des Kampfes. Für Analysten, später für Veranstalter, Kämpfer, Fans und einen lizenzierten Wettpartner; zuerst Amateure, Profis von Anfang an mit drin. Grundlage: [Konzept](../concept/boxinggpt-konzept.md).

**Build approach:** Tracer Bullet (zuerst ein dünner, echter Weg durch alle Schichten, danach wird jede Stufe einzeln dicker).
**Workflow:** Beta (nach `/develop`: `/check verify`, dann `/test`). Features mit Geld, Wetten, Datenfeed, Konten oder Datenschutz tragen `· GA` und bekommen zusätzlich `/check review` und `/document`.
**Specs:** 10 gemeinsame Specs (A bis J), jedes deckt eine Gruppe zusammengehöriger Features ab; alle 41 Features bleiben einzeln bestehen (deine Entscheidung vom 28.10.2026: alles vorab festhalten, aber höchstens 10 Specs). Ein `/architect` Lauf schreibt ein Spec mit einem Abschnitt und Bauplan pro Feature und hakt alle Features der Gruppe ab. Ausnahme: die Projektregeln (Feature 2), die `/audit` aus dem echten Projekt erfasst. Reihenfolge der Specs siehe unten.

_Das sind Empfehlungen, damit der Bau geordnet bleibt, keine Pflicht. Du entscheidest, wann ein Feature `done` ist._

## At a glance

| # | Feature | Phase | Status |
|---|---------|-------|--------|
| 1 | Stack und Architektur | Foundation | in-progress |
| 2 | Coding Standards und Werkzeuge | Foundation | planned |
| 3 | Kampftaxonomie und Regelwerke | Foundation | in-progress |
| 4 | Datenmodell | Foundation | in-progress |
| 5 | ML Werkbank | Foundation | in-progress |
| 6 | Designsystem und Oberfläche | Foundation | in-progress |
| 7 | Interner Zugang | Slice 1 | in-progress |
| 8 | Kämpferdaten Import Deutschland | Slice 1 | in-progress |
| 9 | Kampfanalyse Durchstich | Slice 1 | in-progress |
| 10 | Erste Prognose vor dem Kampf | Slice 1 | in-progress |
| 11 | Kämpferdaten erweitern | Slice 2 | in-progress |
| 12 | Videosuche und Zuordnung | Slice 2 | in-progress |
| 13 | Öffentliche Vergleichsdaten | Slice 2 | in-progress |
| 14 | KI gestütztes Markieren | Slice 3 | in-progress |
| 15 | Messstand und Messlatten | Slice 3 | in-progress |
| 16 | Videovorverarbeitung | Slice 4 | in-progress |
| 17 | Schlagerkennung vollständig | Slice 4 | in-progress |
| 18 | Treffer und Wucht | Slice 4 | in-progress |
| 19 | Kampfereignisse | Slice 4 | in-progress |
| 20 | Defensive und Ringkontrolle | Slice 4 | in-progress |
| 21 | Korrekturen und Prüfpfad | Slice 4 | in-progress |
| 22 | Kampfstatistik und interne Profile | Slice 4 | in-progress |
| 23 | Kämpferrating mit Unsicherheit | Slice 5 | in-progress |
| 24 | Prognosemodell vor dem Kampf | Slice 5 | in-progress |
| 25 | Rundenwertung | Slice 5 | in-progress |
| 26 | Kampfverlauf Prognose | Slice 5 | in-progress |
| 27 | Kalibrierung und Rückblicktests | Slice 5 | in-progress |
| 28 | Abend in Kämpfe zerlegen | Slice 6 | in-progress |
| 29 | Liveeingang und Aufzeichnung | Slice 7 | in-progress |
| 30 | Liveanalyse in Echtzeit | Slice 7 | in-progress |
| 31 | Live Prognose und Marktsperren | Slice 7 | in-progress |
| 32 | Kamera App | Slice 7 | in-progress |
| 33 | Konten und Rollen | Slice 8 | in-progress |
| 34 | Rechtliches, Datenschutz und Altersgrenze | Slice 8 | in-progress |
| 35 | Öffentliche Kämpferprofile | Slice 8 | in-progress |
| 36 | Events und kommende Kämpfe | Slice 8 | in-progress |
| 37 | Zuschauerstreaming und Bezahlung | Slice 8 | in-progress |
| 38 | Produktkennzahlen | Slice 8 | in-progress |
| 39 | Datenfeed für Wettpartner | Slice 9 | in-progress |
| 40 | Integritätsmonitor | Slice 9 | in-progress |
| 41 | Erlösaufteilung | Slice 9 | in-progress |
| 42 | Wetten auf der Liveseite | Slice 9 | in-progress |

## Bereiche

| Bereich | Features | Stand |
|---|---|---|
| [Grundlagen](grundlagen.md) | 1 bis 6 | 0 von 6 fertig, 5 entworfen |
| [Daten](daten.md) | 8, 11, 12, 13 | 0 von 4 fertig, 4 entworfen |
| [Kampfanalyse](kampfanalyse.md) | 9, 14 bis 22, 28 | 0 von 11 fertig, 11 entworfen |
| [Prognose](prognose.md) | 10, 23 bis 27 | 0 von 6 fertig, 6 entworfen |
| [Live](live.md) | 29 bis 32 | 0 von 4 fertig, 4 entworfen |
| [Plattform](plattform.md) | 7, 33 bis 42 | 0 von 11 fertig, 11 entworfen |

## Specs

Empfohlene Reihenfolge für `/architect` (A bis E werden für den Durchstich in Slice 1 gebraucht, der Rest danach).

| Spec | Befehl | Features | Prüftiefe |
|---|---|---|---|
| A | `/architect Fundament` (erledigt: [0001](../specs/0001-fundament/index.md)) | 1 Stack und Architektur, 5 ML Werkbank, 6 Designsystem und Oberfläche, 7 Interner Zugang | Beta |
| B | `/architect Domäne und Datenmodell` (erledigt: [0002](../specs/0002-domaene-datenmodell/index.md)) | 3 Kampftaxonomie und Regelwerke, 4 Datenmodell, 21 Korrekturen und Prüfpfad | Beta |
| C | `/architect Kämpferdaten` (erledigt: [0003](../specs/0003-kaempferdaten/index.md)) | 8 Kämpferdaten Import Deutschland, 11 Kämpferdaten erweitern, 13 Öffentliche Vergleichsdaten | Beta |
| D | `/architect Bilderkennung` (erledigt: [0004](../specs/0004-bilderkennung/index.md)) | 9 Kampfanalyse Durchstich, 16 Videovorverarbeitung, 17 Schlagerkennung vollständig, 18 Treffer und Wucht, 19 Kampfereignisse, 20 Defensive und Ringkontrolle, 28 Abend in Kämpfe zerlegen | Beta |
| E | `/architect Statistik und Prognose` (erledigt: [0005](../specs/0005-statistik-prognose/index.md)) | 10 Erste Prognose vor dem Kampf, 22 Kampfstatistik und interne Profile, 23 Kämpferrating mit Unsicherheit, 24 Prognosemodell vor dem Kampf, 25 Rundenwertung, 27 Kalibrierung und Rückblicktests | Beta |
| F | `/architect Videokorpus und Training` (erledigt: [0006](../specs/0006-videokorpus-training/index.md)) | 12 Videosuche und Zuordnung, 14 KI gestütztes Markieren, 15 Messstand und Messlatten | Beta |
| G | `/architect Liveprognose` (erledigt: [0007](../specs/0007-liveprognose/index.md)) | 26 Kampfverlauf Prognose, 31 Live Prognose und Marktsperren | GA |
| H | `/architect Livebetrieb` (erledigt: [0008](../specs/0008-livebetrieb/index.md)) | 29 Liveeingang und Aufzeichnung, 30 Liveanalyse in Echtzeit, 32 Kamera App | Beta |
| I | `/architect Plattform` (erledigt: [0009](../specs/0009-plattform/index.md)) | 33 Konten und Rollen, 34 Rechtliches, Datenschutz und Altersgrenze, 35 Öffentliche Kämpferprofile, 36 Events und kommende Kämpfe, 38 Produktkennzahlen | GA |
| J | `/architect Geld und Wetten` (erledigt: [0010](../specs/0010-geld-wetten/index.md)) | 37 Zuschauerstreaming und Bezahlung, 39 Datenfeed für Wettpartner, 40 Integritätsmonitor, 41 Erlösaufteilung, 42 Wetten auf der Liveseite | GA |

Die Prüftiefe eines Specs richtet sich nach seinem strengsten Feature. Nach dem Bau gilt weiter die Prüftiefe jedes einzelnen Features (Markierung `· GA` an der Überschrift). Zurückgestellte Themen bekommen später eigene Specs.

**Die Slices im Überblick:** Slice 1 ist der Durchstich (Video rein, Statistik und erste Prognose raus, nur intern). Slice 2 verbreitert die Daten, Slice 3 baut Markieren und Messen auf, Slice 4 vertieft die Bilderkennung, Slice 5 die Prognose, Slice 6 kann ganze Abende, Slice 7 geht live, Slice 8 öffnet die Plattform, Slice 9 bindet den Wettpartner an.

## Deferred
Nicht in diesem Bauplan, aber festgehalten, damit der Plan ehrlich bleibt.
- **Highlights**: automatisch geschnittene Clips (hochkant und quer) zu besten Kombinationen und Knockdowns · needs a decision
- **Trainer und Gym Analyse**: Sparring hochladen und auswerten, Abo für Trainer · needs a decision
- **Kickboxen und Muay Thai**: Tritte, Knie, Clinchwertung · needs a decision
- **MMA**: Takedowns, Bodenkampf, Kontrollzeit · needs a decision
- **Bare Knuckle**: eigenes Regelwerk ohne Handschuhe · needs a decision
- **Eigene Preisbildung für Wettmärkte**: Marktmechanik nach dem Vorbild deines TikTok Projekts · needs a decision · GA
- **Cloud GPU Anbieter**: wählen, sobald Training oder Analyse den Mac übersteigen · needs a decision · from spec 0001
- **Umzug nach Cloudflare R2**: Medien, Modelle und DVC Speicher in die Cloud, Worker laden Modelle beim Start · needs a decision · from spec 0001
- **Warteschlange auf Redis**: gleiche Schnittstelle, wenn Durchsatz oder Livebetrieb es verlangen · from spec 0001
- **Lernender Abgleich**: Zusammenführen über ein trainiertes Verfahren (etwa Jev), sobald genug von Claude entschiedene Paare vorliegen und die Prüfliste zu lang wird · needs a decision · from spec 0003
- **Lizenzierte Datenquelle**: eine Datenlizenz (etwa BoxRec oder ein Sportdatenhändler) als weiterer Anschluss, falls der eigene Abruf gesperrt wird oder Kunden eine saubere Herkunft verlangen · needs a decision · from spec 0003
- **Wettsystem der eigenen Firma (eigenes Projekt)**: Wetten auf der Solana Blockchain mit USDC, einfacher Smart Contract, Quoten und Vault oder Orderbuch auf Basis unseres Feeds und unserer Partnerschnittstelle; eigenes Repository, baut auf BoxingGPT auf · from spec 0010
- **Pseudo Markierungen**: Werte des Modells auf ungeprüften Korpusvideos als zusätzliche Trainingsdaten, sobald `strike-spotter` Version 2 die Messlatten erreicht · needs a decision · from spec 0006

## Legend

**Der Entscheidungskasten.** Jedes Feature hat genau einen Kasten, dessen Text mit `(spec)` endet (`Design it (spec)` normal, `Decide the stack (spec)` bei Stack und Architektur). Andere Skills finden ihn an dieser Endung. Mehrere Features teilen sich ein Spec: die Zeile **Spec:** über dem Kasten nennt die Gruppe, und der Kasten trägt den Befehl der Gruppe. Ein `/architect` Lauf für die Gruppe hakt die Kästen aller ihrer Features ab und füllt bei jedem die Baustufen. Alle anderen Kästen sind Ausführungskästen, die `/architect` nie abhakt. Die Befehlstexte, Statuswörter und Markierungen bleiben auf Englisch, weil die Skills genau danach suchen.

**Lebenslauf eines Features**: der Scope ändert sich, während ein Feature vorankommt:

| Zustand | Gesetzt von | Das Feature zeigt |
|---|---|---|
| `planned` · needs a decision | `/scope` | einen Kasten: `Design it (spec): /architect <feature>` |
| `in-progress` (entworfen) | `/architect` beim Festhalten des Specs | `Design it` abgehakt, Spec verlinkt, `Build it: /develop <feature>` mit 2 bis 5 Meilensteinen, dann die Kästen der Prüftiefe (`Verify it` ab Alpha, `Test it` ab Beta, `Review it` und `Document it` bei GA) |
| `in-progress` (im Bau) | `/develop` | Meilensteine werden nacheinander abgehakt, Codeverweis wird ergänzt |
| `in-progress` (geprüft) | `/check verify` | `Build it` und Meilensteine abgehakt, `Verify it` abgehakt |
| `done` | du, wenn du es entscheidest; `/sync` gleicht ab | die gelaufenen Kästen abgehakt, ausgelassene als ausgelassen markiert; bei Beta ist nach `/test` der empfohlene Zeitpunkt, bei GA nach `/document` |

- **Nächster Schritt** = der erste nicht abgehakte Kasten (immer ein Befehl oder ein Meilenstein).
- **needs a decision** = zuerst `/architect`, danach `/develop`. Die Markierung fällt weg, sobald das Spec steht.
- **Kleinteilige Bauaufgaben stehen im `## Build plan` des Specs**, hier nur die Meilensteine.
- **Status** `planned` → `in-progress` → `done`, außerdem `existing` (gab es schon vor diesem Ablauf) und `dropped` (gestrichen, bleibt als Verlauf stehen).
- **Prüftiefe** (Kopfzeile Workflow) ist der Projektstandard: **Prototype** = nichts nach `/develop`; **Alpha** = `/check verify`; **Beta** = `/check verify`, dann `/test`; **GA** = zusätzlich `/check review` und `/document`. Die Markierung `· GA` neben einer Überschrift hebt nur dieses Feature an. Ein Feature auf einer noch nicht bestätigten Annahme (Spec im Zustand `Assumed`) bleibt markiert, blockiert `done` aber nicht.
- **Verweiszeile** (`spec <n> · code in <pfad>`): das Spec ergänzt `/architect`, den Codepfad `/develop`.

## References

**Project sources**
- [Konzept BoxingGPT](../concept/boxinggpt-konzept.md): Ziele, Pipeline, Datenmodell, Prognosemodelle, Phasen, Entscheidungen
- [Hooper Teardown](../research/hooper-teardown.md): Vorbild für Setup Prüfung am Handy, Mensch bestätigt, Pipeline Aufbau
- [Boxen: Markt und Machbarkeit](../research/boxing-landscape.md): Wettbewerb, Datensätze, Lizenzfallen, Regelunterschiede
- [Hooper Firma](../research/hooper-company.md): Team, Stack, Nutzerbeschwerden
- Kämpferdatei Deutschland (`boxrec_germany_FINAL.json`, Stand 28.10.2026) und das TikTok Projekt (`packages/domain/src/rating/elo.ts`, `packages/domain/src/pricing/model.ts`) als Vorbild für Rating und Liveprognose

**Practices and standards**
- Tracer Bullet Entwicklung und Walking Skeleton: erst ein dünner Weg durch alle Schichten
- Grundlagen vor Features; ein falsches Datenmodell ist am teuersten umzubauen
- Kalibrierung vor Genauigkeit (Brier Score, Kalibrierkurven)
- Rating mit Unsicherheit (Glicko 2)
- Diskrete Hazard Modelle für die Runde des Abbruchs
- Text und Data Mining Ausnahme (§ 44b UrhG) für Trainingskopien

**Links** (vom Hilfsagenten abgerufen und geprüft)
- [Tracer Bullets and Prototypes, Interview mit Andy Hunt und Dave Thomas](https://www.artima.com/articles/tracer-bullets-and-prototypes)
- [Alistair Cockburn, Bio (Begriff Walking Skeleton)](https://alistaircockburn.com/Bio)
- [The Glicko 2 System, Mark Glickman](https://www.glicko.net/glicko/glicko2.html)
- [scikit-learn: Probability calibration](https://scikit-learn.org/stable/modules/calibration.html)
- [Fitting Basic Discrete Time Hazard Models](https://solomon.quarto.pub/alda/11.html)
- [§ 44b UrhG Text und Data Mining](https://www.gesetze-im-internet.de/urhg/__44b.html)
- [Boxing Punch Detection with Single Static Camera (Stefański u. a., 2024)](https://pmc.ncbi.nlm.nih.gov/articles/PMC11353713/)

Nicht bestätigt und daher nicht verlinkt: Stern (1994) zum Brownschen Bewegungsmodell für Spielstände und die EU Datenbankrichtlinie 96/9/EG (Seiten waren nicht abrufbar).
