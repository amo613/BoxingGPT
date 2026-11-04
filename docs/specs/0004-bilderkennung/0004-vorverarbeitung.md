# 0004b. Videovorverarbeitung

## Summary

Bevor gezählt wird, zerlegt BoxingGPT jedes Video an seinen Schnitten in Abschnitte und sortiert sie: echte Ringansicht, Wiederholung, Publikum, Nahaufnahme, Einblendung oder anderes. Nur die echte Ringansicht fließt in die Statistik, damit Zeitlupen und Wiederholungen nie doppelt zählen. Einblendungen wie Spielstand und Senderlogo werden ausgeblendet, der Ton liefert Gong und Aufprallgeräusch. Videos mit 25, 30, 50 und 60 Bildern pro Sekunde laufen durch dieselben Modelle. Der Grundteil kommt schon im Durchstich, weil Fernseh und Amateurvideos von Anfang an dabei sind.

## Requirements

**User stories**:
- Als Analyst will ich, dass Wiederholungen und Zeitlupen nie als neue Schläge zählen.
- Als Claude will ich einen falsch eingeordneten Abschnitt mit einem Schritt richtigstellen.
- Als System will ich jedes Video unabhängig von seiner Bildrate gleich behandeln.

**Acceptance criteria**:
- **AC-1**: `shot-boundary` findet Schnitte, auch weiche Übergänge; jeder Schnitt beginnt einen neuen `video_segment`, und das Tracking beginnt dort neu. Ein Blitz (Bild vor und 0,3 s nach dem Kandidaten fast gleich) ist kein Schnitt.
- **AC-2**: Jeder Abschnitt bekommt eine Art (`live_ring`, `replay`, `crowd`, `closeup`, `graphic`, `other`) mit Sicherheit aus `segment-classifier`. Bewertet wird laufend über das jeweils letzte Fenster von 1,5 s; die ersten Bilder nach einem Schnitt bekommen die Art, die das Fenster 0,5 s nach dem Schnitt ergibt. Eine neue Art gilt erst, wenn sie zwei Fenster in Folge gewinnt, und beginnt dann einen neuen Abschnitt mit Grund `kind_change`; kein Abschnitt ist kürzer als 1,0 s. Bild im Bild und geteilte Bilder sind `other`.
- **AC-3**: Ein Abschnitt mit geschätzter Abspielgeschwindigkeit unter 0,75 ist `replay`, ebenso alles, was der Klassifikator als Wiederholung erkennt (auch in normaler Geschwindigkeit aus anderem Winkel). In Slice 1 bleiben auf den Fernseh Startvideos (nach Video getrennt geprüft) mindestens 90 % der echten Ringzeit in der Analyse und höchstens 5 % der Wiederholungszeit gelangen in die Statistik; ab Slice 4 auf 10 Fernsehkämpfen der Kontrollmenge mindestens 95 % und höchstens 2 %.
- **AC-4**: Feste Einblendungen (Spielstand, Uhr, Senderlogo) werden laufend als Maske erkannt; Personenboxen, die überwiegend in der Maske liegen, werden verworfen (Slice 4). Schwarze Ränder (Letterbox, Pillarbox) werden je Abschnitt erkannt und vor der Erkennung abgeschnitten (Slice 1).
- **AC-5**: Videos mit 25, 30, 50 und 60 fps laufen durch dieselben Modelle; derselbe Kampf in diese vier Bildraten umgewandelt ergibt je Runde Zahlen geworfener Schläge, die höchstens 5 % auseinander liegen.
- **AC-6**: Die Tonmerkmale liegen auf derselben Zeitachse wie die Bilder; der Gong dient den Runden (Slice 1), die Lautstärkespitze beim Kontakt der Wucht (Slice 4).
- **AC-7**: `POST /api/v1/bout-videos/{id}/segment-overrides` (oder `api analysis segment-override`) legt für einen Zeitbereich die Art fest; sie gilt in jedem neuen Lauf vor der Modellentscheidung (bei Überlappung die neueste) und startet einen neuen Lauf ab `segments`.
- **AC-8**: `GET /api/v1/analysis-runs/{id}/segments` liefert alle Abschnitte mit Art, Sicherheit, Herkunft (`model` oder `override`) und Abspielgeschwindigkeit für die Zeitleiste der Kampfseite.

## Decision

**Chosen option**: TransNetV2 für Schnitte, ein eigener kleiner Abschnittsklassifikator auf Vorschaubildern plus Bewegungs und Personenmerkmalen, Zeitlupe über die Geschwindigkeit der Körperpunkte, Einblendungen über eine Maske aus ruhenden Bildbereichen.

