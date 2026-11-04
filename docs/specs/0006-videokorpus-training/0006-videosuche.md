# 0006a. Videosuche und Zuordnung

## Summary

BoxingGPT sucht selbst öffentliche Videos zu den Kämpfen und Events in seiner Datenbank, bewertet jeden Treffer mit einem Zuordnungswert, lädt das beste Video je Kampf und ordnet es zu, wenn die Zuordnung sicher ist. Unsichere Fälle prüft Claude per Befehl an einem Bilderbogen aus dem Video. Jedes zugeordnete Video bringt Ergebnis, Methode, Abbruchrunde, Niederschläge und veröffentlichte Schlagzahlen als schwache Markierungen mit (Werte, die nicht von Hand am Video markiert wurden, aber zum Kampf gehören). Herkunft (Link, Kanal, Rechteinhaber) wird gespeichert, aber nie in Oberfläche oder API gezeigt.

## Requirements

**User stories**:
- Als System will ich zu jedem Kampf und Event in der Datenbank selbst öffentliche Videos finden, damit der Korpus ohne Handarbeit wächst.
- Als Claude will ich unsichere Zuordnungen per Befehl mit allen Angaben und einem Bilderbogen prüfen und entscheiden.
- Als Analyst will ich je Kampf sehen, welche Videos gefunden, zugeordnet oder verworfen wurden, und ein Video selbst zuordnen oder verwerfen.
- Als ML Werkbank will ich den Korpus samt schwacher Markierungen und Jugendkennzeichen als Datei bekommen.

