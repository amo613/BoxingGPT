# 0007. Liveprognose: Kampfverlauf, Live Prognose und Marktsperren

**Date**: 2026-11-04
**Status**: Proposed

## Summary

Dieses Spec legt fest, wie BoxingGPT während eines Kampfes rechnet, wer gewinnt und wie: bei jedem Ereignis und jede Sekunde neu, aus der Prognose vor dem Kampf plus dem, was im Kampf passiert (Punktestand der verdeckten Zettel, Knockdowns, Schaden, Ermüdung). Zuerst läuft das als Wiedergabe aufgezeichneter Kämpfe, danach live im selben Code. Märkte sperren nur bei harten Auslösern (Knockdown, Unterbrechung, keine verlässlichen Daten, von Hand) und öffnen sich selbst wieder; ohne frische Daten gilt alles nach 2 Sekunden als gesperrt.

## Structure

Ein Sammelspec für zwei Scope Features (Spec G im Scope). Jedes Teilspec ist für sich baubar.

| Teilspec | Feature im Scope | Inhalt |
|---|---|---|
| [0007-kampfverlauf.md](0007-kampfverlauf.md) | 26 Kampfverlauf Prognose | Rechnung (Prior, Abbruchteil, Punkteteil), Märkte, Wiedergabe aufgezeichneter Kämpfe, Kurve 12.17, Lecktest, Parameter, Prüfstand je Phase |
| [0007-live-sperren.md](0007-live-sperren.md) | 31 Live Prognose und Marktsperren | Rechnung im Liveworker, Sperrregeln, schnelle Signale, Ablauf nach 2 s, Korrekturen, Sperren von Hand, WebSocket, Livekontrolle 12.20 |

**Reihenfolge beim Bauen**: Slice 5: Kampfverlauf mit Wiedergabe (braucht die Prognose vor dem Kampf und die Rundenwertung aus Spec E). Slice 7: Livebetrieb (braucht den Liveworker aus Spec H).

## Gemeinsame Verträge (gelten für beide Teilspecs)

**Eine Rechnung**: `prognosis::inplay::price(eingaben) -> (verteilung, märkte)` ist eine reine Funktion; der Zustand wird bei jedem Aufruf aus den gültigen Ereignissen gebildet. Wiedergabe (`inplay.replay` im Datenworker) und Livebetrieb (im Liveworker, Spec H) rufen dieselbe Funktion mit denselben Ereignissen zu denselben Zusagezeiten auf; die Sperrregeln stehen in `prognosis::inplay::locks`, ebenfalls ohne eigenen Zustand außer den aktiven Sperren.

**Märkte**: dieselben wie vor dem Kampf (Spec 0005b AC-2: `winner`, `method`, `round`, `distance`, `over_under_<x>`) plus `round_winner` der laufenden Runde; `round_winner` gibt es nur, wenn die Rundenwertung der Ebene nicht `unvalidated` ist (Spec 0005c). Status je Markt: `pre`, `open`, `locked`, `closed`, `not_offered`. Wir liefern faire Wahrscheinlichkeiten ohne Marge; Preise mit Marge, Partnerfeed und Abrechnung regelt Spec J.

**Zeit**: Jeder Tick hat eine Videozeit (`t_video_s` des Laufs) und eine Uhrzeit (`t_wall`). Ein Ereignis gilt ab seiner Zusagezeit (`t_video_s` plus `L`, Spec 0004); vorher ist es für die Rechnung unsichtbar.

**Datenmodell**

