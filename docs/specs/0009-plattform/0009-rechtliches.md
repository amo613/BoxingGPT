# 0009b. Rechtliches, Zustimmungen und Altersgrenze

## Summary

Datenschutz, Nutzungsbedingungen und Impressum sind versionierte Textseiten auf Deutsch und Englisch, deren Inhalt du lieferst. Jede Zustimmung (Bedingungen, Datenschutz, Nutzungszahlen, Aufnahme der Kämpfer bei Livesitzungen) wird mit Version gespeichert. Ein schmaler Hinweis unten fragt nach der Zählung der Nutzung. Kämpfe mit Minderjährigen haben auf unserer Plattform nie Märkte; öffentlich erscheinen sie wie alle anderen.

## Requirements

**User stories**:
- Als Besucher will ich die Rechtstexte in meiner Sprache lesen und entscheiden, ob meine Nutzung gezählt wird.
- Als Betreiber will ich jede Zustimmung mit Version nachweisen können.

**Acceptance criteria**:
- **AC-1**: `/de/legal/privacy`, `/de/legal/terms`, `/de/legal/imprint` und dieselben unter `/en` zeigen die Texte aus `web/content/legal/<sprache>/<dokument>.md` (Kopfdaten `version`, `valid_from`) als ruhige Textseiten mit Inhaltsverzeichnis (12.27); jede Seite verlinkt sie im Fuß.
- **AC-2**: Nach der Anmeldung (auch über Google oder Apple) fragt die Seite vor jeder schreibenden Aktion nach Zustimmung zu den aktuellen Nutzungsbedingungen (samt Bestätigung, mindestens 16 Jahre alt zu sein) und zum Datenschutz; gespeichert als zwei Zeilen `consent` (`terms`, `privacy`) mit Version. Fehlt eine gültige Zeile oder gibt es eine neue Version, antwortet die API auf jede nicht lesende Anfrage mit 409 `consent_required`, außer bei `/api/v1/consents`, `/api/v1/me/consents`, `DELETE /api/v1/me`, `/api/v1/webhooks` und `/feed/v1` (Spec 0010); Lesen geht weiter. Für bestehende Teamkonten werden die Zeilen bei der Einführung einmal angelegt.
- **AC-3**: Ein schmaler Hinweis unten fragt beim ersten Besuch nach der Zählung der Nutzung (Teilspec Kennzahlen), mit „Annehmen“ und „Ablehnen“ gleich groß. Die Wahl steht im notwendigen Cookie `bgpt_consent` (`1` oder `0`, 12 Monate); „Annehmen“ legt zusätzlich die anonyme Kennung an und eine `consent` Zeile mit ihr, „Ablehnen“ schreibt nur das Cookie. Nach einer Anmeldung schickt die Seite den Stand des Cookies einmal als Zeile des Kontos. Über „Cookie Einstellungen“ im Fuß jederzeit änderbar. Eine neue Version des Datenschutzes fragt nicht neu nach der Zählung; die Zeile nennt nur die Version.
- **AC-4**: Wer eine Livesitzung anlegt (Spec 0008), bestätigt für das Event, dass die Kämpfer über Aufnahme und Analyse informiert sind und zustimmen; gespeichert als `consent` mit `kind = fighter_recording` und `event_id`. Ohne diese Zeile antwortet `POST /api/v1/events/{id}/live-sessions` mit 409 `recording_consent_missing`.
- **AC-5**: Für Kämpfe mit `adult_eligible = false` gibt es nie Märkte (Spec 0007, Status `not_offered`); öffentliche Seiten zeigen sie wie alle anderen. Ein Test prüft beides über Profil, Event und Live now.
- **AC-6**: Löschanfragen: Konten löscht der Nutzer selbst (Teilspec Konten AC-7) oder ein Admin über dieselbe Funktion; Videos über das bestehende Löschen (Spec 0002).

## Decision