**Acceptance criteria**:
- **AC-1**: `video.search` für einen Kampf fragt YouTube über `yt-dlp` nur nach Metadaten ab (`ytsearch20:`, ohne Download), zuerst mit zwei Anfragen: `<Name A> vs <Name B>` und `<Nachname A> <Nachname B> <Jahr>` (Anzeigenamen der aufgelösten Aufstellung, Rot zuerst, gefaltet). Erreicht kein Treffer 0,55, folgen zwei weitere: `<Name B> vs <Name A>` und `<Eventname> <Jahr>`; für Ringnamen und Schreibweisen aus `fighter_alias` je eine weitere Anfrage, höchstens 6 je Kampf. Jeder Treffer wird ein `video_item` und je Treffer und Kampf eine `video_match` Zeile mit Wert und Merkmalen. Eine zweite Suche legt keine doppelten Zeilen an, sondern aktualisiert `last_checked_at`.
- **AC-2**: Für ein Event (Abend, Turnier) sucht `video.search` mit Eventname, Ort und Datum nach ganzen Abendaufnahmen; Treffer der Art `evening` werden dem Event zugeordnet, nicht einem Kampf.
- **AC-3**: `video.channel_scan` liest für jeden aktiven Eintrag in `video_channel` die Liste der Uploads (nur Metadaten) und gleicht jedes neue Video gegen alle Kämpfe ab, deren Datum zwischen 3 Jahren vor und 1 Tag nach dem Uploaddatum liegt und von deren Kämpfern mindestens ein Name in Titel oder Beschreibung steht.
- **AC-4**: `api video add <url> [--bout <id> | --event <id>]` und `POST /api/v1/video-items` lesen die Metadaten eines einzelnen Links; mit Kampf oder Event wird die Zuordnung als `proposed` mit `decided_by` `cli` oder `user` angelegt und nach Download und Qualitätsprüfung ohne Wertschwelle zugeordnet; ohne Ziel läuft der normale Abgleich. Ein Link, den `yt-dlp` keiner Plattform zuordnen kann, ergibt `unsupported_url`; erkannte Plattformen außerhalb der Liste in `video_item.platform` werden `other`. Zuordnungen von Hand (`cli`, `user`) laden auch bei vollem Speicherbudget.
- **AC-5**: Der Zuordnungswert folgt `match_rules_v1` (Gewichte und Schwellen in `backend/config/corpus.toml`, Tabelle unten). Ab 0,85 wird nach Download und Qualitätsprüfung automatisch zugeordnet, sofern `VIDEO_AUTO_LINK` an ist; von 0,55 bis unter 0,85 kommt die Zuordnung in die Prüfliste für Claude; unter 0,55 wird sie mit `low_score` verworfen. Besteht für dasselbe Paar von Kämpfern ein zweiter Kampf (Rückkampf) und belegen weder Datum noch Event den richtigen, ist der Wert höchstens 0,60. Liegt das Uploaddatum vor dem Kampfdatum (Vorschau, Pressekonferenz), ist der Wert höchstens 0,30. Verglichen wird mit „mindestens“ auf den auf drei Stellen gerundeten Wert. Ohne beide Namen im Titel liegt der Wert höchstens bei 0,70; solche Videos ordnet nie das System allein zu. Ein Video der Art `single_bout` ist höchstens einem Kampf zugeordnet.
- **AC-6**: Bevor `VIDEO_AUTO_LINK` eingeschaltet wird, prüft Claude 200 zufällige Zuordnungen mit Wert ab 0,85 an ihrem Bilderbogen (diese Videos sind schon geladen, weil der beste Treffer ab 0,55 immer geladen wird, und stehen als `proposed` in der Prüfliste); mindestens 98 % müssen stimmen, sonst werden die Gewichte angepasst und erneut geprüft. Ergebnis und Gewichtsstand stehen im Prüfpfad (`video.precision_check`).
- **AC-7**: Die Art eines Videos (`single_bout`, `evening`, `highlight`, `compilation`, `unknown`) folgt den Regeln in `corpus.toml`: `compilation` bei Sammelwörtern im Titel (etwa „top 10“, „best knockouts“, „all fights“), `highlight`, wenn die Dauer unter 60 % der kürzesten plausiblen Kampfdauer liegt, `evening`, wenn mindestens 3 verschiedene Kämpfe desselben Events im Titel oder in der Beschreibung genannt sind oder die Dauer mindestens 3 Stunden beträgt, sonst `single_bout`. Kürzeste plausible Kampfdauer: bei Punktentscheidung geplante Runden mal Rundenlänge; bei Abbruch die vollen Runden davor mal Rundenlänge plus `end_time_s` (mindestens 30 s), ohne `end_time_s` die Runden bis zum Abbruch; ohne Ergebnis 60 s. `highlight` und `compilation` werden gespeichert, aber weder geladen noch zugeordnet.
- **AC-8**: Vor dem Download wird verworfen (Grund in `reject_reason`): nicht öffentlich ohne Anmeldung (`needs_login`), länderbeschränkt (`geo_blocked`), noch laufender Livestream (`live`, erneut geprüft nach 24 Stunden), beste Höhe unter 480 Pixeln (`low_resolution`), unter 24 Bildern je Sekunde (`low_fps`), länger als 12 Stunden (`too_long`). Nach der Arbeitskopie gelten die Werte von ffprobe; widersprechen sie der Prüfung, wird mit demselben Grund verworfen und das Medium gelöscht.
- **AC-9**: Je Kampf wird nur das beste Video geladen: höchster Wert, dann größte Höhe bis 1080, dann höchste Bildrate; die übrigen Treffer über 0,55 werden `alternate` und rücken nach, wenn das beste verworfen wird. Download über `yt-dlp -f "bv*[height<=1080]+ba/b[height<=1080]" -S "res:1080,fps" --limit-rate $VIDEO_DOWNLOAD_RATE_LIMIT`, danach `media.normalize` (Spec 0001); ist die Arbeitskopie fertig, werden Zeile und Datei des Originals gelöscht (nur die Arbeitskopie bleibt). Die Auswahl des besten Treffers sperrt die Zeile des Kampfes in `video_search_state` (`SELECT … FOR UPDATE`), damit zwei Suchen nicht zwei Downloads auslösen. Findet ein späterer Kanalscan einen besseren Upload eines schon zugeordneten Kampfes, wird er `alternate` und nie automatisch getauscht. Ist der vom Korpus belegte Speicher mindestens `VIDEO_STORAGE_BUDGET_GB`, bleiben automatische Downloads in `queued` mit dem Hinweis `budget`.
- **AC-10**: Beim Zuordnen zu einem Kampf entsteht in einer Transaktion ein `bout_video` (`linked_by = video_search`, `link_confidence` gleich dem Wert); hat der Kampf noch kein Hauptvideo, wird es Hauptvideo, ein vorhandenes Hauptvideo wird nie automatisch ersetzt. Danach wird `analysis.run` eingereiht, wobei nie mehr als `CORPUS_ANALYSIS_MAX_QUEUED` Läufe aus dem Korpus gleichzeitig warten. Beim Zuordnen zu einem Event entsteht `event_recording` mit `recording.split` (Spec 0004e); die daraus entstehenden `bout_video` Zeilen (`linked_by = evening_split`) gehören wie alle anderen zum Korpus. Jede Zuordnung und jedes Verwerfen von Hand steht im Prüfpfad (`video.link`, `video.reject`).
- **AC-11**: Endet der erste Lauf eines zugeordneten Videos mit dem Hinweis `rounds_mismatch`, oder liegt die Abbruchrunde aus dem Ergebnis hinter der letzten erkannten Runde, wird die Zuordnung als `suspect` markiert und kommt in die Prüfliste; solche Videos werden weder markiert noch in Prüfmengen aufgenommen, bis Claude oder ein Nutzer entschieden hat. Endet der Lauf mit `no_live_ring_segments` oder `no_fighters_found`, wird die Zuordnung `suspect` mit genau diesem Grund; verwirft Claude sie danach als `unsuitable`, wird das Medium gelöscht. Nichts wird ohne diese Prüfung gelöscht, weil frühe Modelle solche Fehler auch bei brauchbaren Videos melden können.
- **AC-12**: Je Plattform gilt ein Mindestabstand zwischen Metadatenabrufen (`VIDEO_SEARCH_MIN_INTERVAL_MS`), ein Tageslimit (`VIDEO_SEARCH_DAILY_LIMIT`), genau ein Download gleichzeitig mit `VIDEO_DOWNLOAD_RATE_LIMIT`; keine Anmeldung, keine Cookies, keine Proxys, keine Umgehung von Prüfungen. Meldet die Plattform HTTP 429 oder eine Botprüfung („Sign in to confirm“), oder scheitern 3 Abrufe verschiedener Videos in 10 Minuten nacheinander, pausiert der Korpus diese Plattform 24 Stunden; `api video status` und 12.9 zeigen die Pause. Ein Fehler, der nur ein Video betrifft (entfernt, privat, länderbeschränkt), verwirft nur dieses Video mit `unavailable` oder dem passenden Grund. Gezählt wird jeder Aufruf von `yt-dlp`, der das Netz erreicht (Suche, Kanalliste, Metadaten, Download); je Lauf von `video.schedule` werden höchstens ein Sechsundneunzigstel des Tageslimits (aufgerundet) eingereiht.
- **AC-13**: Reihenfolge: `video.schedule` sucht zuerst ungesuchte Kämpfe und Events nach `priority`, bei Gleichstand das neuere Datum zuerst. Startwerte in `corpus.toml`: Grundwert 0, Vergleichsdaten vorhanden plus 40, Amateur plus 20, Ergebnis durch Abbruch plus 10, Kampf in Deutschland plus 10, Datum ab 2015 plus 10; Events erhalten den höchsten Wert ihrer Kämpfe. Angesetzte Kämpfe werden erst ab dem Tag nach dem Kampf gesucht. Ohne Treffer wird nach 90 Tagen erneut gesucht; mit zugeordnetem Video nicht mehr (neue Uploads kommen über die Kanäle).
- **AC-14**: `video_item` speichert Link, Plattform, Kanal, Hochlader, Rechteinhaber (Kanalname, außer die Beschreibung nennt ausdrücklich einen anderen), Uploaddatum, Abrufdatum, Dauer, Auflösung, Bildrate und die Metadaten von `yt-dlp`. Diese Herkunft erscheint nur in den Befehlen `api video …`; keine API Antwort und keine Ansicht nennt Link, Kanal, Hochlader oder Rechteinhaber, und Vorschaubilder kommen aus unserem eigenen Speicher.
- **AC-15**: Jede Zuordnung und jeder Kampf in 12.9 trägt `youth`, wenn ein Teilnehmer den Altersstatus `minor` hat oder das Regelwerk `u19`, `u17` oder `u15` ist (Spec 0003). Jugendvideos werden wie alle anderen geladen und genutzt.
- **AC-16**: `api ml export-corpus --out <datei>` schreibt eine Parquet Datei mit einer Zeile je `bout_video` mit gültigem Medium: Kennungen (`bout_video_id`, `bout_id`, `event_id`, `media_sha256`), Bildrate, Auflösung, Art, Ebene, Geschlecht, Gewichtsklasse, Regelwerk, `youth`, `is_primary`, `suspect`, `corners_confirmed` und `corner_map` des aktuellen Laufs, Ergebnis (Sieger als Kämpfer, Methode, `end_round`, `end_time_s`), Niederschläge, Schlagzahlen je Runde und Kategorie, ob Punktzettel vorliegen, Mitgliedschaft in Prüfmengen und reservierte Events. Zeilen aus Abendaufnahmen (`linked_by = evening_split`) sind dabei. `corners_confirmed` folgt der Regel aus Spec 0004a (wahr, wenn der aktuelle Lauf `needs_corner_confirmation = false` hat). Keine Herkunftsangaben.
- **AC-17**: Löschen über `DELETE /api/v1/media/{id}` (Spec 0002) gilt auch für Korpusvideos; der Auftrag `media.deleted` setzt `video_item.download_status = deleted`, leert `media_asset_id`, entfernt Bilderbogen, Vorschaubild, Prüfclips und Merkmalskopien dieses Mediums (Teilspec Markieren) und sorgt dafür, dass das Video nie wieder automatisch geladen wird. Markierungen (Zeitpunkte und Merkmale) bleiben.
- **AC-18**: Ansicht 12.9 zeigt je Kampf die Treffer mit Vorschaubild, Titel, Dauer, Auflösung, Bildrate, Wert, Art, Status, `youth` und `suspect`; Aktionen: jetzt suchen, zuordnen, verwerfen mit Grund, Link hinzufügen, löschen (nur Admin, mit Bestätigung). Zustände: noch nicht gesucht, Suche läuft, keine Treffer, Plattform pausiert, Speicher voll.

