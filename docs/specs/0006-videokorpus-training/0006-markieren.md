# 0006b. KI gestütztes Markieren

## Summary

Claude markiert die Schläge in den Trainingsvideos nach einem schriftlichen Leitfaden: Zeitpunkt, Kämpfer, Hand, Technik, Ziel, Ergebnis und Wucht, und sagt bei jedem Merkmal, ob er sicher ist. Du prüfst in Label Studio (ein kostenloses Markierprogramm im Browser) nur die unsicheren Stellen, dazu eine verdeckte Zufallsauswahl der sicheren, jeweils als kurzen Clip mit Claudes Vorschlag zum Korrigieren. Aus deinen Änderungen an den sicheren Stellen wissen wir je Merkmal, wie oft Claude sich irrt. Liegt ein Merkmal über der Grenze, schärft Claude zuerst den Leitfaden und markiert neu; reicht das nicht, prüfst du für dieses Merkmal ganze Runden.

## Requirements

**User stories**:
- Als Claude will ich Runden schnell und einheitlich nach einem festen Leitfaden markieren und meine Unsicherheit ehrlich angeben.
- Als Projektinhaber will ich nur dort prüfen, wo Claude unsicher ist, und trotzdem wissen, wie gut seine sicheren Markierungen sind.
- Als ML Werkbank will ich versionierte Markierungen mit Gewichten, damit unsichere Werte das Training weniger stark prägen.
- Als Analyst will ich in 12.11 sehen, wie weit das Markieren ist und wie gut es übereinstimmt.

