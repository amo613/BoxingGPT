# 0009a. Konten und Rollen

## Summary

Jeder kann sich ohne Passwort anmelden (Google, Apple oder Code per Mail) und ist damit Fan. Kämpfer und Veranstalter wird man, indem man ein Kämpferprofil oder einen Veranstalter beansprucht und bestätigt wird: per Nachweis, den unser Team prüft, per Code im eigenen Social Media Profil oder per Einladung eines bestätigten Veranstalters. Was jemand darf, ergibt sich aus diesen Bestätigungen; ein eigenes Rollensystem gibt es nicht.

## Requirements

**User stories**:
- Als Fan will ich mich in Sekunden anmelden.
- Als Kämpfer will ich mein Profil übernehmen und pflegen.
- Als Veranstalter will ich meine Events verwalten.
- Als Team will ich Anträge schnell prüfen und sehen, wer was darf.

**Acceptance criteria**:
- **AC-1**: Öffentliche Anmeldung über Clerk mit Google, Apple und Code per Mail; beim ersten API Aufruf entsteht `app_user` mit `role = fan` (`DEFAULT_USER_ROLE = fan`, umgestellt in derselben Migration, die Clerk öffnet; bestehende Konten behalten ihre Rolle). Die Rollen `admin` und `analyst` vergibt nur ein Admin (`PATCH /api/v1/admin/users/{id}`).
- **AC-2**: Alle Endpunkte außerhalb von `/api/v1/public`, `/api/v1/me`, `/api/v1/consents`, `/api/v1/legal`, `/api/v1/telemetry`, `/api/v1/promoter`, `/api/v1/participation-requests`, `/api/v1/camera`, `/api/v1/webhooks`, `/api/betting` und `/feed/v1` (eigener Partnerschlüssel, Spec 0010) verlangen standardmäßig `admin` oder `analyst` (ein Prüfer für alle Routen, nicht je Route); `/api/v1/admin/*` bleibt nur `admin` (Spec 0001). Rechte von Kämpfern und Veranstaltern folgen der Tabelle unten und werden an einer Stelle geprüft (`authz::can(user, action, resource)`, löst `merged_into` zuerst auf). Fehlt das Recht: 403; gibt es das Objekt nicht: 404. Ein Test ruft jede bisherige Route als `fan` auf und erwartet 403.
- **AC-3**: Anspruch per Nachweis: `POST /api/v1/me/claims` mit `target_kind`, `target_id`, `method = evidence` und bis zu 3 Dateien (Bild oder PDF, je höchstens 10 MB, privat im Medienspeicher); `pending` in der Prüfliste der Admins (12.8), die mit Notiz bestätigen oder ablehnen. Für einen Veranstalter, den es noch nicht gibt, bleibt `target_id` leer und der Name steht in `note`; der Admin legt die Organisation beim Bestätigen an. Bei `target_kind = organization` ist nur `evidence` erlaubt (sonst 422).
- **AC-4**: Anspruch per Code (nur Kämpfer): Der Nutzer gibt die Adresse seines Profils an; erlaubt sind nur `https` Adressen von Instagram, TikTok, X, Facebook und YouTube (keine Weiterleitung auf andere Hosts, keine privaten Adressen). Er bekommt einen Code (`BGPT` plus 6 Zeichen, 7 Tage gültig, einmal verwendbar). `POST /api/v1/me/claims/{id}/check` lädt die öffentliche Seite ohne Anmeldung (höchstens einmal je Minute) und sucht den Code nur in der Profilbeschreibung (Metaangaben `description` und `og:description`), nicht in Kommentaren. Gefunden und die normalisierte Adresse (ohne `www`, Schrägstrich am Ende und Abfrageteil) gleicht einem `fighter_link` dieses Kämpfers: bestätigt (`method = social_code`, Prüfpfad mit Akteur `system`). Gefunden bei unbekannter Adresse, nicht lesbare Seite oder 10 Versuche erreicht: `pending` für die Admins mit Adresse und Code.
- **AC-5**: Anspruch per Einladung eines Veranstalters: siehe Teilspec Events AC-3; nur Kämpfer, die dieser Veranstalter selbst neu angelegt hat und die noch kein bestätigtes Konto haben, werden dabei automatisch bestätigt (`method = promoter_invite`); sonst bleibt der Anspruch `pending` für die Admins.
- **AC-6**: Je Kämpfer höchstens ein bestätigtes Konto und je Konto höchstens ein bestätigter Kämpfer (Teilindizes); ein Veranstalter kann mehrere bestätigte Konten haben; je Konto und Ziel höchstens ein offener Antrag; höchstens 5 neue Anträge je Konto und Tag. Ein Anspruch auf einen schon bestätigten Kämpfer bleibt `pending` mit `contested`. Admins können Bestätigungen zurücknehmen (`revoked`). Beim Zusammenführen von Kämpfern oder Organisationen (Spec 0002) wandern Ansprüche und Teilnahmeanfragen mit; treffen zwei bestätigte Ansprüche aufeinander, bleibt der ältere, der andere wird `pending` mit `contested`.
- **AC-7**: `DELETE /api/v1/me` löscht zuerst in der Datenbank (wiederholbar): `app_user` behält nur Kennung und `deleted_at` (Mail und Name leer), Ansprüche `revoked`, Nachweisdateien gelöscht, Angaben bleiben mit leerem `submitted_by`, Nutzungsereignisse verlieren die Nutzerkennung; danach löscht der Auftrag `user.delete_clerk` den Clerk Nutzer (mit Wiederholung). Der letzte Admin kann sich nicht löschen (409 `last_admin`). Prüfpfad `user.delete`.
- **AC-8**: Entscheidungen über Ansprüche (auch automatische, Akteur `system`), Rollenwechsel und Löschungen stehen im Prüfpfad (`account_claim.approve`, `account_claim.reject`, `account_claim.revoke`, `user.role`, `user.delete`).
- **AC-9**: Ansicht 12.26 zeigt Profil, Rolle, Ansprüche mit Status, die Suche nach dem eigenen Kämpferprofil oder Veranstalter (`GET /api/v1/public/search`), die Wege zur Bestätigung, offene Teilnahmeanfragen (Teilspec Events), für bestätigte Kämpfer das Bearbeiten der eigenen Angaben und „Konto löschen“ mit Bestätigung.
- **AC-10**: Ein bestätigter Kämpfer ändert eigene Angaben über `PATCH /api/v1/me/fighter` (nur Spitzname, Auslage, Größe, Reichweite, Links); jede Änderung wird eine Angabe der Quelle `fighter` (Stufe `self_reported`). Ein Porträt lädt er über `POST /api/v1/me/fighter/portrait` hoch; es entsteht `fighter_portrait` mit `license = fighter_provided`, sichtbar erst nach Freigabe durch einen Admin (`approved_by`).