## Decision

**Chosen option**: Eigener Suchablauf in Rust um `yt-dlp` herum (nur Metadaten für die Suche, Download nur für den besten Treffer je Kampf), regelbasierter Zuordnungswert mit Prüfliste für Claude, Herkunft nur intern.

Kurze Begründung: Die Datenbank hat tausende Kämpfe; nur eine automatische Suche wächst mit ihr. `yt-dlp` liest Suche, Kanäle und Videos vieler Plattformen ohne Schlüssel und Kontingent, die offizielle YouTube Schnittstelle erlaubt dagegen nur rund 100 Suchen am Tag und lädt keine Videos. Regeln statt eines gelernten Abgleichs, weil es noch keine bestätigten Paare zum Lernen gibt und Regeln sich erklären lassen; das ist dasselbe Muster wie der Abgleich der Kämpfer in Spec 0003. Zweitbeste Wahl wäre ein von Claude gepflegter Korpus aus einzeln eingetragenen Links gewesen; einfach, aber er wächst nur so schnell, wie jemand sucht.

## Feature design

### Ablauf

1. `video.schedule` (alle 15 Minuten) reiht fällige Suchen nach Vorrang im Tageslimit ein, dazu fällige Kanalscans, Downloads im Speicherbudget und Korpusläufe bis `CORPUS_ANALYSIS_MAX_QUEUED`.
2. `video.search` oder `video.channel_scan` legen `video_item` und `video_match` an und rechnen Wert und Art.
3. Je Kampf wird der beste Treffer ab 0,55, der die Qualitätsprüfung vor dem Download besteht, zum Download eingereiht (`video.download`), danach `media.normalize` im Analyseworker.
4. `video.link` nach der Arbeitskopie: Prüfung mit ffprobe, Vorschaubild und Bilderbogen (12 Bilder, gleichmäßig über das Video verteilt) in den Speicher, dann automatische Zuordnung ab 0,85 (wenn `VIDEO_AUTO_LINK`) oder Prüfliste.
5. Nach dem ersten Lauf: Nachprüfung nach AC-11.