Kurze Begründung: Schnitte sind ein gelöstes Problem, eigene Arbeit lohnt dort nicht. Für die Art eines Abschnitts reicht ein kleines Modell, weil die Unterschiede grob sind (Ring mit zwei Kämpfern gegenüber Publikum oder Grafik); die Zeitlupe verrät sich an zu langsamen Bewegungen derselben Kämpfer. Alle Entscheidungen fallen laufend mit Blick zurück, damit sie live gleich sind. Zweitbeste Wahl wäre eine reine Regel über Bildunterschiede gewesen; sie trennt Wiederholungen aus anderem Winkel nicht von der Liveansicht.

## Feature design

### Schnitte

`shot-boundary` (TransNetV2, Eingang 100 Bilder zu 48 × 27 Pixeln, zwei Ausgänge je Bild) läuft in überlappenden Fenstern über die Analysebilder; ein Schnitt ab Wert 0,5. Der Vorlauf von 50 Bildern ergibt die Zusagezeit der Abschnittsart von 2,0 s (bei 25 fps genau, bei 30 fps 1,67 s). Blitzprüfung: Bhattacharyya Abstand der Farbverteilung des Bildes vor dem Kandidaten zu dem 0,3 s danach unter 0,15 heißt kein Schnitt.

### Abschnittsart

- Eingang: 8 Vorschaubilder (224 Pixel) aus dem letzten Fenster von 1,5 s, mittlere Bilddifferenz nach Kameraausgleich, Anteil fast gleicher Folgebilder, Zahl der Personen, Höhe der zwei größten Personen relativ zum Bild.
- Schwarze Ränder: Zeilen und Spalten mit mittlerer Helligkeit unter 16 über die ersten 0,5 s eines Abschnitts gelten als Rand und werden für alle Stufen abgeschnitten.
- Modell: kleines Bildnetz (MobileNetV3 Small, auf ImageNet vortrainiert) für die Vorschaubilder, dazu die Merkmale, ein kleiner Klassifikator mit sechs Ausgängen.
- Training: Abschnitte, die Claude markiert (Slice 1 aus den 20 Startvideos, Slice 4 aus mindestens 30 Fernsehkämpfen und 10 Amateurvideos), je Abschnitt eine Art.

### Zeitlupe und Wiederholung

- Abspielgeschwindigkeit: Median der Geschwindigkeit von Handgelenken und Hüften der Kämpfer im letzten Fenster von 1,5 s geteilt durch den laufenden Median aller bisherigen `live_ring` Zeit des Videos (Startwert aus der Kontrollmenge für die ersten 60 s), korrigiert um den Anteil wiederholter Bilder. Unter 0,75: `replay`.
- Bei einer festen Amateurkamera gibt es meist nur einen langen Abschnitt; Schwenks und Zooms beginnen keinen neuen.

### Einblendungen (Slice 4)

Laufende Maske aus Bildbereichen, die über die letzten 5 Minuten `live_ring` kaum schwanken und viele Kanten haben (Text, Logos). Personenboxen mit mehr als 60 % Fläche in der Maske werden verworfen; Körperpunkte in der Maske gelten als unsicher.

### Ton

Mono 16 kHz aus `decode`; Log Mel Merkmale mit 10 ms Schritt auf der Zeitachse von `t_video_s`. Slice 1: `gong-detector` (Teilspec Ablauf). Slice 4: Lautstärkespitze in plus oder minus 50 ms um den Kontakt jedes Schlags, relativ zum laufenden Median der letzten 60 s, als Merkmal für Treffer und Wucht.

### Bildraten

Analyserate bis 30 fps (darüber jedes zweite Bild). Erkennung und Körperhaltung laufen auf den Analysebildern; alle zeitlichen Modelle bekommen die Körperpunkte auf 30 Hz umgerechnet. Abstände in Zeit stehen immer in Sekunden, nie in Bildern.

### Datenmodell (Tabellen dieses Teilspecs)

`video_segment` (unveränderlich, je Lauf)
| Feld | Typ | Pflicht | Hinweis |
|---|---|---|---|
| `id` | uuid | ja | |
| `analysis_run_id` | uuid | ja | |
| `ordinal` | int | ja | eindeutig je Lauf |
| `start_s`, `end_s` | float8 | ja | |
| `kind` | text | ja | Abschnittsart |
| `boundary_reason` | text | ja | `cut`, `kind_change`, `video_start` |
| `playback_speed` | float8 | nein | 1,0 heißt normal |
| `confidence` | float8 | ja | |
| `source` | text | ja | `model`, `override` |
| `created_at` | timestamptz | ja | |

