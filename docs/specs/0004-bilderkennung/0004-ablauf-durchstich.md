# 0004a. Analyseablauf und Durchstich

## Summary

Hier steht der ganze Weg eines Analyselaufs: Video dekodieren, Personen finden und verfolgen, Körperhaltung lesen, die beiden Kämpfer als Gruppen A und B auseinanderhalten, Runden finden, Schläge zählen, Ecken zuordnen und alles als Ereignisse speichern. Für den Durchstich markiert Claude vorab 20 Runden (10 Amateur, 10 Fernsehen), auf denen ein erstes kleines Schlagmodell lernt. Am Ende zeigt die Kampfseite die geworfenen Schläge je Runde und Kämpfer, und ein Klick springt zur Stelle im Video. Jede Stufe wird zwischengespeichert, und ein Tausch der Ecken rechnet nur den letzten Schritt neu.

## Requirements

**User stories**:
- Als Analyst will ich ein Video hochladen und sehen, wie viele Schläge jeder Kämpfer in jeder Runde geworfen hat, und mit einem Klick zur Stelle springen.
- Als Claude will ich die Ecken mit einem Schritt bestätigen und Runden von Hand richtigstellen, ohne Ereignisse einzeln zu ändern.
- Als Entwickler will ich ein neues Modell einspielen und nur die betroffenen Stufen neu rechnen.

