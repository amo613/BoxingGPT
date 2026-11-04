# 0002. Domäne und Datenmodell: Kampftaxonomie, Kerndaten, Korrekturen

**Date**: 2026-10-29
**Status**: Proposed

**Geändert am 30.10.2026** durch [Spec 0005 Statistik und Prognose](../0005-statistik-prognose/index.md): Tabellen von Spec E in der Eigentümerliste, Sortierung der Kämpferliste nach Rating.

**Geändert am 30.10.2026** durch [Spec 0004 Bilderkennung](../0004-bilderkennung/index.md): Felder `stages`, `from_stage`, `corner_map`, `needs_corner_confirmation` an `analysis_run`, Übertragung von Korrekturen über Gruppen bei geänderter Eckenzuordnung, Taxonomie Version 2 (Abschnittsarten, Ringzonen, nicht klassifizierte Schläge), Kennzahlen Version 2, `corners_confirmed` in der Statistik, Ordnung nach Wucht für Ereignisse.

**Geändert am 29.10.2026** durch [Spec 0003 Kämpferdaten](../0003-kaempferdaten/index.md): Aufstellung mit Kämpfern statt Ecken, Altersangaben als Geburtszeitraum, Altersregel nur für unsere eigenen Märkte, Quellen nur intern, Quellarten `media` und `bookmaker`, Vergleichsfelder, `actor_kind` im Prüfpfad, Kampfkennung bei unbekanntem Gegner.

## Summary

Dieses Spec legt fest, was BoxingGPT über Kämpfe weiß und wie es das speichert. Es definiert die Begriffe (Schlagarten, Ergebnisse, Wucht, Ereignisse, Regelwerke), die Kerndaten (Kämpfer, Events, Kämpfe, Punktzettel, Videos, erkannte Ereignisse) mit der Herkunft jeder Angabe, und wie Korrekturen von Hand funktionieren, ohne je etwas zu überschreiben. Statistiken werden immer frisch aus den gültigen Ereignissen berechnet, damit jede Zahl stimmt und sich bis zu ihren Ursprüngen zurückverfolgen lässt.

## Structure

Ein Sammelspec für drei Scope Features (Spec B im Scope). Jedes Teilspec ist für sich baubar.

| Teilspec | Feature im Scope | Inhalt |
|---|---|---|
| [0002-taxonomie-regelwerke.md](0002-taxonomie-regelwerke.md) | 3 Kampftaxonomie und Regelwerke | Begriffe mit Definitionen, Regelwerke und Gewichtsklassen als versionierte Referenzdaten |
| [0002-datenmodell.md](0002-datenmodell.md) | 4 Datenmodell | Kämpfer, Personen, Organisationen, Events, Kämpfe, Ergebnisse, Punktzettel, Herkunft der Angaben, Videos, Analyseläufe, erkannte Ereignisse, Altersstatus, Löschen, Zusammenführen |
| [0002-korrekturen-pruefpfad.md](0002-korrekturen-pruefpfad.md) | 21 Korrekturen und Prüfpfad | Änderungszähler, Korrekturen, gültige Ereignisse, Statistik mit Herkunft, Übertragung bei Wechsel von Lauf oder Hauptvideo, Prüfpfad |

**Reihenfolge beim Bauen**: Taxonomie und Regelwerke → Datenmodell (Stammdaten, dann Kämpfe, dann Videos und Ereignisse) → Statistik → Korrekturen. Für den Durchstich in Slice 1 reichen Taxonomie, Stammdaten, Kämpfe, Videos, Ereignisse und Statistik; Korrekturen folgen in Slice 4.

## Gemeinsame Verträge (gelten für alle Teilspecs)

**Namen**: `event` ist ein Kampfabend oder Turnier, `bout` ein einzelner Kampf, `bout_event` ein im Video erkanntes oder eingetragenes Ereignis. Tabellen und Felder auf Englisch in `snake_case`.

**Wem welche Tabelle gehört**

| Spec | Tabellen |
|---|---|
| A (0001) | `app_user`, `job`, `media_asset` |
| B (dieses Spec) | `taxonomy_term`, `technique`, `ruleset`, `weight_class`, `source`, `claim`, `conflict`, `fighter`, `fighter_alias`, `fighter_link`, `fighter_portrait`, `person`, `organization`, `fighter_affiliation`, `external_ref`, `event`, `bout`, `bout_participant`, `bout_result`, `bout_title`, `bout_official`, `scorecard_round`, `bout_note`, `bout_video`, `analysis_run`, `round_segment`, `bout_event`, `correction`, `audit_log` |
| C ([0003](../0003-kaempferdaten/index.md)) | `import_run`, `import_issue`, `source_record`, `connector_state`, `match_candidate`, `bout_punch_stat`, `bout_knockdown`, `bout_closing_odds`, `reference_gap`; schreibt Angaben über die Funktionen von B |
| D ([0004](../0004-bilderkennung/index.md)) | `video_segment`, `segment_override`, `round_override`, `corner_override`, `ring_track`, `event_recording`, `recording_segment`; schreibt Läufe, Runden und Ereignisse über die Funktionen von B |
| E ([0005](../0005-statistik-prognose/index.md)) | `rating_snapshot`, `fighter_rating`, `prediction`, `class_reference`, `backtest_report` |
| F | Markierungen, Datensätze, Messberichte |
| G, H, J | Marktdaten, Streams, Wetten und Erlöse |

Andere Specs schreiben Tabellen von B nur über die Funktionen im Crate `db` oder die API dieses Specs; eine Schemaänderung an Tabellen von B geht nur über ein Update dieses Specs.

