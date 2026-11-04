# 0002c. Korrekturen und Prüfpfad

## Summary

Alles, was die Analyse automatisch erkennt, lässt sich von Hand ändern, löschen oder ergänzen, ohne dass das Original verloren geht: Korrekturen liegen als eigene Schicht über den Ereignissen. Statistik wird immer frisch aus den gültigen Ereignissen berechnet und kann für jede Zahl zeigen, aus welchen Ereignissen und Korrekturen sie entsteht. Läuft eine neue Analyse oder wechselt das Hauptvideo, wandern die Korrekturen in derselben Transaktion mit; was nicht eindeutig passt, kommt in die Prüfliste. Ein Änderungszähler je Kampf liefert später den lückenlosen Strom für Livequoten.

## Requirements

**User stories**:
- Als Analyst will ich einen falsch erkannten Schlag, eine falsche Ecke oder Runde korrigieren und sofort die richtige Statistik sehen.
- Als Projektinhaber will ich nachvollziehen, wer wann was geändert hat, und jede Korrektur rückgängig machen können.
- Als System will ich Kämpfe mit besseren Modellen neu analysieren, ohne Handarbeit zu verlieren.

**Acceptance criteria**:
- **AC-1**: Eine Korrektur ändert, löscht oder ergänzt ein Ereignis, ohne das ursprüngliche Ereignis zu verändern; sie speichert Urheber (Person, System oder Modell), Zeitpunkt, Grund, alten und neuen Wert. Korrigierbar sind nur Ereignisse des aktuellen Laufs des Hauptvideos (sonst 422).
- **AC-2**: Unmittelbar nach einer Korrektur liefern Ereignis und Statistik Abrufe des Kampfes den korrigierten Stand; der Auftrag `prediction.recompute` wird angestoßen (bis Spec E existiert, erledigt ihn ein leerer Handler sofort).
- **AC-3**: Jede Korrektur lässt sich rückgängig machen; danach gilt wieder der vorherige Stand. Auch das Rückgängigmachen erhöht den Änderungszähler und steht im Prüfpfad. Ist die Korrektur schon übertragen, wird ihre aktive Nachfolgerin zurückgenommen.
- **AC-4**: Für jede Kennzahl aus AC-8 liefert die API die beteiligten Ereignisse, die angewendeten Korrekturen und bei Schlägen pro Minute die verwendeten Rundenzeiten (`/stats/lineage`).
- **AC-5**: Wird ein neuer Lauf aktuell oder wechselt das Hauptvideo, werden in derselben Transaktion alle aktiven Korrekturen übertragen: im selben Video Abgleich über `t_video_s`, über Videos hinweg über `round` und `t_round_s`; Kandidat ist ein Ereignis gleichen Typs und gleicher handelnder Ecke mit Zeitabstand höchstens 0,3 s bei Schlägen und Abwehr, höchstens 2 s sonst. Genau ein Kandidat: Korrektur wird übertragen. Keiner oder mehrere: Korrektur kommt in die Prüfliste. Keine Korrektur geht verloren. Ändert sich die Eckenzuordnung (`analysis_run.corner_map`) zwischen altem und neuem Lauf, werden die Ecken der Korrekturen vor dem Abgleich über die Gruppen übersetzt (alte Ecke, Gruppe, neue Ecke). Über Videos hinweg wird nur übertragen, wenn beide Läufe bestätigte Ecken haben (Spec 0004); sonst `needs_review` mit Grund `corners_unconfirmed` (geändert am 30.10.2026).
- **AC-6**: Eine Korrektur, die auf einem älteren Stand beruht, wird nur abgelehnt (409 mit aktuellem Stand), wenn seitdem dasselbe Ereignis korrigiert oder zurückgenommen wurde oder Lauf oder Hauptvideo gewechselt haben; Korrekturen an verschiedenen Ereignissen desselben Kampfes stören sich nicht.
- **AC-7**: Der Prüfpfad hält alle Handlungen von Nutzern und Admins fest (manuelle Angaben, Zusammenführungen, Konfliktlösungen, Videolöschungen, Lösungen in der Prüfliste, Festhalten oder Wechseln von Läufen, Wechsel des Hauptvideos) sowie Migrationen mit neuen Regelwerks und Taxonomieversionen, jeweils mit Person, Zeitpunkt, altem und neuem Wert und Anfragekennung; er ist nur anhängbar. Importe sind über `claim.import_run_id` nachvollziehbar, nicht über den Prüfpfad.
- **AC-8**: Die Statistik liefert je Ecke und Runde (ohne Runde: ganzer Kampf) die Kennzahlen `thrown_total`, `thrown_jab`, `thrown_power`, `thrown_head`, `thrown_body`, `landed_total`, `landed_jab`, `landed_power`, `landed_head`, `landed_body` (gelandet als Erwartungswert, Summe `p_landed`), `strikes_per_minute`, `knockdowns_scored`, `knockdowns_suffered`, dazu `unassigned_count` für Ereignisse ohne Runde. Schläge mit `unknown` als wahrscheinlichstem Ergebnis zählen nur als geworfen.