## Decision

**Chosen option**: Clerk für die Anmeldung, eine Rolle `fan` plus Bestätigungen in `account_claim` als einzige Quelle der Rechte, drei Wege zur Bestätigung.

Kurze Begründung: Clerk ist schon da und kann alle drei Anmeldearten; Rechte aus Bestätigungen statt aus frei vergebenen Rollen verhindern, dass jemand Kämpfer ist, ohne dass klar ist, welcher. Die drei Wege decken bekannte Kämpfer (Social Media), unbekannte (Nachweis) und solche ohne Konto (Einladung) ab. Zweitbeste Wahl wäre ein Rollenfeld je Nutzer gewesen; einfacher, aber ohne Bezug zum Kämpfer oder Veranstalter.

## Feature design

### Rechte

| Wer | Darf zusätzlich zu öffentlichen Seiten |
|---|---|
| Fan (jedes Konto) | eigenes Konto, Zustimmungen, Ansprüche stellen |
| Kämpfer (bestätigt für Kämpfer X) | Angaben zu X eintragen (AC-10), kommende Kämpfe von X melden, Teilnahmeanfragen für X beantworten |
| Veranstalter (bestätigt für Organisation O) | Events von O anlegen und ändern, Kampfkarten, Kämpfer anlegen, Teilnahmeanfragen senden, Ergebnisse melden (Quelle `promoter`, Stufe `promoter_confirmed`), Livesitzungen für Events von O am Eventtag plus oder minus einen Tag (Spec 0008) |
| `analyst` | alles Interne lesen und bearbeiten (Spec 0001) |
| `admin` | zusätzlich Rollen, Ansprüche und Porträts entscheiden, Löschen |

### Datenmodell

`account_claim`: `id`, `user_id`, `target_kind` (`fighter`, `organization`), `target_id` (leer nur bei einer neuen Organisation), `method` (`evidence`, `social_code`, `promoter_invite`), `status` (`pending`, `approved`, `rejected`, `revoked`), `evidence` (jsonb: Medienkennungen), `social_url`, `code`, `code_expires_at`, `check_attempts`, `contested` (bool), `note`, `decided_by`, `decided_at`, `created_at`; Teilindizes eindeutig (`target_id`) für `target_kind = fighter` und `status = approved`, eindeutig (`user_id`) für dieselben Zeilen, eindeutig (`user_id`, `target_kind`, `target_id`) für `status = pending`.

`app_user.role` erlaubt `fan`, `analyst`, `admin`; dazu `deleted_at`.

### API surface