**Acceptance criteria**:
- **AC-1**: `POST /api/v1/bout-videos/{id}/analysis-runs` oder `api analysis run` legt einen Lauf `queued` mit einem Auftrag `analysis.run` an; der Worker führt die Stufen nach dem Abhängigkeitsplan aus, `analysis_run.stages` zeigt den Stand je Stufe und `job.progress` den Fortschritt. `POST /api/v1/analysis-runs/{id}/cancel` beendet den Lauf spätestens nach dem nächsten Stück von 2 s Video und dem Herzschlag (zusammen höchstens 15 s) mit `cancelled`. Abgelehnt werden mit 422 `video_unsuitable`: keine Arbeitskopie (`no_working_copy`), Bildrate unter 23,9 fps (`fps_too_low`), kürzere Bildseite unter 360 Pixel (`resolution_too_low`), Fenster länger als 6 Stunden (`video_too_long`). Je Video läuft höchstens ein Lauf gleichzeitig (409 `run_active`). Stürzt der Worker ab, setzt die Wiederaufnahme des Auftrags denselben Lauf ab der ersten nicht fertigen Stufe fort.
- **AC-2**: Die Kampfseite (Ansicht 12.4, Tab „Rounds“) zeigt für ein analysiertes Video beide Kämpfer mit Ecke und Namen, die geworfenen Schläge je Runde und Kämpfer und die Liste der Schläge; ein Klick auf eine Zahl springt zum ersten Schlag dieser Runde und Ecke, ein Klick auf einen Schlag eine Sekunde vor ihn.
- **AC-3**: In jedem Abschnitt `live_ring` werden beide Kämpfer und der Ringrichter verfolgt; jedes Bild ordnet jeden Kämpfer einer Gruppe A oder B zu. Auf 200 zufälligen Bildern der Startvideos (von Claude markiert) stimmt die Gruppe in mindestens 95 %. Schläge entstehen nur in Abschnitten `live_ring`.
- **AC-4**: Die Stufe `corners` gibt jeder Gruppe eine Ecke mit Methode (`gear_color`, `lineup`, `override`) und Sicherheit; `corners_confirmed` folgt der Regel im Sammelspec. Die Eckenbestätigung (Oberfläche mit je drei Bildausschnitten oder `api analysis confirm-corners`) sagt, welcher Kämpfer Gruppe A ist; hat die aufgelöste Aufstellung schon `corners_known = true`, wird nur die Gruppe zugeordnet, sonst entsteht zusätzlich eine Aufstellung mit Quelle `manual` und `corners_known = true` mit der gewählten Ecke. Ändert sich dadurch eine Ecke, startet ein neuer Lauf ab `corners`.
- **AC-5**: Runden entstehen aus Gong, Pausenzustand und geplanter Rundenlänge. Auf den Startvideos findet `gong-detector` Gongs mit F1 ab 0,8 (Treffer innerhalb 0,5 s), und Rundengrenzen liegen im Median höchstens 3 s neben den markierten. Gespeicherte `round_override` ersetzen die Erkennung für dieses Video; Speichern oder Zurücknehmen startet einen neuen Lauf ab `rounds`. Schläge in einer Pause oder außerhalb jeder Runde werden verworfen und in `stages` gezählt; findet die Stufe keine Runde, endet der Lauf erfolgreich mit dem Hinweis `no_rounds`, und Ereignisse haben keine Runde.
- **AC-6**: Vor dem Training liegen 20 Runden im Format `strike_labels_v1` vor, 10 aus Amateurvideos mit fester Kamera und 10 aus Fernsehkämpfen, von Claude über Kandidatenprüfung markiert und mit DVC versioniert. Zwei davon sind Bild für Bild vollständig markiert: Auf der ersten wird die Schwelle der Kandidatensuche gewählt, auf der zweiten findet sie mindestens 95 % der Schläge.
- **AC-7**: `strike-spotter` Version 1 lernt auf 16 Runden (Schwelle und Kalibrierung über Kreuzvalidierung nach Video innerhalb dieser 16); auf den 4 zurückgehaltenen Runden (2 Amateur, 2 Fernsehen) weicht die Zahl geworfener Schläge je Runde und Kämpfer höchstens 25 % von der Markierung ab. Der MLflow Lauf berichtet zusätzlich F1 auf Ereignisebene (Treffer innerhalb 0,2 s).
- **AC-8**: Jeder Schlag ist ein `strike` mit `actor_corner`, `limb` (`lead_hand` oder `rear_hand` über die laufende Auslage), `t_video_s` am Beginn der Streckung, `confidence` (kalibrierter Spitzenwert) und `evidence` (Box des Schlagenden in Anteilen des Bildes, Bereich ursprünglicher Bildindizes); `technique`, `target` und `outcome_probs` bleiben in Version 1 leer. Ein Schlag, in dessen Fenster weniger als 60 % der Bilder eine brauchbare Haltung haben, wird verworfen und gezählt.
- **AC-9**: Drei Referenzvideos (Amateur 720p mit 30 fps, Fernsehen 1080p mit 25 fps, Fernsehen 1080p mit 60 fps) durchlaufen die Kette des Durchstichs auf dem M5 Pro bei leerem Zwischenspeicher in höchstens 0,8 mal ihrer Dauer.
- **AC-10**: Ein zweiter Lauf ohne Änderung nutzt alle zwischengespeicherten Stufen und braucht höchstens 5 % der Zeit des ersten; ein Lauf `--from-stage strikes` mit neuer Modellversion rechnet nur `strikes`, `corners` und `write`; eine Eckenbestätigung rechnet nur `corners` und `write`.
- **AC-11**: Ein Fehler beendet den Lauf mit Code und Stufe (`decode_failed`, `non_constant_frame_rate`, `video_too_long`, `no_live_ring_segments`, `no_fighters_found`, `model_missing`, `model_load_failed`, `out_of_memory`, `media_deleted`, `cancelled`, `internal`); der bisher aktuelle Lauf bleibt aktuell. Hinweise ohne Abbruch stehen in `stages.<stufe>.warnings` (`ambiguous_groups`, `multiple_bouts_suspected`, `fighters_small`, `no_audio`, `no_rounds`, `rounds_mismatch`, `dropped_in_break`, `dropped_unusable_pose`). `write` schreibt alles in einer Transaktion oder nichts.
- **AC-12**: Speichern einer Abschnitts oder Rundenkorrektur oder einer Eckenbestätigung und das Einreihen des neuen Laufs geschehen in einer Transaktion; läuft schon ein Lauf (409 `run_active`) oder ist ein Lauf festgehalten (409 `run_pinned`, außer ein Admin setzt `unpin = true`), wird nichts gespeichert.
- **AC-13**: Ein Lauf eines Videos mit `start_s` und `end_s` (Abendaufnahme) liest nur Bilder und Ton in diesem Fenster; `t_video_s` bleibt die Zeit der ganzen Aufnahme.