**Gemeinsame Regeln**
- Kennungen UUIDv7 aus der Anwendung, Zeitstempel aus Postgres `now()` (Spec 0001); einzige Ausnahme ist `claim.retrieved_at`, das der Import liefert.
- Videozeit in Sekunden gegenüber der Arbeitskopie (Spec 0001); Rundenzeit in Sekunden ab Rundenbeginn.
- Aufzählungen sind `text` mit Check Constraint; die gültigen Werte stehen in `taxonomy_term` und im Vertrag `Taxonomy`.
- Abgeleitete Werte (Statistik, Altersstatus, Wettfähigkeit, Teilnehmerergebnis) werden beim Lesen berechnet. Gespeichert werden nur die aufgelösten Werte aus Angaben in den Stammtabellen, in derselben Transaktion wie die Angabe.
- Fremdschlüssel `ON DELETE RESTRICT`, Ausnahmen im Teilspec Datenmodell.
- `bout.change_seq` ist der einzige Änderungszähler eines Kampfes (Teilspec Korrekturen); `bout_event.seq` zählt nur innerhalb eines Laufs.
- Neue Verträge für Web und ML (über utoipa, Spec 0001): `Taxonomy`, `Ruleset`, `Fighter`, `Bout`, `BoutEvent`, `BoutStats`, `Correction`. Angaben mit Quelle (`Claim`) gibt es nur intern über die Befehle aus Spec 0003, nicht über HTTP.
- Herkunft bleibt intern (Entscheidung vom 29.10.2026, Spec 0003): Keine HTTP Antwort, keine Ansicht und kein Feed nennt Quelle oder Fundstelle; sichtbar sind je Feld nur Stufe und `disputed`.

**Seitenregel für alle Listen**: Seitenweise über Schlüsselwerte (keyset), `cursor` ist ein undurchsichtiger base64url Wert des Sortiertupels, `limit` Standard 50, höchstens 200. Sortierung: Kämpfer nach `display_name`, `id`; Kämpfe nach `date` absteigend, `id`; Events nach `date` absteigend, `id`; Ereignisse nach `t_video_s`, `id`; Korrekturen, Konflikte und Prüfpfad nach `created_at` absteigend, `id`; Regelwerke nach `code`, `version`.

## Decision

**Chosen option**: Option 1: Angaben mit Herkunft (Claims) für einzelne öffentliche Fakten, Beziehungen als Zeilen mit Quelle, unveränderliche Ereignisse je Analyselauf, Korrekturen als eigene Schicht darüber, Statistik beim Lesen berechnet (Details in [rationale.md](rationale.md)).

**Implementation skills**: `postgres` (`timescale/pg-aiguide`, `~/.claude/skills/postgres/`) · `sqlx` (`melonask/sqlx-skills`, `~/.claude/skills/sqlx/`) · `neon-postgres` (`neondatabase/agent-skills`, `~/.claude/skills/neon-postgres/`) · `axum-web-framework` (`manutej/luxor-claude-marketplace`, `~/.claude/skills/axum-web-framework/`) · `m06-error-handling`, `m07-concurrency` (`actionbook/rust-skills`, `~/.claude/skills/<name>/`)

## Consequences

**Positive**:
- Keine Angabe geht verloren; jede Zahl ist bis zu Quelle, Ereignis oder Korrektur nachvollziehbar.
- Neue Modelle und neue Videos können Kämpfe neu analysieren, ohne Handarbeit zu zerstören.
- Kickboxen, Muay Thai und MMA kommen über neue Datenzeilen dazu, nicht über neue Tabellen.
- Der lückenlose Änderungszähler trägt später Livequoten und Wettfeed.

**Negative / tradeoffs**:
- Mehr Tabellen, ein Feldregister und eine Auflösungslogik für Angaben statt einfacher Felder.
- Gültige Ereignisse entstehen aus Lauf plus Korrekturen; Abfragen laufen über eine Sicht.
- Regelwerkswerte sind teilweise ungeprüft (die offiziellen Dokumente von World Boxing und DBV waren nicht lesbar) und tragen deshalb einen Prüfstatus.
- Altkämpfe ohne bekannte Altersklasse und ohne Geburtsdaten bleiben ohne Märkte auf unserer Plattform; angezeigt werden sie trotzdem.

**Neutral**:
- Gelöschte Videos hinterlassen Ereignisse ohne Bildbeleg; die Oberfläche zeigt das an.

## Follow-up

- [ ] Regelwerkswerte mit `verified = false` gegen die offiziellen Dokumente von World Boxing (Wettkampfregeln) und DBV (Wettkampfbestimmungen und Ausschreibungen) prüfen und auf `verified = true` setzen.
- [x] Amateur Gewichtsklassen aus den Verbandsquellen anlegen: geregelt in [Spec 0003a](../0003-kaempferdaten/0003-import.md) (World Boxing ab 2025, ältere Klassen mit dem Verbandsanschluss).
- [x] Gespeicherte Karrierekennzahlen: Spec 0005 speichert nur die Vergleichswerte je Gewichtsklasse (`class_reference`); Karrierewerte werden beim Lesen berechnet.
- [x] Abgleich von Ringrichter und Punktrichter Namen zu Personen: geregelt in [Spec 0003a](../0003-kaempferdaten/0003-import.md) und [0003c](../0003-kaempferdaten/0003-vergleichsdaten.md).

## Rationale

Begründung, Optionen, Quellen und Ergebnis der Gegenprüfung: siehe [rationale.md](rationale.md).