`inplay_tick` (nur anhängen, außer dass eine neue Wiedergabe die alte desselben Laufs und derselben Modellversion als Ganzes ersetzt)
| Feld | Typ | Pflicht | Hinweis |
|---|---|---|---|
| `id` | uuid (v7) | ja | |
| `bout_id`, `analysis_run_id` | uuid | ja | |
| `mode` | text | ja | `live`, `replay` |
| `model_version` | int | ja | Version von `inplay` (0 heißt Startwerte) |
| `tick_seq` | bigint | ja | steigend je Lauf, Art und Modellversion |
| `change_seq` | bigint | nein | `bout.change_seq` beim Rechnen (nur live) |
| `trigger` | text | ja | `event`, `signal`, `clock`, `correction`, `lock`, `unlock` |
| `trigger_ref` | uuid | nein | Ereignis, Korrektur oder Sperre |
| `t_video_s` | float8 | ja | |
| `t_wall` | timestamptz | ja | |
| `state` | jsonb | ja | Runde, Rundenzeit, Knockdowns, Anzählungen, Schaden, Ermüdung, Rundenwerte bisher, Abzüge |
| `distribution` | jsonb | ja | Verteilung über die restlichen Ausgänge (Form wie Spec 0005b) |
| `markets` | jsonb | ja | Wahrscheinlichkeiten je Markt |
| `market_status` | jsonb | ja | Status je Markt mit aktiven Sperrgründen |
| `valid_until` | timestamptz | nein | nur live, `t_wall` plus 2 s |
| `created_at` | timestamptz | ja | |

Eindeutig (`analysis_run_id`, `mode`, `model_version`, `tick_seq`); Index (`bout_id`, `mode`, `t_video_s`).

`market_lock`: `id`, `bout_id`, `analysis_run_id`, `mode`, `model_version`, `market` (`all` oder ein Markt), `reason` (`knockdown`, `referee_pause`, `no_data`, `manual`), `started_t_video_s`, `started_at`, `ended_t_video_s`, `ended_at` (beide leer, solange aktiv), `started_by`, `ended_by` (`system`, `user`), `user_id` (bei `user`), `note`, `created_at`; Index (`bout_id`, `mode`, `started_t_video_s`).

**Wem welche Tabelle gehört (Ergänzung zu Spec 0002)**

| Spec | Tabellen |
|---|---|
| G (dieses Spec) | `inplay_tick`, `market_lock` |

**Konfiguration**: `backend/config/prognosis.toml` Abschnitt `inplay` (Modellversion, Startwerte Version 0, Takt 1 s, Speicherschwelle 0,001, `valid_for_s` 2, Wartezeiten der Sperren); `backend/config/analysis.toml` Abschnitt `signals`. Keine Geheimnisse.

**Änderungen an anderen Specs**

- **Spec 0004**: neue Stufe `signals` (Eingänge `pose`, `track`, `groups`, `segments`; Signale `down_suspect`, `action_stopped`, `view_lost` mit eigener Zusagezeit neben `COMMIT_LATENCY_S` im Crate `domain`, Teilspec Live und Sperren), live und beim Upload gleich, Ergebnis als `signals.json` im Zwischenspeicher. Signale sind keine Ereignisse und ändern nie Statistik oder Quote, nur Sperren.
- **Spec 0002**: Prüfpfadaktionen `market.lock`, `market.unlock`; jede Erhöhung von `bout.change_seq` sendet `NOTIFY bout_change` mit `bout_id` und neuem Wert.
- **Spec 0005**: Der Prüfstand (0005e) bekommt die Phasengruppen aus Teilspec Kampfverlauf AC-10 und bewertet das Modell `inplay`; die Rundenwertung (0005c) wird auch auf laufende Runden angewandt (Merkmale je Minute der vergangenen Rundenzeit); `prediction.close` muss vor Runde 1 gelaufen sein.
- **Spec 0010**: Ticks (`mode = live`) und Sperren rufen `feed::append` in ihrer Transaktion auf, Sperren vor dem Tick; Wiedergaben nie.
- **design.md**: 12.17 und 12.20 wie in den Teilspecs; Sperrgründe nur noch Knockdown, Unterbrechung, keine Daten, von Hand.
- **Konzept**: Abschnitt 8.3, Tabelle der Marktsperren: Wiederöffnung automatisch statt nach Bestätigung, keine Sperren für Trefferserien und Rundenpausen (Entscheidung vom 04.11.2026); Abschnitt 10.3: ein bestätigender Mensch ist nicht Pflicht, Sperren von Hand bleiben möglich; Abschnitt 17 Punkt 7 teilweise entschieden (Bedienung der Livekontrolle regelt Spec H).