## Decision

**Chosen option**: Ein Auftrag je Lauf mit Stufen nach Abhängigkeitsplan, Zwischenspeicher je Stufe, Gruppen A und B durch die ganze Kette und Ecken erst am Ende, regelbasierte Rollen und Runden im Durchstich, ein kleines kausales Zeitfaltungsnetz auf Körperpunkten als erstes Schlagmodell.

Kurze Begründung: Ein Auftrag mit Stufen ist einfacher zu betreiben als viele einzelne Aufträge und braucht dank Zwischenspeicher trotzdem keine Neuberechnung. Ecken erst am Ende zu vergeben macht eine Bestätigung billig und hält alle teuren Stufen unabhängig von der Aufstellung. Ein Zeitfaltungsnetz (TCN, ein Netz, das über ein Zeitfenster rechnet) auf Körperpunkten ist klein genug, um mit 20 Runden sinnvoll zu lernen, und läuft live ohne Umbau. Zweitbeste Wahl wäre ein Modell auf Bildausschnitten gewesen; es bräuchte deutlich mehr Markierungen.

## Feature design

### Dekodieren

`ffmpeg` liest die Arbeitskopie über eine Pipe: Fenster `start_s` bis `end_s` des Videos (genaue Suche), Videospur 0, bei mehr als 30 fps nur jedes zweite Bild, skaliert auf `ANALYSIS_DECODE_HEIGHT` (1080, höchstens die Originalhöhe), `rgb24`. Der ursprüngliche Bildindex wird mitgezählt und ergibt `t_video_s`. Ton getrennt: Spur 0, Mono, 16 kHz, `s16le`; ohne Tonspur Hinweis `no_audio`. Verarbeitet wird in Stücken von 2 s Video.

### Personen, Spuren, Körperhaltung

- `detect`: `person-detector` auf jedem Analysebild (auch außerhalb von `live_ring`, weil die Abschnittsart Personen braucht), Eingang 640 × 640 mit Rand, Personen ab Wert 0,35.
- `track`: `trackforge` (ByteTrack) mit zusätzlicher Aussehensprüfung über Farbverteilungen; Spuren enden an Schnitten.
- `pose`: `pose` auf den bis zu vier größten Personen je Bild, deren Fußpunkt nicht im obersten Siebtel des Bildes liegt; Ausschnitt aus dem dekodierten Bild, um 25 % vergrößert, Seitenverhältnis 3 zu 4. Körperpunkte mit Wert unter 0,3 gelten als fehlend (Maske), nie geraten. Glättung mit einem kausalen One Euro Filter. Ein Bild hat eine brauchbare Haltung, wenn mindestens 10 der 17 Punkte vorhanden sind, darunter beide Schultern.
- **Kamerabewegung**: je Bild Verschiebung und Maßstab der Kamera aus Phasenkorrelation auf verkleinerten Graubildern (160 Pixel breit) ohne die Personenboxen; alle Geschwindigkeiten in festen Bildkoordinaten werden damit ausgeglichen. Merkmale der Modelle sind sonst relativ zum eigenen Körper oder zum Gegner und damit von der Kamera unabhängig.
- Ist die mittlere Höhe der Kämpferboxen in `live_ring` unter 100 Pixel, steht `fighters_small` in den Hinweisen.

### Rollen und Gruppen (`groups`)