## Decision

**Chosen option**: Korrekturen als eigene, nur anhängbare Schicht über unveränderlichen Ereignissen; gültige Ereignisse als Datenbanksicht; Statistik beim Lesen; ein Änderungszähler `bout.change_seq` je Kampf; Wechsel von Lauf oder Hauptvideo und Übertragung der Korrekturen in einer Transaktion.

**Implementation skills**: `postgres` (`timescale/pg-aiguide`, `~/.claude/skills/postgres/`) · `sqlx` (`melonask/sqlx-skills`, `~/.claude/skills/sqlx/`) · `m07-concurrency` (`actionbook/rust-skills`, `~/.claude/skills/m07-concurrency/`)

## Feature design

### Änderungszähler

`bout.change_seq` steigt um genau 1 bei jeder Änderung des gültigen Stands: Korrektur, Rücknahme, Lösung in der Prüfliste, Wechsel des aktuellen Laufs, Wechsel des Hauptvideos und (im Livebetrieb, Spec G) jedes neue Ereignis des aktuellen Laufs. Erhöht wird immer unter `SELECT … FOR UPDATE` auf die `bout` Zeile, daher lückenlos; nach jeder Erhöhung sendet dieselbe Transaktion `NOTIFY bout_change` mit `bout_id` und neuem Wert (ergänzt durch Spec 0007). `bout.structure_seq` merkt sich den Zähler beim letzten Wechsel von Lauf oder Hauptvideo.

**Data model sketch**

`correction` (nur anhängen; nur Status, Prüffelder und Verweise ändern sich)
| Feld | Typ | Pflicht | Hinweis |
|---|---|---|---|
| `id` | uuid | ja | |
| `bout_id` | uuid | ja | |
| `change_seq` | bigint | ja | Wert von `bout.change_seq` nach dieser Korrektur |
| `op` | text | ja | `update`, `delete`, `add` |
| `target_event_id` | uuid | nein | bei `update` und `delete` |
| `patch` | jsonb | nein | bei `update`: Felder mit `old` und `new`; erlaubt: `type`, `actor_corner`, `target_corner`, `limb`, `technique`, `target`, `outcome_probs`, `impact`, `round`, `t_video_s`, `t_end_s`, `context` |
| `added_event_id` | uuid | nein | bei `add`: das neue `bout_event` mit `source = manual` |
| `reason` | text | ja | |
| `based_on_seq` | bigint | ja | `bout.change_seq`, den der Urheber gesehen hat |
| `analysis_run_id` | uuid | nein | Lauf, auf den sie sich bezog |
| `carried_from_id` | uuid | nein | Ursprungskorrektur bei Übertragung |
| `status` | text | ja | `active`, `reverted`, `carried`, `needs_review`, `dropped` |
| `review_reason` | text | nein | `no_match`, `multiple_matches` |
| `review_candidate_ids` | uuid[] | nein | Kandidaten bei `multiple_matches` |
| `review_run_id` | uuid | nein | Lauf, für den geprüft wird |
| `actor_kind` | text | ja | `user`, `system`, `model` |
| `created_by` | uuid | nein | Pflicht bei `actor_kind = user` |
| `created_at` | timestamptz | ja | |
| `reverted_by`, `reverted_at`, `resolved_by`, `resolved_at` | | nein | |

Indizes: (`bout_id`, `status`), (`target_event_id`).