### Zuordnungswert `match_rules_v1`

Namen werden wie in Spec 0003 gefaltet (Kleinschrift, ohne Akzente, ohne Satzzeichen); ein Name gilt als gefunden, wenn Nachname und mindestens der erste Buchstabe des Vornamens oder der volle Ringname vorkommen.

| Merkmal | Startgewicht |
|---|---|
| beide Kämpfer im Titel | 0,45 |
| beide nur in der Beschreibung | 0,25 |
| genau ein Kämpfer im Titel | 0,15 |
| der andere Kämpfer zusätzlich in der Beschreibung | 0,10 |
| Eventname oder Turniername im Titel oder in der Beschreibung | 0,15 |
| Datum belegt (Jahr im Titel oder Upload höchstens 30 Tage nach dem Kampf) | 0,15 |
| Dauer passt (mindestens kürzeste plausible Kampfdauer, höchstens 3 Stunden) | 0,10 |
| Kanal aus `video_channel` der Art `federation`, `promoter` oder `broadcaster` | 0,05 |

Der Wert ist die Summe, höchstens 1. Rückkampfregel nach AC-5. Gewichte, Schwellen und Sammelwörter stehen in `corpus.toml`; eine Änderung erhöht `rules_version`, alte Zuordnungen behalten ihre Version.