**Acceptance criteria**:
- **AC-1**: Vor dem ersten Startpaket liegt `ml/docs/labeling-guide.md` in Version 1 vor: Definitionen aus der Taxonomie (Spec 0002a) für Schlag (Beginn der Streckung mit Schlagabsicht; Finten ohne Streckung zählen nicht, ein Jab zählt ab halber Armstreckung), Hand und Gliedmaße, Technik, Ziel, Ergebnis (`landed_clean`, `landed_partial`, `blocked`, `parried`, `missed`, `unknown`, mit Merkmalen je Klasse), Verdeckung (Kontakt nicht sichtbar heißt `unknown`), Wucht in drei Stufen (1 leicht, 2 deutlich, 3 schwer; nur gelandete Schläge), auslösender Schlag eines Knockdowns, Regel für „unsicher“, dazu Beispielbilder aus dem Korpus (nur intern). Jede Markierdatei nennt ihre `guideline_version`; jede geänderte Regel erhöht die Version.
- **AC-2**: Markierungen haben das Format `strike_labels_v2` (Schema `ml/schemas/strike_labels_v2.json`): alles aus `strike_labels_v1` (Spec 0004a) und je Schlag zusätzlich `strike_uid` (uuid, beim ersten Schreiben vergeben und nie aus der Zeit abgeleitet; eine Neumarkierung übernimmt die Kennung eines Schlags gleicher Gruppe und Hand innerhalb 0,2 s), `technique`, `target`, `outcome`, `impact_rating`, `kd_cause`, `confidence` je Merkmal (`sure`, `unsure`), `source` (`claude`, `human_added`) und `review` (leer oder `{by, at, changed, original}`); je Runde `rejected_candidates` (verworfene Kandidaten mit Sicherheit) und `guideline_version`. `uv run labels convert-v1` überführt `seed_v1` ohne Wertänderung; `uv run labels check` prüft alle Dateien gegen das Schema und schlägt bei einem Fehler fehl.
- **AC-3**: `uv run labels select --set strikes_v2 --rounds <n>` wählt Runden aus zugeordneten Videos mit erfolgreichem aktuellem Lauf, ohne `suspect` und ohne reservierte Events (Sammelspec): höchstens 2 Runden je Kampf und 8 je Event, je zur Hälfte Amateur und Profi, gemischt nach Kameraart (Fernsehen, wenn der Lauf mindestens 1 Schnitt je Minute in `live_ring` hat, sonst fest; Grenze `tv_cut_rate_per_min` in `labels.yaml`), Bildrate (auf die nächste von 25, 30, 50, 60 gerundet) und Höhe (bis 720, darüber) und über die Gewichtsklassen; Jugendkämpfe dürfen hinein und bleiben gekennzeichnet. Fehlen Kandidaten für eine Schicht, füllen die anderen auf, und die Auswahl nennt die Lücke. Sobald `strike-spotter` Version 1 aktiv ist, wird die Hälfte der weiteren Runden nach der höchsten Unsicherheit des Modells gewählt (mittlere Entropie der Schlagwerte in `live_ring` Abschnitten). Die Auswahl steht in `data/labels/strikes/v2/selection.json`, je Runde mit Herkunft (`stratified`, `uncertainty`).
- **AC-4**: Für jede ausgewählte Runde markiert Claude über Kandidatenprüfung wie in Spec 0004a, zusätzlich je angenommenem Schlag ein Kontaktstreifen (Bilder von 0,1 s vor bis 0,3 s nach dem Streckungshöhepunkt, Ausschnitt um Kopf und Körper des Getroffenen in voller Auflösung, doppelt vergrößert) für Ziel, Ergebnis und Wucht. Jede fertige Runde hat für jeden Schlag alle Merkmale (oder `unknown`) mit Sicherheit, und `reviewed_windows` decken alle `live_ring` Abschnitte der Runde ab.
- **AC-5**: `uv run review push` erzeugt Aufgaben in Label Studio: alle Schläge mit mindestens einem unsicheren Merkmal, alle unsicher verworfenen Kandidaten und eine Zufallsauswahl sicherer Schläge (`sure_sample` in `ml/configs/labels.yaml`: 10 % im Startpaket, 20 % in der Kontrollmenge), gemischt, sodass du sie nicht unterscheiden kannst. Höchstens `batch_size` (Standard 300) Aufgaben je Durchgang; welche Schläge in einen Durchgang kommen, folgt der Reihenfolge Kontrollmenge, Knockdown Runden, dann Unsicherheit; innerhalb eines Durchgangs ist die Reihenfolge zufällig (Zufallswert im Durchgang festgehalten). Jeder Durchgang hat eine Nummer und eine Liste in `data/labels/reviews/<durchgang>.json` (Aufgabe, `strike_uid`, Grund: `unsure`, `sure_sample`, `rejected_unsure`). Jede Aufgabe ist ein Clip von 1,0 s vor bis 0,8 s nach dem Schlag mit Rahmen in den Gruppenfarben und einer Markierung am schlagenden Kämpfer, mit Claudes Werten als vorausgewählter Vorschlag.
- **AC-6**: `uv run review setup` legt in Label Studio (lokal auf `127.0.0.1:8080`) das Projekt `strikes_review_v1` an: Video mit Bildrate des Clips und Startgeschwindigkeit 0,5, Auswahlfelder für „ist ein Schlag“ (ja, nein, unklar), Hand, Technik, Ziel, Ergebnis, Wucht und auslösender Schlag, jeweils mit dem Wert „unklar“ (zählt für dieses Merkmal als nicht geprüft), Tastenkürzel je Wert, `strike_uid` und Durchgang in den Metadaten der Aufgabe, und die Clips aus `ML_DATA_ROOT/review_clips` über die lokale Dateiablage von Label Studio. Clips sind H.264 MP4 mit konstanter Bildrate.
- **AC-7**: `uv run review pull` übernimmt alle fertigen Bewertungen in die Markierdateien (dein Wert gewinnt, Claudes Wert bleibt in `review.original`, geänderte Merkmale in `review.changed`; „kein Schlag“ entfernt ihn aus `strikes` und legt ihn als verworfenen Kandidaten mit `review` ab; ein bestätigter verworfener Kandidat wird ein Schlag mit `source = human_added`) und versioniert sie mit DVC. Die Zuordnung läuft nur über `strike_uid`. Der Befehl ist wiederholbar: eine schon übernommene Bewertung (gleiche `strike_uid`, gleicher Durchgang, gleiche Bewertungskennung von Label Studio) wird übersprungen; gibt es zu einem Schlag mehrere fertige Bewertungen, gilt die neueste. Eine Bewertung zu einer `strike_uid`, die es nicht mehr gibt, landet in `data/labels/reviews/orphans.json` und bleibt erhalten, statt verloren zu gehen. Am Ende ruft er `api ml sync-labels` auf.
- **AC-8**: `uv run labels agreement` berechnet je Merkmal auf der Zufallsauswahl sicherer Stellen den Änderungsanteil (wie oft du Claudes Wert geändert hast; bei der Wucht zählt jede andere Stufe) mit 95 % Intervall aus einem Bootstrap über Runden (2000 Ziehungen, fester Zufallswert), dazu Cohens Kappa nur zur Information; auf den unsicheren Stellen den Änderungsanteil. Grenzen (`labels.yaml`) für den Änderungsanteil sicherer Stellen: „ist ein Schlag“ und Hand höchstens 5 %, Technik und Ziel höchstens 10 %, Ergebnis und Wucht höchstens 15 %. Status je Merkmal: unter 100 geprüften sicheren Stellen `insufficient`; liegt die untere Intervallgrenze über der Grenze `weak`; liegt die obere Intervallgrenze höchstens auf der Grenze `ok`; sonst `inconclusive` (der nächste Durchgang zieht für dieses Merkmal doppelt so viele sichere Stellen). Der Bericht nennt die Werte zusätzlich getrennt nach Herkunft der Runde (`stratified`, `uncertainty`). Er landet als Datei in DVC, im MLflow Lauf und über `api ml sync-labels` in `label_agreement_report`. „Ist ein Schlag“ misst hier nur, wie oft Claudes Schläge keine sind; übersehene Schläge misst nur die Kontrollmenge.
- **AC-9**: Ein Merkmal mit Status `weak` durchläuft zwei Stufen, Claude startet beide. Stufe 1 (genau einmal je Merkmal und Leitfadenversion): Claude ergänzt den Leitfaden um die Fehlerfälle als Regeln und Beispiele (neue Version), markiert dieses Merkmal in allen Runden der alten Version neu, ändert dabei aber nie einen von dir geprüften Wert, und eine neue Zufallsauswahl misst erneut; liegt das Merkmal weiter über der Grenze, wird es `weak_after_sharpening` und geht direkt in Stufe 2. Stufe 2: Du prüfst für dieses Merkmal 20 zufällig gezogene Runden des Startpakets vollständig (jeden Schlag, nicht nur unsichere; sind mehrere Merkmale in Stufe 2, gelten dieselben 20 Runden für alle); der Änderungsanteil auf diesen Runden ist die neue Messung, der Status heißt `human_extended` und gilt bis zur nächsten Leitfadenversion. Im Training gelten die Gewichte aus `labels.yaml`: von dir geprüft 2,0, Claude sicher 1,0, Claude unsicher und ungeprüft 0,5; ein Merkmal in Stufe 2 nutzt alle ungeprüften Werte von Claude mit 0,5.
- **AC-10**: Die Kontrollmenge umfasst 20 Runden (10 Amateur mit fester Kamera, 10 Fernsehen; gemischte Bildraten und Qualität; je Kampf höchstens 1 Runde, je Event höchstens 2), gewählt mit `uv run labels select --set control` aus Events ohne Startrunden aus Spec 0004a; die Events werden dabei reserviert und kommen nie ins Training. Claude markiert sie Bild für Bild in Streifen zu 1 s (`complete = true`); du prüfst alle unsicheren Stellen und 20 % der sicheren. Sind alle Aufgaben bewertet, wird sie als Prüfmenge `control_v1` eingefroren (Teilspec Messstand).
- **AC-11**: Das Startpaket umfasst 300 Runden in `strikes_v2` (die 20 Startrunden aus Spec 0004a eingeschlossen, um die fehlenden Merkmale ergänzt), die ersten zwei Prüfdurchgänge sind bewertet, und ein Übereinstimmungsbericht mit Status je Merkmal liegt vor (`insufficient` und `inconclusive` sind dabei erlaubt). Damit ist Feature 14 erfüllt.
- **AC-12**: `api ml sync-labels` liest Markierdateien und Übereinstimmungsberichte aus `ML_REPO_DIR` und schreibt `label_round` und `label_agreement_report`; `GET /api/v1/labeling/status` liefert Runden je Stand (ausgewählt, markiert, in Prüfung, geprüft), Kontrollmenge, offene Prüfaufgaben, Leitfadenversion, den letzten Bericht je Merkmal mit Status und `synced_at` (Zeitpunkt des letzten Abgleichs). `api ml sync-labels` läuft nur als Befehl auf dem Mac, aufgerufen am Ende von `review pull` und `labels agreement`. Ansicht 12.11 zeigt das als Tabelle mit Ampel nur über Text und Zahlen und nennt das Alter des Stands.
- **AC-13**: Die anderen Markierarten aus Spec 0004 (Abschnitte, Gongs, Ringecken, Kampfzustand, Ereignisse, Abendzustand) liegen unter `data/labels/<art>/<version>/` mit derselben Kopfzeile (`format`, `bout_video_id`, `media_sha256`, `labeled_by`, `guideline_version`, `confidence` je Eintrag); eine Prüfung durch dich gibt es dort nur für unsichere Stellen, wenn Spec D für das Modell eine Kontrollmenge verlangt.
- **AC-14**: `uv run labels select --set knockdown` wählt aus `bout_knockdown` (Spec 0003c) alle Knockdowns in zugeordneten Videos ohne `suspect` mit `corners_confirmed`, deren Runde im aktuellen Lauf erkannt ist, und reserviert ihre Events. Claude markiert jede dieser Runden Bild für Bild wie die Kontrollmenge, findet den Knockdown in der Runde (bei bekanntem `time_s` im Fenster von 10 s darum) und setzt beim auslösenden Schlag `kd_cause` (der letzte gelandete Schlag des Schlagenden in den 3 s vor dem Fall, Spec 0004b AC-8); du prüfst alle unsicheren Stellen und 20 % der sicheren. Ziel sind mindestens 20 Knockdowns, damit beide Hälften (`knockdown_v1`, `knockdown_tune_v1`, Teilspec Messstand) mindestens 10 haben.