`audit_log` (nur anhängen): `id`, `actor_id` (leer bei System, Befehl und Migration), `actor_kind` (`user`, `system`, `cli`; geändert durch Spec 0003), `action` (`fighter.update`, `fighter.merge`, `person.merge`, `organization.merge`, `conflict.resolve`, `media.delete`, `correction.revert`, `correction.review_resolve`, `run.pin`, `run.make_current`, `video.primary`, `ruleset.version`, `taxonomy.version`, `import.run`, `import.revert`, `analysis.corner_confirm`, `analysis.round_override`, `analysis.segment_override`, `recording.segment_update`, `match.merge`, `match.reject`, `person.create`, `reference.gap`, `video.link`, `video.reject`, `video.precision_check`, `model.activate`; die vier letzten ergänzt durch Spec 0006; `market.lock`, `market.unlock` ergänzt durch Spec 0007; `purchase.refund`, `payout.approve`, `payout.transfer`, `integrity.review`, `feed_partner.key` ergänzt durch Spec 0010), `entity_type`, `entity_id`, `before` (jsonb), `after` (jsonb), `reason`, `request_id`, `created_at`.

### Gültige Ereignisse (Sicht `effective_bout_event`)

1. Grundmenge: alle `bout_event` des aktuellen Laufs des Hauptvideos, unabhängig vom Laufstatus (damit ein laufender Live Lauf sichtbar ist), plus die Ereignisse aktiver `add` Korrekturen.
2. Eine aktive `delete` Korrektur entfernt ihr Ereignis, gleich in welcher Reihenfolge.
3. Aktive `update` Korrekturen wirken feldweise: je Feld gilt der `new` Wert der aktiven Korrektur mit dem höchsten `change_seq`.
4. `round` und `t_round_s` werden aus dem (gegebenenfalls korrigierten) `t_video_s` und den `round_segment` des aktuellen Laufs abgeleitet, außer `round` ist selbst korrigiert; bei manuellen Ereignissen immer abgeleitet.
5. Jede Zeile trägt `corrected` (ja oder nein) und `correction_ids`.

### Statistik und Herkunft einer Zahl

`GET /api/v1/bouts/{id}/stats`: eine Abfrage über `effective_bout_event`, gruppiert nach Ecke und Runde. Jede Kennzahl ist ein festes Prädikat im Crate `domain` (`metric_version` 1):

| Kennzahl | Ereignisse |
|---|---|
| `thrown_total` | `strike` der Ecke als `actor_corner` |
| `thrown_jab`, `thrown_power` | dazu `technique.rollup` = `jab` beziehungsweise `power` |
| `thrown_head`, `thrown_body` | dazu `target` |
| `landed_*` | wie `thrown_*`, Summe `p_landed`, ohne Schläge mit `unknown` als wahrscheinlichstem Ergebnis |
| `strikes_per_minute` | `thrown_total` geteilt durch Rundendauer in Minuten (`end_s` minus `start_s` aus `round_segment`) |
| `knockdowns_scored` | `knockdown` mit der Ecke als `actor_corner` |
| `knockdowns_suffered` | `knockdown` mit der Ecke als `target_corner` |

Kennzahlen Version 2 (Spec 0004): `landed_*` zählt nur Schläge, deren höchste Ergebniswahrscheinlichkeit mindestens 0,40 beträgt und nicht `unknown` ist; dazu die Ring, Distanz, Druck und Abwehrkennzahlen aus Spec 0004d. `thrown_jab`, `thrown_power`, `thrown_head`, `thrown_body` zählen Schläge ohne Technik oder Ziel nicht. Die Antwort trägt `corners_confirmed` (Spec 0004a). Ohne aktuellen Lauf des Hauptvideos: 409 `no_current_run`. `GET /api/v1/bouts/{id}/stats/lineage` mit `metric`, `corner`, `round` liefert genau die Ereignisse des Prädikats, die angewendeten Korrekturen und bei `strikes_per_minute` die `round_segment` Zeile.

### Korrektur anlegen (eine Transaktion)

1. `bout` sperren; Zielereignis muss zum aktuellen Lauf des Hauptvideos gehören (sonst 422).
2. Prüfen nach AC-6: 409, wenn `structure_seq > based_on_seq` oder eine Korrektur mit `change_seq > based_on_seq` dasselbe `target_event_id` betrifft.
3. Bei `add` das neue `bout_event` schreiben (Hauptvideo, `source = manual`, ohne `round`).
4. `bout.change_seq` erhöhen, `correction` mit diesem Wert schreiben.
5. Auftrag `prediction.recompute` mit `dedupe_key = "prediction.recompute:<bout_id>"` einreihen.

### Wechsel von Lauf oder Hauptvideo (eine Transaktion)