- **Aussehen** je Person und Bild: Farbverteilungen im HSV Raum (18 Stufen Farbton mal 4 Stufen Sättigung, normiert) für Hose (Fläche zwischen Hüften und Knien), Handschuhe (Kreis mit 0,25 Rumpflängen um die Handgelenke) und Oberkörper (Schultern bis Hüften); Abstand ist der Bhattacharyya Abstand, gemittelt über die drei Bereiche.
- **Rollen**: Boxwert je Spur über 1 s gemittelt: Anteil der Bilder mit beiden Handgelenken über Hüfthöhe und höchstens 1,5 Rumpflängen vom eigenen Kopf, plus Anteil, in dem die Schulterlinie zur anderen Person zeigt, plus Anteil mit Abstand zur anderen Person unter 6 Rumpflängen. Kämpfer sind die zwei Spuren mit dem höchsten Boxwert ab 1,5; der Ringrichter ist eine weitere Person mit Boxwert unter 1,0, die sich mindestens einmal je Minute zwischen beiden bewegt; alle anderen `other`. Schwellen in `analysis.toml`.
- **Gruppen**: Im ersten Stück, in dem beide Kämpfer mindestens 1 s gleichzeitig sichtbar sind, entstehen zwei Mittelpunkte aus ihrem Aussehen; A ist der Kämpfer, der dort weiter links steht. Danach wird jeder Kämpfer in jedem Bild der näheren Gruppe zugeordnet; gewechselt wird nur, wenn die andere Gruppe 0,5 s lang um mindestens 0,1 näher ist. Die Mittelpunkte werden laufend mit gelungenen Zuordnungen nachgeführt (gleitender Mittelwert über 60 s).
- **Prüfungen**: Liegen beide Mittelpunkte näher als 0,2 beieinander, steht `ambiguous_groups` in den Hinweisen und der Lauf braucht eine Bestätigung. Ist ein Kämpfer länger als 30 s weiter als 0,5 von beiden Mittelpunkten entfernt, steht `multiple_bouts_suspected` in den Hinweisen (Verweis auf die Abendaufnahmen) und der Lauf braucht eine Bestätigung.
- **Auslage** je Gruppe laufend: `orthodox`, wenn der linke Knöchel über die letzten 2 s überwiegend näher am Gegner ist, sonst `southpaw`; ein Wechsel gilt erst nach 1 s eindeutig anderer Lage. Fehlen die Knöchel, gilt die letzte Auslage.

### Ecken (`corners`)

- `gear_color`: je Gruppe Anteil roter minus Anteil blauer Farbtöne an Handschuhen, Kopfschutz und Oberteil über alle bisherigen Zuordnungen (`r_A`, `r_B`); haben beide verschiedene Vorzeichen, ist die Gruppe mit größerem `r` rot und die Sicherheit `min(1, Betrag von r_A minus r_B ÷ 0,5)`, sonst 0.
- `lineup`: ohne Farbbeleg wird die Aufstellung nur vorgeschlagen (Sicherheit 0).
- `override`: aus `corner_override`; die Gruppen eines neuen Laufs werden den gespeicherten Aussehensvektoren über den kleinsten Bhattacharyya Abstand zugeordnet; liegen beide Abstände näher als 0,1 beieinander, ist erneut eine Bestätigung nötig.
- Ergebnis in `analysis_run.corner_map`; `needs_corner_confirmation`, wenn `corners_confirmed` falsch ist.
- **Ausschnitte**: je Gruppe drei Bilder aus verschiedenen Runden unter `analysis/<schlüssel der stufe groups>/crops/`, ausgeliefert über signierte Adressen (Spec 0001).
- Jedes Video braucht seine eigene Zuordnung; die Bestätigung eines Videos gilt nicht für ein zweites.

### Ton und Runden