## Decision

**Chosen option**: Claude markiert zuerst alles mit Sicherheit je Merkmal; du prüfst in Label Studio unsichere Stellen und eine verdeckte Zufallsauswahl sicherer als kurze Clips mit Vorschlag; Markierungen als JSON Dateien in DVC, Übereinstimmung je Merkmal mit Grenzen und einem festen Ablauf bei Schwäche.

Kurze Begründung: So kostet dich die Prüfung nur Minuten je Runde statt einer halben Stunde, und die verdeckte Zufallsauswahl sagt trotzdem ehrlich, wie gut die sicheren Werte sind, die den Großteil des Trainings ausmachen. Kurze Clips mit vorausgewählten Werten sind in Label Studio schneller als eine ganze Runde auf der Zeitleiste. Dateien in DVC statt Tabellen, weil das Training sie so liest und jede Version reproduzierbar bleibt; die Datenbank spiegelt nur den Stand für 12.11. Zweitbeste Wahl wäre die vollständige Markierung ganzer Runden durch einen Menschen in Label Studio gewesen; genauer, aber für 300 Runden rund 150 Stunden Arbeit.

Bekannte Schwäche, bewusst gewählt: Wer Vorschläge korrigiert, übernimmt sie eher, als er sie selbst setzen würde. Die gemessene Übereinstimmung ist deshalb eine obere Schätzung. Schläge, die Claude nie als Kandidaten sah, fängt die Prüfung nicht; dafür sorgt die niedrige Kandidatenschwelle aus Spec 0004a (mindestens 95 % der Schläge auf einer Runde Bild für Bild) und in der Kontrollmenge die Markierung Bild für Bild.