`segment_override`: `id`, `bout_video_id`, `start_s`, `end_s`, `kind`, `reason`, `actor_kind` (`user`, `cli`), `created_by`, `created_at`, `revoked_at`. Eine Überschreibung teilt die Abschnitte des Modells an ihren Grenzen.

### API surface

| Endpoint | Method | Key inputs | Key outputs | Auth | Key errors |
|---|---|---|---|---|---|
| `/api/v1/analysis-runs/{id}/segments` | GET | | Abschnitte in Zeitfolge | angemeldet | 404 |
| `/api/v1/bout-videos/{id}/segment-overrides` | POST | `start_s`, `end_s`, `kind`, `reason` | Überschreibung, neuer Lauf | angemeldet | 404, 422 (außerhalb des Videos, unbekannte Art) |
| `/api/v1/segment-overrides/{id}` | DELETE | `reason` | neuer Lauf | angemeldet | 404, 409 (schon zurückgenommen) |

### Value sourcing

| Aktion | Wert | Quelle |
|---|---|---|
| Schnitt | Zeitpunkt | Ausgang von `shot-boundary`, Schwelle 0,5 |
| Abschnitt | Art | `segment_override` vor `segment-classifier` |
| Abschnitt | Abspielgeschwindigkeit | Körperpunktgeschwindigkeit der Stufe `pose` relativ zum Video |
| Maske | Bereiche | Bildschwankung und Kantendichte über die letzten 5 Minuten `live_ring` |
| Ton | Zeitachse | `t_video_s` der Arbeitskopie (Ton und Bild beginnen bei 0, Spec 0001) |
| Bildrate | Analyserate | `fps_num`, `fps_den` der Arbeitskopie |

### Key invariants
- Abschnitte eines Laufs überdecken das Video lückenlos und ohne Überlappung.
- Nur `live_ring` liefert Schläge, Treffer und Positionen; andere Arten zählen nur für Runden und Pausen.
- Eine Überschreibung schlägt immer das Modell.

### Security model
Wie im Teilspec Ablauf: angemeldete Nutzer, Überschreibungen im Prüfpfad.

### Critical test scenarios
- Fernsehkampf mit Knockdown und zwei Zeitlupen danach: Schläge der Zeitlupen fehlen in der Statistik, verifies **AC-3**.
- Wiederholung aus anderem Winkel in normaler Geschwindigkeit: Klassifikator erkennt `replay`; Blitz beim Einlauf ist kein Schnitt, verifies **AC-1**, **AC-3**.
- Letterbox Video: Ränder abgeschnitten, Erkennung unverändert, verifies **AC-4**.
- Amateurvideo mit Schwenk und Zoom: ein Abschnitt, Tracking reißt nicht ab, verifies **AC-1**.
- Bildraten: derselbe Kampf in 25, 30, 50, 60 fps, Zahlen höchstens 5 % auseinander, verifies **AC-5**.
- Überschreibung: ein als `live_ring` erkanntes Publikumsbild auf `crowd` setzen; neuer Lauf ab `segments`, Schläge darin verschwinden, Korrekturen an anderen Ereignissen bleiben, verifies **AC-7**.
- Einblendung: Person auf dem eingeblendeten Werbebild wird verworfen, verifies **AC-4**.

## Build plan

Slice 1 (Grundteil, im Durchstich):
1. Migration `video_segment`, `segment_override`; Taxonomie Version 2 mit `segment_kind`, satisfies **AC-2**, **AC-7**
2. Stufe `segments` mit `shot-boundary`, Fenstern und Abschnittswechsel; Analyserate und Umrechnung auf 30 Hz, satisfies **AC-1**, **AC-2**, **AC-5**
3. `segment-classifier` Version 1 auf den Abschnitten der 20 Startvideos; Zeitlupe, Blitzprüfung, schwarze Ränder; Messung der Slice 1 Werte aus AC-3, satisfies **AC-1**, **AC-2**, **AC-3**, **AC-4**
4. Überschreibungen mit Endpunkt und Befehl; Abschnittsliste für die Zeitleiste, satisfies **AC-7**, **AC-8**

Slice 4:
5. `segment-classifier` Version 2 auf mindestens 30 Fernsehkämpfen und 10 Amateurvideos; Messung der Ziele aus AC-3 und AC-5 auf der Kontrollmenge, satisfies **AC-3**, **AC-5**
6. Laufende Einblendungsmaske und Tonmerkmal am Kontakt, satisfies **AC-4**, **AC-6**