- `audio`: Log Mel Merkmale (64 Bänder, 10 ms Schritt); `gong-detector` (kleines Faltungsnetz auf Fenstern von 1 s) liefert Gongkandidaten ab Wert 0,6.
- `rounds` im Durchstich, Zustand je Sekunde: `fighting`, wenn beide Kämpfer im Bild sind, ihr Abstand unter 6 Rumpflängen liegt und sich mindestens einer schneller als 0,3 Rumpflängen je Sekunde bewegt; `break`, wenn die Kämpfer 20 s lang weiter als 8 Rumpflängen auseinander sind oder sitzen (Hüfte unter Kniehöhe plus 0,2), oder mindestens zwei zusätzliche Personen im Ring sind, oder die Abschnitte überwiegend `crowd`, `closeup`, `graphic` sind. Grenzen rasten auf Gongkandidaten innerhalb 3 s ein; die geplante Rundenlänge (`bout.scheduled_round_length_s`, sonst Regelwerk, sonst 180 s) zieht ein Rundenende innerhalb 15 s auf Beginn plus Länge. Ohne Ton entscheidet nur der Zustand. Rundenzählung und Abgleich mit der geplanten Zahl: Weicht sie ab und ist ein Ergebnis mit Punktentscheidung schon aufgelöst, steht `rounds_mismatch` in den Hinweisen. Ab Slice 4 übernimmt `bout-state` (Teilspec Ereignisse und Ring).
- Mit `round_override` schreibt die Stufe die Runden von Hand als `round_segment` mit `source = manual`.

### Startmarkierungen (`strike_labels_v1`)

Ablage im ML Repository unter `data/labels/strikes/seed_v1/<bout_video_id>/<runde>.json`, versioniert mit DVC:

```json
{
  "format": "strike_labels_v1",
  "bout_video_id": "…",
  "media_sha256": "…",
  "round": 1,
  "t_start_s": 63.2,
  "t_end_s": 243.1,
  "complete": true,
  "labeled_by": "claude",
  "method": "candidate_review_v1",
  "strikes": [{"t_s": 71.40, "group": "A", "hand": "left", "limb": "lead_hand", "technique": null, "target": null, "outcome": null, "impact_rating": null}],
  "reviewed_windows": [[63.2, 243.1]],
  "segments": [{"start_s": 63.2, "end_s": 120.0, "kind": "live_ring"}],
  "gongs": [63.0, 243.4],
  "group_checks": [{"t_s": 80.0, "group_of_left_fighter": "A"}]
}
```

Spec F füllt `technique`, `target`, `outcome` und `impact_rating` später. `reviewed_windows` sind die Zeiten, die Claude tatsächlich gesehen hat; nur dort gelten fehlende Schläge als Gegenbeispiel.

Ablauf: Die Stufen bis `groups` laufen über die 20 Startvideos; `ml/scripts/strike_candidates.py` sucht Spitzen der Handgelenkgeschwindigkeit mit niedriger Schwelle, zeichnet je Kandidat einen Bildstreifen (0,3 s davor bis 0,4 s danach, beide Kämpfer mit Gruppenfarbe) und ergänzt 10 % Zufallsfenster; Claude entscheidet je Streifen Schlag ja oder nein, Gruppe und Hand. Zwei Runden markiert Claude Bild für Bild in Streifen zu 1 s (Schwelle nach AC-6). Gongs: Kandidaten aus Lautstärkespitzen und Bilder des Spektrums, gegengeprüft am Bild. Abschnittsarten der Fernsehvideos und 200 Gruppenprüfungen (`group_checks`) im selben Durchgang.

### Erstes Schlagmodell (`strike-spotter` Version 1)