## Feature design

### Ablauf je Durchgang

1. `uv run labels select` (Auswahl), `api ml export-features` (Merkmalsdateien der aktuellen Läufe, Sammelspec).
2. Claude markiert die Runden (`ml/scripts/strike_candidates.py`, `ml/scripts/contact_strips.py`), schreibt `strikes_v2` Dateien, `uv run labels check`.
3. `uv run review push`: Clips rendern (ffmpeg und OpenCV, Rahmen aus `track` und `groups` der Merkmalsdateien), Aufgaben mit Vorschlägen über das Label Studio SDK (Version 2) anlegen.
4. Du bewertest in Label Studio.
5. `uv run review pull`, `uv run labels agreement`, `dvc add` und Commit, `api ml sync-labels`.

### Ablage

```
ml/
├── docs/labeling-guide.md                     Leitfaden mit Version
├── schemas/strike_labels_v2.json
├── configs/labels.yaml                        sure_sample, batch_size, Grenzen, Gewichte
└── data/labels/
    ├── strikes/seed_v1/…                      aus Spec 0004a
    ├── strikes/v2/<bout_video_id>/<runde>.json
    ├── strikes/v2/selection.json
    ├── reports/agreement_<datum>.json
    └── <art>/<version>/…                      andere Markierarten
ML_DATA_ROOT/
├── review_clips/<batch>/<item_id>.mp4         Prüfclips (nicht in DVC, neu erzeugbar)
└── label-studio/                              Datenbank und Einstellungen von Label Studio
```