`bout` sperren; neuen Lauf aktuell setzen beziehungsweise Hauptvideo wechseln; jede aktive Korrektur nach AC-5 übertragen (genau ein Kandidat: neue Korrektur mit `carried_from_id`, alte auf `carried`; bei `add` neues manuelles Ereignis im neuen Video mit über `round` und `t_round_s` umgerechneter Zeit; sonst alte auf `needs_review` mit `review_reason`, `review_candidate_ids`, `review_run_id`); `change_seq` einmal erhöhen und als `structure_seq` merken; danach `prediction.recompute` einreihen. Auch hunderte Korrekturen passen in eine Transaktion.

### Rücknahme

Status `active`: auf `reverted`, `change_seq` erhöhen, Prüfpfad. Status `carried`: der Kette über `carried_from_id` folgen und die aktive Nachfolgerin zurücknehmen. `needs_review` und `dropped` lassen sich nicht zurücknehmen (409).

**State transitions**: `correction`: `active` → `reverted` | `carried` | `needs_review`; `needs_review` → `active` (neu zugeordnet) | `dropped`.

**API surface** (Listen nach der Seitenregel in index.md; Ereignisse sortiert nach `t_video_s`, dann `id`)

| Endpoint | Method | Key inputs | Key outputs | Auth | Key errors |
|---|---|---|---|---|---|
| `/api/v1/bouts/{id}/events` | GET | `type`, `round`, `corner`, `order` (`time`, `impact_desc`), `cursor`, `limit` | gültige Ereignisse mit `corrected`, `correction_ids`, `change_seq` | angemeldet | 404 |
| `/api/v1/bouts/{id}/stats` | GET | `round` (optional) | Kennzahlen je Ecke, `unassigned_count`, `metric_version`, `change_seq`, `analysis_run_id`, `corners_confirmed` | angemeldet | 404, 409 `no_current_run` |
| `/api/v1/bouts/{id}/stats/lineage` | GET | `metric`, `corner`, `round` | Ereignisse, Korrekturen, Rundenzeiten | angemeldet | 404, 422 (unbekannte Kennzahl) |
| `/api/v1/bouts/{id}/corrections` | POST | `op`, `target_event_id`, `patch` oder `event`, `reason`, `based_on_seq` | Korrektur, neuer `change_seq` | angemeldet | 404, 409 (Konflikt nach AC-6), 422 (Feld nicht korrigierbar, Ereignis nicht im aktuellen Lauf) |
| `/api/v1/bouts/{id}/corrections` | GET | `status`, `cursor`, `limit` | Verlauf | angemeldet | 404 |
| `/api/v1/corrections/{id}/revert` | POST | `reason` | neuer `change_seq` | angemeldet | 404, 409 |
| `/api/v1/corrections/review` | GET | `cursor`, `limit` | Korrekturen mit `needs_review` | angemeldet | |
| `/api/v1/corrections/{id}/resolve-review` | POST | `resolution` (`retarget` mit `event_id`, oder `drop`), `reason` | Korrektur, neuer `change_seq` | angemeldet | 404, 409 (nicht `needs_review`) |
| `/api/v1/audit` | GET | `entity_type`, `entity_id`, `cursor`, `limit` | Einträge | Admin | |

Korrekturen mit `actor_kind` `system` oder `model` entstehen nur über interne Funktionen im Crate `db`, nie über die API.

**Value sourcing**

| Aktion | Wert | Quelle |
|---|---|---|
| Gültige Ereignisse | welcher Lauf | `analysis_run.is_current` des `bout_video` mit `is_primary` |
| Gültige Ereignisse | korrigierte Felder | feldweise `new` der aktiven Korrektur mit höchstem `change_seq` |
| Gültige Ereignisse | Runde | `round_segment` des aktuellen Laufs zu `t_video_s`, außer `round` korrigiert |
| Statistik | Kennzahlen | Prädikate im Crate `domain`, `technique.rollup`, `p_landed` |
| Statistik | Rundendauer | `round_segment.end_s` minus `start_s` |
| Korrektur | Urheber | angemeldeter `app_user` (`actor_kind = user`) |
| Korrektur | Konfliktprüfung | `bout.structure_seq`, frühere Korrekturen am selben `target_event_id` |
| Übertragung | Kandidaten | Typ, handelnde Ecke, Zeit (`t_video_s` im selben Video, sonst `round` und `t_round_s`) |
| Prüfpfad | Anfragekennung | Kopfzeile `x-request-id` (Spec 0001) |