### Datenmodell (Tabellen dieses Teilspecs)

`video_item`
| Feld | Typ | Pflicht | Hinweis |
|---|---|---|---|
| `id` | uuid (v7) | ja | |
| `platform` | text | ja | `youtube`, `facebook`, `vimeo`, `twitch`, `dailymotion`, `other` |
| `external_id` | text | ja | Kennung auf der Plattform; eindeutig mit `platform` |
| `url` | text | ja | nur intern |
| `title` | text | ja | |
| `description` | text | nein | erste 5000 Zeichen |
| `channel_id`, `channel_name`, `uploader`, `rights_holder` | text | nein | nur intern |
| `upload_date` | date | nein | |
| `duration_s` | float8 | nein | |
| `best_height` | int | nein | |
| `best_fps` | float8 | nein | |
| `availability` | text | ja | `public`, `unlisted`, `needs_login`, `geo_blocked`, `removed`, `live`, `unknown` |
| `kind` | text | ja | `single_bout`, `evening`, `highlight`, `compilation`, `unknown` |
| `download_status` | text | ja | `none`, `queued`, `downloading`, `downloaded`, `failed`, `deleted` |
| `download_error` | text | nein | Fehlercode |
| `media_asset_id` | uuid | nein | Arbeitskopie; `ON DELETE SET NULL` |
| `thumb_key`, `sheet_key` | text | nein | Vorschaubild und Bilderbogen im Medienspeicher |
| `info` | jsonb | ja | Metadaten von `yt-dlp` ohne Formatliste |
| `first_seen_at`, `last_checked_at`, `fetched_at` | timestamptz | ja, ja, nein | `fetched_at` beim Download |

`video_match`
| Feld | Typ | Pflicht | Hinweis |
|---|---|---|---|
| `id` | uuid (v7) | ja | |
| `video_item_id` | uuid | ja | |
| `bout_id`, `event_id` | uuid | genau eins | Check |
| `score` | numeric(4,3) | ja | 0 bis 1 |
| `features` | jsonb | ja | erfüllte Merkmale mit Gewicht |
| `rules_version` | text | ja | `match_rules_v1` |
| `status` | text | ja | `proposed`, `linked`, `rejected`, `alternate` |
| `suspect`, `suspect_reason` | bool, text | ja, nein | AC-11 |
| `decided_by` | text | nein | `system`, `cli`, `user` |
| `decided_at` | timestamptz | nein | |
| `reject_reason` | text | nein | `low_score`, `wrong_bout`, `needs_login`, `geo_blocked`, `live`, `low_resolution`, `low_fps`, `too_long`, `unsuitable`, `highlight`, `compilation`, `duplicate`, `unavailable`, `other` |
| `bout_video_id`, `event_recording_id` | uuid | nein | nach dem Zuordnen |
| `created_at`, `updated_at` | timestamptz | ja | |

Eindeutig (`video_item_id`, `bout_id`) und (`video_item_id`, `event_id`) als Teilindizes; eindeutig (`video_item_id`) für Zeilen mit `status = linked` und gesetztem `bout_id` (ein Video gehört höchstens zu einem Kampf; Abendaufnahmen hängen am Event und werden über `recording.split` verteilt).