- **Eingang**: Tensor `[1, 60, 2, 76]`: 60 Bilder zu 30 Hz (2 s, davon 0,5 s nach dem bewerteten Zeitpunkt), zwei Kämpfer (eigene Gruppe, Gegner), je 76 Werte: 17 Punkte mal (x, y) relativ zur eigenen Hüftmitte geteilt durch die Rumpflänge (fehlen die Hüften: Schultermitte und Schulterbreite), 17 Masken (1 vorhanden, 0 fehlend, fehlende Punkte auf 0), Geschwindigkeit beider Handgelenke (4), Vektor zur Hüfte des Gegners (2), Abstand beider Handgelenke zum Kopf des Gegners (2), dazu 0 bei fehlendem Gegner und eine Gegnermaske im letzten Wert.
- **Netz**: ein gemeinsamer Kodierer je Kämpfer (gleiche Gewichte für A und B), kausales Zeitfaltungsnetz mit wachsenden Abständen; Ausgang je Kämpfer zwei Werte (linke, rechte Hand): Wahrscheinlichkeit, dass 0,5 s vor dem Fensterende eine Streckung beginnt. Aufgerufen wird es je Analysebild mit festem Fenster, offline wie live.
- **Training**: Ziel als Glocke mit 2 Bildern Breite um jeden markierten Beginn; Gegenbeispiele nur aus `reviewed_windows`; Verlust Focal BCE; Spiegeln (links und rechts tauschen), Drehung bis 15 Grad, Maßstab 0,8 bis 1,25, leichte Perspektive, Zeitdehnung 0,8 bis 1,25, Rauschen und Ausfall von Punkten (10 %), ausgelassene Bilder.
- **Auswertung**: Ein Schlag beginnt bei `p`, wenn der Wert dort über τ liegt und im Bereich `p` minus 0,2 s bis `p` plus 0,25 s der höchste derselben Hand ist (braucht 0,25 s Vorlauf). τ und die Kalibrierung des Werts (Platt) kommen aus der Kreuzvalidierung und stehen in `model.json`.
- **Hand zu Gliedmaße**: `left` ist bei `orthodox` die Führhand (`lead_hand`), bei `southpaw` die Schlaghand (`rear_hand`); maßgeblich ist die Auslage zum Schlagbeginn.

### Schreiben (`write`)

In einer Transaktion: alle `round_segment`, dann alle Ereignisse mit Ecken aus `corner_map`, `seq` nach Zusagezeit (Sammelspec), `round` und `t_round_s` aus den Runden, Kontextfelder (`combo_index`, ab Slice 4 `counter`, `in_clinch`, `on_ropes`), `taxonomy_version` aus der geltenden Taxonomie, `schema_version` aus dem Vertrag `BoutEvent`; ab Slice 4 dazu `ring_track`. Danach wird der Lauf nach Spec 0002 aktuell (auch mit offener Eckenbestätigung, dann mit `needs_corner_confirmation`).

### Datenmodell (Tabellen dieses Teilspecs)

`round_override`: `id`, `bout_video_id`, `round`, `start_s`, `end_s`, `break_end_s` (leer in der letzten Runde), `reason`, `actor_kind` (`user`, `cli`), `created_by` (bei `user`), `created_at`, `revoked_at`; eindeutig (`bout_video_id`, `round`) für nicht zurückgenommene Zeilen.

`corner_override`: `id`, `bout_video_id`, `appearance` (jsonb: normierte Farbverteilungen von A und B aus dem bestätigten Lauf), `a_fighter_id`, `b_fighter_id`, `a_corner` (`red`, `blue`), `reason`, `actor_kind`, `created_by`, `created_at`, `revoked_at`; höchstens eine nicht zurückgenommene Zeile je Video.

Neue Felder an `analysis_run` (Spec 0002): `stages`, `from_stage`, `corner_map`, `needs_corner_confirmation`.

### API surface

| Endpoint | Method | Key inputs | Key outputs | Auth | Key errors |
|---|---|---|---|---|---|
| `/api/v1/bout-videos/{id}/analysis-runs` | POST | `from_stage` (optional), `base_run_id` (optional, Standard aktueller Lauf) | Lauf (`queued`), 202 | angemeldet | 404, 409 `run_active`, 422 `video_unsuitable`, `stage_unavailable` |
| `/api/v1/bout-videos/{id}/analysis-runs` | GET | `cursor`, `limit` | Läufe des Videos, neuester zuerst, mit `is_current` | angemeldet | 404 |
| `/api/v1/analysis-runs/{id}` | GET | | Status, `stages` (je Stufe `status`, Zeiten, `cache_hit`, `warnings`), Fortschritt, Modellversionen, Fehlercode, `corner_map`, `needs_corner_confirmation`, Vorschlag je Gruppe (`corner`, `fighter_id`, `confidence`, `method`, `crop_urls`) | angemeldet | 404 |
| `/api/v1/analysis-runs/{id}/cancel` | POST | | Lauf | angemeldet | 404, 409 (schon beendet) |
| `/api/v1/bouts/{id}/corner-confirmation` | POST | `analysis_run_id`, `a_fighter_id`, `a_corner` (nur wenn die Aufstellung keine Ecken kennt), `reason`, `unpin` | Aufstellung, neuer Lauf falls nötig | angemeldet (`unpin` nur Admin) | 404, 409 (`run_active`, `run_pinned`, Lauf nicht `succeeded`), 422 (Kämpfer nicht in der Aufstellung, `a_corner` widerspricht bekannten Ecken) |
| `/api/v1/bout-videos/{id}/round-overrides` | GET | | gültige Rundenkorrekturen | angemeldet | 404 |
| `/api/v1/bout-videos/{id}/round-overrides` | PUT | `rounds` (vollständige Liste, ersetzt alle bisherigen), `reason`, `unpin` | Rundenzeiten, neuer Lauf | angemeldet | 404, 409, 422 (überlappend, außerhalb des Fensters) |
| `/api/v1/bout-videos/{id}/round-overrides` | DELETE | `reason` | neuer Lauf | angemeldet | 404, 409 |