**Chosen option**: Rechtstexte als versionierte Dateien im Web, Zustimmungen in einer Tabelle zum Anhängen, eigener schmaler Hinweis ohne Fremddienst, Zustimmung zur Aufnahme beim Anlegen der Livesitzung.

Kurze Begründung: Texte als Dateien lassen sich prüfen und versionieren wie Code; eine eigene Tabelle macht jede Zustimmung nachweisbar; ein eigener Hinweis ist kleiner als ein fremdes Werkzeug, weil nur die Nutzungszählung eine Zustimmung braucht. Zweitbeste Wahl wäre ein fertiges Werkzeug für Zustimmungen gewesen; mehr als nötig für eine einzige Frage.

## Feature design

### Datenmodell

`consent` (nur anhängen): `id`, `user_id` (leer bei anonym), `anonymous_id` (leer bei Konto), `kind` (`terms`, `privacy`, `analytics`, `fighter_recording`), `version` (bei `analytics` und `fighter_recording` die Version des Datenschutzes), `granted` (bool), `event_id` (nur `fighter_recording`), `created_at`. Gültig ist je Person und Art die neueste Zeile.

### API surface

| Endpoint | Method | Key inputs | Key outputs | Auth | Key errors |
|---|---|---|---|---|---|
| `/api/v1/consents` | POST | `kind`, `granted`, `version`, `anonymous_id` (ohne Konto) | Zeile | offen oder angemeldet, begrenzt | 422 (falsche Version) |
| `/api/v1/me/consents` | GET | | gültige Zustimmungen, offene neue Versionen | angemeldet | |
| `/api/v1/legal/versions` | GET | | aktuelle Version je Dokument | offen | |

### Value sourcing

| Aktion | Wert | Quelle |
|---|---|---|
| Rechtsseite | Text, Version | `web/content/legal/<sprache>/<dokument>.md` |
| Zustimmung nötig | aktuelle Version | Kopfdaten der Dateien; die API liest sie beim Bauen aus `web/content/legal` (gleiches Repository, `include_str!`), das Web aus denselben Dateien |
| Zählung erlaubt | Wahl | Cookie `bgpt_consent` |
| Aufnahme | Bestätigung | `consent` mit `fighter_recording` und `event_id` |
| Märkte | Jugend | `bout.adult_eligible` (Spec 0002) |

### Key invariants

- Keine anonyme Kennung und kein Nutzungsereignis ohne Zustimmung zur Zählung.
- Keine Livesitzung ohne Zustimmung zur Aufnahme für das Event.

### Security model

GA Feature: Zustimmungen werden nie geändert, nur neu angehängt; Rechtstexte ändern sich nur per Commit.

### Configuration required

- `web/content/legal/` mit den Texten (von dir geliefert)

### Critical test scenarios

- Neue Version der Bedingungen: angemeldeter Nutzer kann lesen, Schreiben ergibt 409 bis zur Zustimmung, verifies **AC-2**.
- Ablehnen im Hinweis: keine anonyme Kennung, keine Zeile, Nutzungsereignisse werden verworfen, verifies **AC-3**.
- Anmeldung mit Apple ohne Zustimmung: Lesen geht, erster Schreibversuch 409, verifies **AC-2**.
- Livesitzung ohne Aufnahmezustimmung: 409, verifies **AC-4**.
- Jugendkampf: öffentlich sichtbar, alle Märkte `not_offered`, verifies **AC-5**.
- Rechtsseiten in beiden Sprachen mit Inhaltsverzeichnis, verifies **AC-1**.

## Build plan

Slice 8 (vor allen öffentlichen Seiten):
1. Rechtsseiten aus Dateien, Versionen, Fuß, satisfies **AC-1**
2. Migration `consent`; Zustimmung beim Anlegen des Kontos und bei neuen Versionen, satisfies **AC-2**
3. Hinweis zur Zählung mit Cookie und Zeile, satisfies **AC-3**
4. Aufnahmezustimmung bei Livesitzungen, Tests zu Jugend und Löschen, satisfies **AC-4**, **AC-5**, **AC-6**