`video_search_state`: `target_kind` (`bout`, `event`), `target_id`, `priority` (int), `status` (`pending`, `searching`, `found`, `none_found`, `skipped`), `queries` (jsonb), `hits` (int), `last_searched_at`, `next_search_at`; Primärschlüssel (`target_kind`, `target_id`). Zeilen entstehen beim ersten Lauf von `video.schedule` und für jeden neuen Kampf oder jedes neue Event.

`video_channel`: `id`, `platform`, `channel_id`, `url`, `name`, `kind` (`federation`, `promoter`, `broadcaster`, `club`, `other`), `active`, `scan_every_days` (Standard 7), `last_scanned_at`, `added_by` (`cli`, `user`), `created_at`; eindeutig (`platform`, `channel_id`). Die Startliste (Verbände, Veranstalter, Sender, Vereine mit vielen Kampfvideos) legt Claude mit `api video channel add` an.

**Zustände**: `video_item.download_status`: `none` → `queued` → `downloading` → `downloaded` oder `failed` (bis 3 Versuche, dann `failed`); jederzeit → `deleted`. `video_match.status`: `proposed` → `linked` oder `rejected`; `proposed` → `alternate`, wenn ein besserer Treffer geladen wird; `alternate` → `proposed`, wenn der bessere verworfen wird; `linked` → `rejected` nur von Hand (löscht das `bout_video` über die Funktion von Spec 0002, wenn es kein Hauptvideo mit Korrekturen ist; sonst 409).

### API surface

| Endpoint | Method | Key inputs | Key outputs | Auth | Key errors |
|---|---|---|---|---|---|
| `/api/v1/bouts/{id}/video-matches` | GET | | Treffer mit `title`, `duration_s`, Höhe, Bildrate, `score`, `kind`, `status`, `reject_reason`, `suspect`, `youth`, `thumb_url`; Suchstand | angemeldet | 404 |
| `/api/v1/events/{id}/video-matches` | GET | | dasselbe für Abendaufnahmen | angemeldet | 404 |
| `/api/v1/video-matches/{id}/link` | POST | `reason` (optional) | Zuordnung, `bout_video_id` oder `event_recording_id`; ist das Video noch nicht geladen, 202 mit Download eingereiht | angemeldet | 404, 409 (schon entschieden), 422 (Qualitätsprüfung) |
| `/api/v1/video-matches/{id}/reject` | POST | `reason` (Pflicht, Liste oben), `note` | Zuordnung | angemeldet | 404, 409 |
| `/api/v1/bouts/{id}/video-search` | POST | | Suchstand, 202 | angemeldet | 404, 409 (läuft), 503 `platform_paused` |
| `/api/v1/events/{id}/video-search` | POST | | Suchstand, 202 | angemeldet | 404, 409, 503 |
| `/api/v1/video-items` | POST | `url` (Pflicht), `bout_id` oder `event_id` (optional) | `video_item_id`, Zuordnungen ohne Herkunft | angemeldet | 422 `unsupported_url`, `unavailable` |
| `/api/v1/corpus/status` | GET | | gesucht, gefunden, geladen, zugeordnet, verworfen nach Grund, belegter Speicher und Budget, Pausen je Plattform | angemeldet | |

Listen folgen der Seitenregel aus Spec 0002. Löschen über `DELETE /api/v1/media/{id}` (Spec 0002, Admin).

### Befehle für Claude

| Befehl | Zweck |
|---|---|
| `api video search (--bout <id> \| --event <id> \| --pending <n>)` | Suche sofort einreihen |
| `api video add <url> [--bout <id> \| --event <id>]` | einzelnen Link aufnehmen |
| `api video review list [--suspect]` | offene und verdächtige Zuordnungen |
| `api video review show <match_id>` | alle Angaben samt Link, Kanal, Beschreibung, Merkmalen, Ergebnis des Kampfes und Pfad des Bilderbogens (auf dem Claude Namenseinblendungen, Ring und Ausrüstung prüft) |
| `api video review link\|reject <match_id> --reason <text>` | entscheiden |
| `api video precision-check --sample 200` | Stichprobe für AC-6 ziehen und Ergebnis festhalten |
| `api video channel add <url> --kind <kind>`, `api video channel list` | Kanäle pflegen |
| `api video status` | Pausen, Abrufe heute, Speicher, Warteschlangen |
| `api video doctor` | `yt-dlp` Version, JavaScript Laufzeit (Deno ab 2.3, für YouTube nötig), ffmpeg, Erreichbarkeit |
| `api ml export-corpus --out <datei>` | Korpus als Parquet (AC-16) |