## Decision

**Chosen option**: Option 1 aus [rationale.md](rationale.md): Strukturmodell auf der Prognose vor dem Kampf mit geschlossener Rechnung unter 1 ms, als reine Funktion für Wiedergabe und Livebetrieb; Sperren nur bei harten Auslösern mit schnellen Signalen und Ablauf jeder Quote nach 2 s.

**Implementation skills**: `rust-concurrency` (`full-stack-skills/rust-skills`, `~/.claude/skills/rust-concurrency/`) · `rust-async-patterns` (`~/.claude/skills/rust-async-patterns/`) · `axum-web-framework` (`manutej/luxor-claude-marketplace`, `~/.claude/skills/axum-web-framework/`) · `sqlx` (`melonask/sqlx-skills`, `~/.claude/skills/sqlx/`) · `postgres` (`timescale/pg-aiguide`, `~/.claude/skills/postgres/`) · `m10-performance` (`actionbook/rust-skills`, `~/.claude/skills/m10-performance/`) · `probability-calibration` (`sports-data-hq/hockey-skills`, `~/.claude/skills/probability-calibration/`) · `backtesting` (`~/.claude/skills/backtesting/`)

## Build plan

Die Einzelschritte stehen in den Teilspecs.

Slice 5:
1. Kampfverlauf Schritte 1 bis 5 ([0007-kampfverlauf.md](0007-kampfverlauf.md)): Rechnung mit Startwerten, Tabellen, Stufe `signals`, Wiedergabe mit Sperren, Lecktest, Kurve 12.17, Training und Prüfstand je Phase.

Slice 7:
2. Live und Sperren Schritte 1 bis 4 ([0007-live-sperren.md](0007-live-sperren.md)): Rechnung im Liveworker, Sperrregeln mit Livegründen, WebSocket, Korrekturen, Livekontrolle 12.20, Vergleich Live gegen Wiedergabe.

## Consequences

**Positive**:
- Alle Märkte passen zu jedem Zeitpunkt zueinander und zur Prognose vor dem Kampf.
- Wiedergabe und Livebetrieb rechnen identisch; jede Liveaufnahme lässt sich später genau nachprüfen.
- Ein Ausfall des Workers sperrt von selbst.

**Negative / tradeoffs**:
- Die Preise sind nie schneller als die Zusagezeit der Ereignisse (Schläge 2,5 s); Zuschauer in der Halle sehen Treffer früher. Bewusst gewählt: offene Rundenpausen und keine Sperren bei Trefferserien geben dem Wettpartner mehr Risiko; er braucht eine Annahmeverzögerung (Spec J).
- Die Signale lösen auch bei Ausrutschern und Clinchtrennungen kurze Sperren aus.
- Wenige Parameter fassen nicht jede Eigenheit eines Kampfes; der Abbruchteil hängt stark an der Qualität von Wucht und `p_landed`.
- Die Rundenwertung für laufende Runden nutzt Merkmale je Minute, die am Rundenanfang stark schwanken; der Anteil `w` dämpft das.

**Neutral**:
- Neuer Auftrag `inplay.replay` im Datenworker, neue Stufe `signals` in der Erkennung.
- Ticks wachsen mit jedem Kampf (etwa 1.000 bis 3.000 je Kampf); kein Aufräumen nötig in dieser Größe.

## Follow-up

- [ ] Spec H: Liveworker ruft `inplay` im Prozess auf und meldet `frames_missing` und `lag`; Eckenbestätigung vor dem Start in der Livekontrolle.
- [ ] Spec J: Annahmeverzögerung beim Wettpartner, Partnerfeed aus `inplay_tick` und `market_lock`, Abrechnung nach `bout_end`.
- [ ] Neue Skills (`rust-async-patterns`, `m10-performance`, `backtesting`) im passenden `AGENTS.md` eintragen (`/audit` oder `/sync`), soweit noch nicht geschehen.

## Rationale

Begründung und verworfene Optionen: siehe [rationale.md](rationale.md).