**Key invariants**
- Ein `bout_event` wird durch eine Korrektur nie verändert.
- `bout.change_seq` ist je Kampf lückenlos; jede Änderung des gültigen Stands hat genau eine Nummer.
- Zwischen Wechsel von Lauf oder Hauptvideo und Übertragung der Korrekturen gibt es keinen sichtbaren Zwischenstand.
- Eine Korrektur geht nie stillschweigend verloren: sie ist `active`, `carried`, `needs_review`, `reverted` oder ausdrücklich `dropped`.
- `audit_log` wird nie geändert oder gelöscht.

**Security model**: Korrekturen anlegen, zurücknehmen und Prüfliste lösen: `admin` und `analyst`. Prüfpfad lesen: `admin`. Später korrigieren Veranstalter live (Spec G und I) mit eigener Rolle.

**Critical test scenarios**:
- Happy path: Schlag von `missed` auf `landed_clean` korrigieren; Statistik zeigt sofort einen gelandeten Schlag mehr; Lineage nennt Ereignis und Korrektur, verifies **AC-1**, **AC-2**, **AC-4**.
- Rücknahme: Korrektur zurücknehmen, Statistik wie vorher, `change_seq` zweimal gestiegen, Prüfpfad vorhanden, verifies **AC-3**.
- Parallel: zwei Analysten korrigieren verschiedene Schläge mit demselben `based_on_seq`, beide erfolgreich; zwei Korrekturen am selben Schlag, die zweite bekommt 409, verifies **AC-6**.
- Neuer Lauf: zehn Korrekturen, neuer Lauf mit leicht verschobenen Zeiten; eindeutige übertragen, eine ohne Gegenstück in der Prüfliste, keine verschwindet, kein Zwischenstand sichtbar, verifies **AC-5**.
- Neues Hauptvideo: Korrekturen werden über Runde und Rundenzeit übertragen, verifies **AC-5**.
- Unsicher: Schlag mit `unknown` als wahrscheinlichstem Ergebnis zählt geworfen, nicht gelandet; Ereignis ohne Runde erscheint in `unassigned_count`, verifies **AC-8**.
- Prüfpfad: Zusammenführung erzeugt einen Eintrag mit altem und neuem Stand und Anfragekennung; ein Import erzeugt keinen, verifies **AC-7**.

## Build plan

Kommt nach dem Teilspec Datenmodell. Die Statistik wird schon in Slice 1 gebraucht und deshalb zuerst gebaut; Korrekturen folgen in Slice 4.

1. `bout.change_seq`, `structure_seq`; Sicht `effective_bout_event` (zunächst ohne Korrekturen); Statistik und Lineage Endpunkte mit Kennzahlprädikaten; leerer Handler für `prediction.recompute`, satisfies **AC-4**, **AC-8**
2. Migration `correction` und `audit_log`; Sicht um Korrekturen erweitern (feldweise, `delete` gewinnt, Runde abgeleitet), satisfies **AC-1**, **AC-7**
3. Korrektur anlegen und zurücknehmen mit feiner Konfliktprüfung, Verlauf Endpunkt, satisfies **AC-1**, **AC-2**, **AC-3**, **AC-6**
4. Wechsel von Lauf und Hauptvideo mit Übertragung in einer Transaktion; Prüfliste mit Endpunkten, satisfies **AC-5**
5. Prüfpfad an allen Handlungswegen aus dem Teilspec Datenmodell und Endpunkt `audit`, satisfies **AC-7**

## Consequences

**Positive**: Keine Handarbeit geht verloren; jede Zahl ist erklärbar; Statistik kann nie veralten; der Änderungszähler ist die Grundlage für den lückenlosen Livefeed (Spec G und J).
**Negative / tradeoffs**: Abfragen laufen über eine Sicht mit Korrekturen; bei sehr vielen Korrekturen je Kampf wird sie langsamer (dann messen und gezielt zwischenspeichern). Die Übertragung kann bei sehr dicht liegenden Schlägen falsch zuordnen; deshalb die enge Toleranz und die Prüfliste. Im Livebetrieb sperrt jedes Ereignis kurz die `bout` Zeile.
**Neutral**: Eine eigene Tabelle für die Prüfliste gibt es nicht; sie ist der Status `needs_review` der Korrekturen.

Kurze Begründung: Unveränderliche Ereignisse plus Korrekturschicht sind die einfachste Form, die alle drei Anforderungen gleichzeitig erfüllt (nichts überschreiben, sofort gültig, neue Läufe übernehmen). Ausführlich in [rationale.md](rationale.md).