### Value sourcing

| Aktion | Wert | Quelle |
|---|---|---|
| Suche | Namen | `fighter.display_name`, `fighter_alias` (Ringname, Schreibweisen) der aufgelösten Aufstellung |
| Suche | Eventname, Ort, Jahr | `event` (Spec 0002) |
| Suche | Treffer und Metadaten | `yt-dlp` JSON (`id`, `webpage_url`, `title`, `description`, `channel_id`, `channel`, `uploader`, `upload_date`, `duration`, `availability`, `live_status`, Formate) |
| Zuordnungswert | Gewichte, Schwellen | `corpus.toml` |
| Zuordnungswert | Rückkampf | weitere `bout` mit denselben zwei Kämpfern |
| Art | kürzeste plausible Dauer | `bout_result` (Methode, `end_round`, `end_time_s`), `bout.scheduled_rounds`, `scheduled_round_length_s`, sonst `ruleset` |
| Qualität | Höhe, Bildrate vor Download | beste Formatangabe von `yt-dlp` |
| Qualität | nach Download | ffprobe der Arbeitskopie (`media_asset`) |
| Rechteinhaber | Name | Kanalname, außer Beschreibung nennt ausdrücklich einen Rechteinhaber (Muster „©“, „all rights“) |
| Vorrang | Zuschläge | `corpus.toml`; Vergleichsdaten aus Status `present` je Art (Spec 0003c), Ebene aus `ruleset.level`, Land aus `event` |
| Jugend | `youth` | Altersstatus je Teilnehmer und `ruleset.age_class` (Spec 0003) |
| Speicher | belegt | Summe `media_asset.size_bytes` der Arbeitskopien mit `video_item` plus Dateien unter `corpus/` |
| Zuordnen | Hauptvideo | `bout_video.is_primary` vorhanden oder nicht |
| Nachprüfung | Rundenzahl | Hinweise im Lauf (`rounds_mismatch`), `round_segment`, `bout_result.end_round` |
| Export | Ergebnis, Niederschläge, Schlagzahlen | `bout_result`, `bout_knockdown`, `bout_punch_stat` (Spec 0003c) |
| Export | Prüfmenge | `eval_set.members` (Teilspec Messstand) |

### Key invariants

- Kein API Feld und keine Ansicht enthält Link, Kanal, Hochlader oder Rechteinhaber.
- Je Kampf ist höchstens ein Korpusvideo gleichzeitig im Download.
- Ein Video mit `download_status = deleted` wird nie automatisch neu geladen.
- Ein vorhandenes Hauptvideo wird nie automatisch ersetzt.

### Security model

Lesen und Zuordnen für angemeldete Nutzer, Löschen nur für Admins (Spec 0002); Herkunft nur über die Befehle. Keine Zugangsdaten zu Plattformen.

### Configuration required

- `YTDLP_PATH`: Pfad zu `yt-dlp` (Standard: im `PATH`). Installiert als `uv tool install "yt-dlp[default]"` (bringt die Skripte für YouTube mit), dazu Deno ab 2.3 im `PATH`; ohne JavaScript Laufzeit liefert YouTube keine Videoformate, der Korpusworker startet dann nicht. `yt-dlp` wird wöchentlich aktualisiert (`api video doctor` warnt bei einer Version älter als 30 Tage), weil Plattformen sich oft ändern.
- `VIDEO_STORAGE_BUDGET_GB`: Speicherbudget des Korpus (Standard 1000)
- `VIDEO_SEARCH_MIN_INTERVAL_MS`: Mindestabstand je Plattform (Standard 4000)
- `VIDEO_SEARCH_DAILY_LIMIT`: Metadatenabrufe je Plattform und Tag (Standard 3000)
- `VIDEO_DOWNLOAD_RATE_LIMIT`: Bandbreite des Downloads (Standard `20M`)
- `VIDEO_AUTO_LINK`: automatische Zuordnung ab 0,85 (Standard `false`, an erst nach AC-6)
- `CORPUS_ANALYSIS_MAX_QUEUED`: wartende Korpusläufe (Standard 3)
- `backend/config/corpus.toml`: Gewichte, Schwellen, Sammelwörter, Vorrangzuschläge, Qualitätsgrenzen (eingecheckt)