Jede Bestätigung und jede Handkorrektur steht im Prüfpfad.

### Value sourcing

| Aktion | Wert | Quelle |
|---|---|---|
| Lauf starten | Eignung | `media_asset` der Arbeitskopie (`fps_num`, `fps_den`, `width`, `height`, `duration_s`) und Fenster des `bout_video` |
| Dekodieren | `t_video_s` | ursprünglicher Bildindex mal `fps_den` durch `fps_num` (Spec 0001) |
| Stufe | Schlüssel | Regel im Sammelspec |
| Gruppen | Anfangsmittelpunkte | erstes Stück mit beiden Kämpfern; A links |
| Ecke | Methode, Sicherheit | Farbwerte, Aufstellung, `corner_override` |
| Ecke | bestätigt | Regel `corners_confirmed` im Sammelspec |
| Runden | geplante Länge | `bout.scheduled_round_length_s`, sonst Regelwerk, sonst 180 s |
| Schlag | `limb` | laufende Auslage der Gruppe zum Schlagbeginn |
| Schlag | `confidence` | kalibrierter Spitzenwert des Modells |
| Schlag | `evidence.bbox` | Box des Schlagenden zum Beginn, in Anteilen von Breite und Höhe des Bildes |
| Schlag | `evidence.frames` | ursprüngliche Bildindizes von Beginn minus 3 bis Beginn plus 6 Analysebilder |
| Ereignis | `seq` | Zusagezeit, dann `t_video_s`, dann Art (Sammelspec) |
| Ereignis | `taxonomy_version`, `schema_version` | geltende Taxonomie, Version des Vertrags `BoutEvent` |
| Kampfseite | Zahlen | `GET /api/v1/bouts/{id}/stats` (Spec 0002) |
| Kampfseite | Sprungziel | `t_video_s` des ersten Schlags aus `GET /api/v1/bouts/{id}/events` |

### Key invariants
- Je Video höchstens ein Lauf `queued` oder `running`.
- Kein Ergebnis zur Zeit `t` hängt von Daten nach `t + L` seiner Art ab.
- Schläge nur in Abschnitten `live_ring` und innerhalb von Runden.
- Ein Lauf mit gleichem Schlüssel einer Stufe liefert dieselben Dateien (auf derselben Ausführungsart).
- Ein fehlgeschlagener oder abgebrochener Lauf wird nie aktuell; `write` ist ganz oder gar nicht geschrieben.

### Security model
Alle Endpunkte für angemeldete Nutzer (`admin`, `analyst`); Festhalten lösen nur `admin`. Bildausschnitte nur über signierte Adressen. Bestätigungen und Handkorrekturen im Prüfpfad mit Person oder `cli`.