Ein Prüfclip heißt `<durchgang>/<strike_uid>.mp4`; `strike_uid` und Durchgang stehen in der Aufgabe, damit `review pull` sie zurückordnen kann, auch wenn sich Zeit, Hand oder Gruppe durch eine Neumarkierung leicht verschieben.

### Datenmodell (Tabellen dieses Teilspecs)

`label_round`: `id`, `bout_video_id`, `round`, `label_set` (`seed_v1`, `strikes_v2`), `is_control`, `status` (`selected`, `labeled`, `in_review`, `reviewed`), `labeled_by` (`claude`), `n_strikes`, `n_unsure`, `n_reviewed`, `n_changed`, `guideline_version`, `file_sha256`, `label_version` (DVC Prüfsumme), `updated_at`; eindeutig (`bout_video_id`, `round`, `label_set`). Nur Spiegel, Wahrheit sind die Dateien.

`label_agreement_report`: `id`, `guideline_version`, `label_version`, `metrics` (jsonb je Merkmal: `n_sure_sample`, `change_rate_sure`, `ci_low`, `ci_high`, `kappa`, `n_unsure`, `change_rate_unsure`), `status` (jsonb je Merkmal: `ok`, `weak`, `inconclusive`, `weak_after_sharpening`, `human_extended`, `insufficient`), `thresholds` (jsonb), `mlflow_run_id`, `created_at`.

**Zustände** `label_round.status`: `selected` → `labeled` (Datei geprüft) → `in_review` (Aufgaben offen) → `reviewed` (keine offenen Aufgaben); eine Neumarkierung nach AC-9 setzt zurück auf `labeled`.

### API surface

| Endpoint | Method | Key inputs | Key outputs | Auth | Key errors |
|---|---|---|---|---|---|
| `/api/v1/labeling/status` | GET | `label_set` (Standard `strikes_v2`) | Runden je Stand, Kontrollmenge, offene Aufgaben, Leitfadenversion, letzter Bericht mit Status je Merkmal | angemeldet | |
| `/api/v1/labeling/reports` | GET | `cursor`, `limit` | Übereinstimmungsberichte, neuester zuerst | angemeldet | |

Befehle: `api ml sync-labels`, `api ml export-features` (Sammelspec); in der ML Werkbank `uv run labels select|convert-v1|check|agreement` und `uv run review setup|push|pull`.

### Value sourcing

| Aktion | Wert | Quelle |
|---|---|---|
| Auswahl | Kandidatenvideos | `api ml export-corpus` (zugeordnet, nicht `suspect`, Lauf erfolgreich, Prüfmengen ausgeschlossen) |
| Auswahl | Kameraart | Abschnittsarten des Laufs (`video_segment`): Anteil `live_ring` mit Schnitten heißt Fernsehen, sonst fest |
| Auswahl | Unsicherheit | Schlagwerte des aktiven `strike-spotter` aus den Merkmalsdateien |
| Markieren | Körperpunkte, Spuren, Gruppen | Merkmalsdateien der Stufen `pose`, `track`, `groups` des aktuellen Laufs |
| Markieren | Bilder | Arbeitskopie (`media_asset`), Bildzeit über `t_video_s` |
| Markieren | Begriffe | Taxonomie Version des Laufs (Spec 0002a) |
| Prüfclip | Rahmen und Farben | `track`, `groups` (Gruppe A, B) |
| Prüfung | Zufallsauswahl | `labels.yaml` `sure_sample`, fester Zufallswert je Durchgang im Bericht |
| Übereinstimmung | Grenzen | `labels.yaml` |
| Training | Gewichte | `labels.yaml` je Herkunft und Sicherheit |
| 12.11 | Zahlen | `label_round`, `label_agreement_report` |

### Key invariants

- Eine Runde der Kontrollmenge erscheint nie in einem Trainingsdatensatz.
- Jede Markierdatei besteht die Schemaprüfung und nennt ihre Leitfadenversion.
- Eine Bewertung von dir geht nie verloren; sie überschreibt nur Claudes Wert und bewahrt ihn.
- Ob eine Aufgabe zur Zufallsauswahl gehört, ist in Label Studio nicht sichtbar.

### Security model