| Endpoint | Method | Key inputs | Key outputs | Auth | Key errors |
|---|---|---|---|---|---|
| `/api/v1/me` | GET | | Konto, Rolle, bestätigte Kämpfer und Organisationen | angemeldet | 401 |
| `/api/v1/me` | DELETE | | 204 | angemeldet | 401 |
| `/api/v1/me/claims` | POST | `target_kind`, `target_id`, `method`, Dateien oder `social_url` | Antrag (bei `social_code` mit Code) | angemeldet | 404, 409 (schon bestätigt für dieses Konto), 413, 422 |
| `/api/v1/me/claims` | GET | | eigene Anträge | angemeldet | |
| `/api/v1/me/claims/{id}/check` | POST | | Antrag mit Ergebnis | angemeldet | 404, 429 (zu oft), 410 (Code abgelaufen) |
| `/api/v1/me/fighter` | PATCH | Felder nach AC-10 | Angaben | bestätigter Kämpfer | 403, 422 |
| `/api/v1/me/fighter/portrait` | POST | Bild (höchstens 10 MB) | Porträt `pending` | bestätigter Kämpfer | 403, 413 |
| `/api/v1/public/search` | GET | `kind` (`fighter`, `organization`), `q` | Treffer mit Kennung, Name, Land, Bilanz | offen, begrenzt | |
| `/api/v1/admin/claims` | GET | `status`, `cursor`, `limit` | Prüfliste | `admin` | 403 |
| `/api/v1/admin/claims/{id}/decide` | POST | `decision` (`approve`, `reject`, `revoke`), `note`, bei neuer Organisation deren Name und Land | Antrag | `admin` | 404, 409 |
| `/api/v1/admin/portraits/{id}/decide` | POST | `decision` | Porträt | `admin` | 404 |
| `/api/v1/admin/users/{id}` | PATCH | `role` | Konto | `admin` | 404, 422 |

### Value sourcing

| Aktion | Wert | Quelle |
|---|---|---|
| Rechte | Kämpfer, Organisation | `account_claim` mit `status = approved` |
| Code prüfen | bekannte Adresse | `fighter_link` des Kämpfers (Spec 0002) |
| Code prüfen | Seiteninhalt | öffentlicher Abruf der Adresse über den Abruf aus Spec 0003 (Tempo, keine Anmeldung) |
| Angaben eintragen | Quelle, Stufe | `source = fighter` oder `promoter` (Spec 0002), `claim.submitted_by` |
| Rolle | intern | `app_user.role` |

### Key invariants

- Rechte als Kämpfer oder Veranstalter gibt es nur über eine bestätigte Zeile in `account_claim`.
- Ein Kämpfer hat höchstens ein bestätigtes Konto.

### Security model

GA Feature: jede Entscheidung im Prüfpfad, Nachweise privat (signierte Adressen, nur für `admin`), Codeprüfung mit Grenze je Antrag, alle Schreibwege über `authz::can`.

### Configuration required

- Clerk: öffentliche Registrierung an, Google, Apple und Code per Mail aktiviert, Apple Schlüssel im Clerk Dashboard

### Critical test scenarios

- Anmeldung mit Apple: Konto `fan`, interne Seite 403, verifies **AC-1**, **AC-2**.
- Kämpfer mit Nachweis: Antrag, Team bestätigt, Kämpfer darf Größe eintragen, verifies **AC-3**.
- Code in bekanntem Instagram Profil: automatisch bestätigt; in unbekanntem: `pending`, verifies **AC-4**.
- Zweiter Anspruch auf denselben Kämpfer: `contested`, verifies **AC-6**.
- Kämpfer ändert einen anderen Kämpfer: 403; `fan` ruft eine interne Route: 403, verifies **AC-2**.
- Code nur in einem Kommentar unter dem Profil: nicht bestätigt, verifies **AC-4**.
- Zusammenführen zweier Kämpfer mit je einem bestätigten Konto: älteres bleibt, anderes `contested`, verifies **AC-6**.
- Letzter Admin löscht sich: 409, verifies **AC-7**.
- Konto löschen: Name und Mail leer, Angaben bleiben, verifies **AC-7**.

## Build plan

Slice 8:
1. Clerk öffentlich, `app_user` mit `fan`, `authz::can`, Rechtetabelle, Adminrollen, satisfies **AC-1**, **AC-2**, **AC-8**
2. Migration `account_claim`; Anspruch per Nachweis mit Prüfliste, satisfies **AC-3**, **AC-6**
3. Anspruch per Code mit Abruf, satisfies **AC-4**
4. Eigene Angaben und Porträt, Suche, Konto löschen, Ansicht 12.26, satisfies **AC-7**, **AC-9**, **AC-10**