### Critical test scenarios

- Happy path: bekannter Kampf mit eindeutigem Titel, Suche findet ihn, Wert ab 0,85, Download, Arbeitskopie, Zuordnung als Hauptvideo, Lauf eingereiht, verifies **AC-1**, **AC-5**, **AC-9**, **AC-10**.
- Wiederholte Suche: keine doppelten Zeilen, verifies **AC-1**.
- Rückkampf ohne Datum im Titel: Wert höchstens 0,60, Prüfliste, verifies **AC-5**.
- Sammelvideo „Top 10 knockouts“: `compilation`, nicht geladen, verifies **AC-7**.
- Video mit 360p: `low_resolution` vor dem Download, verifies **AC-8**.
- Zwei Uploads desselben Kampfes: nur der bessere wird geladen, der andere `alternate`; wird der bessere verworfen, rückt der andere nach, verifies **AC-9**.
- Plattform meldet Botprüfung: Pause 24 Stunden, keine weiteren Abrufe, verifies **AC-12**.
- Ein einzelnes Video ist entfernt: nur dieses wird `unavailable`, keine Pause, verifies **AC-12**.
- Upload vor dem Kampfdatum: Wert höchstens 0,30, verworfen, verifies **AC-5**.
- Zwei gleichzeitige Suchen für denselben Kampf: genau ein Download, verifies **AC-9**.
- Lauf meldet `no_live_ring_segments`: Zuordnung `suspect`, Medium bleibt bis zur Prüfung, verifies **AC-11**.
- Lauf meldet `rounds_mismatch`: Zuordnung `suspect`, nicht in Markierauswahl, verifies **AC-11**.
- API Antwort und 12.9 enthalten weder Link noch Kanal, verifies **AC-14**.
- Jugendkampf: `youth` in 12.9 und im Export, verifies **AC-15**, **AC-16**.
- Löschen: Medium, Bilderbogen, Clips weg, Video wird nicht neu geladen, Markierungen bleiben, verifies **AC-17**.
- Speicher voll: Downloads bleiben `queued` mit `budget`, verifies **AC-9**.
- Präzisionsprüfung unter 98 %: `VIDEO_AUTO_LINK` bleibt aus, verifies **AC-6**.

## Build plan

Slice 2, zuerst ein dünner Weg für einen Kampf, dann in die Breite:
1. Migration `video_item`, `video_match`, `video_search_state`, `video_channel`; `media_asset.source_asset_id` mit `ON DELETE SET NULL`; Crate `corpus` mit `yt-dlp` Aufruf (nur Metadaten), Prüfung beim Start, `api video doctor`, satisfies **AC-1**, **AC-12**
2. Durchstich für einen Kampf: `api video search --bout`, Zuordnungswert, Art, Qualitätsprüfung, `video.download`, Arbeitskopie, Original löschen, `video.link` mit Bilderbogen, Zuordnung als Hauptvideo, Lauf einreihen, satisfies **AC-1**, **AC-5**, **AC-7**, **AC-8**, **AC-9**, **AC-10**
3. Prüfliste und Befehle für Claude (`review list|show|link|reject`), Präzisionsprüfung und Schalter `VIDEO_AUTO_LINK`, satisfies **AC-5**, **AC-6**
4. `worker --role corpus` mit `video.schedule`, Vorrang, Wiederholung nach 90 Tagen, Tempo, Tageslimit, Pause bei Sperre, Speicherbudget, Höchstzahl wartender Korpusläufe, `api video status`, satisfies **AC-9**, **AC-12**, **AC-13**
5. Events und Abendaufnahmen, Kanalscans, einzelne Links, satisfies **AC-2**, **AC-3**, **AC-4**
6. Nachprüfung nach dem ersten Lauf (`suspect`, `unsuitable`), Auftrag `media.deleted` für Korpusdateien, satisfies **AC-11**, **AC-17**
7. Endpunkte ohne Herkunft, Jugendkennzeichen, Ansicht 12.9, `api ml export-corpus`, satisfies **AC-14**, **AC-15**, **AC-16**, **AC-18**