Label Studio läuft nur lokal auf dem Mac (`127.0.0.1`), mit eigenem Konto für dich; die lokale Dateiablage ist auf `ML_DATA_ROOT/review_clips` beschränkt (`LABEL_STUDIO_LOCAL_FILES_DOCUMENT_ROOT`). Clips zeigen keine Herkunft. 12.11 für angemeldete Nutzer.

### Configuration required

- `LABEL_STUDIO_URL` (Standard `http://127.0.0.1:8080`), `LABEL_STUDIO_API_KEY`: in `ml/.env`, nicht eingecheckt
- `LABEL_STUDIO_LOCAL_FILES_SERVING_ENABLED=true`, `LABEL_STUDIO_LOCAL_FILES_DOCUMENT_ROOT=$ML_DATA_ROOT/review_clips`: beim Start von Label Studio (`ml/scripts/label_studio.sh`)
- `ML_REPO_DIR`: Pfad des ML Repositorys für `api ml sync-labels` (Backend)
- `ml/configs/labels.yaml`: `sure_sample`, `batch_size`, Grenzen, Gewichte (eingecheckt)

### Critical test scenarios

- Leitfaden fehlt: `labels select` bricht ab, verifies **AC-1**.
- Datei ohne `confidence` für ein Merkmal: `labels check` schlägt fehl, verifies **AC-2**.
- Umwandlung: eine `seed_v1` Datei wird `strikes_v2` mit gleichen Zeiten, Gruppen und Händen, verifies **AC-2**.
- Auswahl: keine Runde aus einem Event einer Prüfmenge, höchstens 2 je Kampf, verifies **AC-3**.
- Durchgang mit 50 unsicheren und 200 sicheren Schlägen ergibt 50 plus 20 Aufgaben, gemischt, ohne sichtbares Kennzeichen, verifies **AC-5**.
- Du änderst das Ergebnis eines Schlags: Datei hat deinen Wert, Claudes Wert in `review.original`, verifies **AC-7**.
- Neumarkierung verschiebt einen bewerteten Schlag um 50 ms: gleiche `strike_uid`, Bewertung bleibt zugeordnet; ein ganz entfernter Schlag landet in `orphans.json`, verifies **AC-2**, **AC-7**.
- `review pull` zweimal hintereinander: keine doppelten Einträge, verifies **AC-7**.
- Ergebnis mit 12 % Änderungsanteil und Intervall 9 bis 16 %: `inconclusive`, nächster Durchgang mit doppelter Stichprobe, verifies **AC-8**.
- Knockdown Runde: `kd_cause` am letzten gelandeten Schlag vor dem Fall, Event reserviert, verifies **AC-14**.
- Ergebnis mit 22 % Änderungsanteil bei 150 sicheren Stellen: Status `weak`, Ablauf nach AC-9, verifies **AC-8**, **AC-9**.
- 80 geprüfte sichere Stellen: `insufficient`, verifies **AC-8**.
- 12.11 zeigt Stand und Status je Merkmal, verifies **AC-12**.

## Build plan

Slice 3, zuerst eine Runde einmal ganz durch, dann das Startpaket:
1. Leitfaden Version 1, Schema `strike_labels_v2`, `labels check`, `labels convert-v1` für die 20 Startrunden, satisfies **AC-1**, **AC-2**
2. Durchstich für eine Runde: Kontaktstreifen, Markierung mit Sicherheit, Label Studio lokal mit Projekt `strikes_review_v1`, `review push` mit Clips und Vorschlägen, Bewertung, `review pull`, DVC Version, satisfies **AC-4**, **AC-5**, **AC-6**, **AC-7**
3. Migration `label_round`, `label_agreement_report`; `api ml sync-labels`, Endpunkte, Ansicht 12.11, satisfies **AC-12**
4. Kontrollmenge und Knockdown Runden: Auswahl mit Reservierung der Events, Markierung Bild für Bild, Prüfung, Übergabe an den Messstand, satisfies **AC-3**, **AC-10**, **AC-14**
5. `labels select` mit Schichten und Unsicherheit, Startpaket von 300 Runden in Durchgängen, `labels agreement` mit Grenzen und Status, Ablauf bei Schwäche, Gewichte im Training, satisfies **AC-3**, **AC-8**, **AC-9**, **AC-11**
6. Gemeinsame Ablage und Kopfzeile für die übrigen Markierarten aus Spec 0004, satisfies **AC-13**