### Critical test scenarios
- Happy path: Amateurvideo hochladen, Lauf startet, Ecken über Farbe bestätigt, Kampfseite zeigt Schläge je Runde, Klick springt, verifies **AC-1**, **AC-2**, **AC-4**, **AC-8**.
- Fernsehvideo mit Schnitten: Gruppen bleiben gleich, Schläge nur in `live_ring`, Gruppenprüfung mindestens 95 %, verifies **AC-3**.
- Eckenbestätigung: Lauf ohne Farbbeleg setzt `needs_corner_confirmation`; Bestätigung mit getauschter Ecke rechnet nur `corners` und `write`; Korrekturen werden über die Gruppen übertragen, verifies **AC-4**, **AC-10**.
- Runden: Gong F1 und Grenzfehler auf den Startvideos; Rundenkorrektur ersetzt die erkannten im nächsten Lauf; Video ohne Runden endet mit `no_rounds`, verifies **AC-5**.
- Startmarkierungen: Schwelle auf der ersten vollständigen Runde, mindestens 95 % auf der zweiten, verifies **AC-6**.
- Modell: Abweichung auf den vier zurückgehaltenen Runden höchstens 25 %, verifies **AC-7**.
- Tempo: drei Referenzvideos höchstens 0,8 mal Dauer, verifies **AC-9**.
- Zwischenspeicher: zweiter Lauf unter 5 %; `--from-stage strikes` rechnet nur drei Stufen, verifies **AC-10**.
- Fehler: Video ohne Kämpfer endet `no_fighters_found`, der alte Lauf bleibt aktuell; Absturz in `strikes` setzt denselben Lauf dort fort; Abbruch während `pose` endet nach höchstens 15 s, verifies **AC-1**, **AC-11**.
- Gleichzeitig: Rundenkorrektur während eines laufenden Laufs ergibt 409 und speichert nichts, verifies **AC-12**.
- Fenster: Abschnitt einer Abendaufnahme liest nur sein Fenster, verifies **AC-13**.
- Ungeeignet: 20 fps ergibt 422 `fps_too_low`, 23,976 fps läuft, verifies **AC-1**.

## Build plan

Slice 1 (Durchstich):
1. Tempotest von `person-detector` und `pose` mit CoreML auf dem M5 Pro (entscheidet über Erkennung auf jedem oder jedem zweiten Bild und RTMPose oder RTMO), satisfies **AC-9**
2. Stufenrahmen `vision::pipeline` mit `push`, `flush`, Taktgeber, Zwischenspeicher, Auftrag `analysis.run` mit Fortsetzung, Fortschritt, Abbruch, Fehlercodes; `analysis.toml`; Endpunkte und Befehle zum Starten, Auflisten, Abfragen, Abbrechen; Felder an `analysis_run`, satisfies **AC-1**, **AC-10**, **AC-11**, **AC-13**
3. `decode`, `audio`, `shots`, `segments` (Grundteil aus dem Teilspec Vorverarbeitung), satisfies **AC-1**, **AC-3**, **AC-13**
4. `detect`, `track`, `pose` mit Kamerabewegung und Brauchbarkeit, satisfies **AC-3**, **AC-8**
5. `groups` mit Rollen, Gruppen, Auslage, Prüfungen und Ausschnitten, satisfies **AC-3**
6. 20 Startvideos wählen (Claude sucht öffentliche Kämpfe, lädt sie mit `yt-dlp` herunter und über Ansicht 12.3 hoch, legt fehlende Kämpfer und Kämpfe an); Startmarkierungen samt Gongs, Abschnittsarten und Gruppenprüfungen, satisfies **AC-6**
7. `gong-detector` Version 1, `rounds` im Durchstich, `round_override` mit Endpunkten und Befehlen, satisfies **AC-5**, **AC-12**
8. `strike-spotter` Version 1 trainieren, kalibrieren, exportieren, veröffentlichen; Stufe `strikes`, satisfies **AC-7**, **AC-8**
9. `corners` mit `corner_override`, Eckenbestätigung in Oberfläche und Befehl; `write` in einer Transaktion, satisfies **AC-4**, **AC-11**, **AC-12**
10. Kampfseite 12.4 Tab „Rounds“ mit Sprung ins Video; Tempomessung auf drei Referenzvideos, satisfies **AC-2**, **AC-9**
