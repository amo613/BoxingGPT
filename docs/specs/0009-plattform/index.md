# 0009. Plattform: Konten, Rechtliches, Kämpferprofile, Events, Kennzahlen

**Date**: 2026-11-04
**Status**: Proposed

## Summary

Dieses Spec öffnet BoxingGPT für die Öffentlichkeit. Jeder kann sich ohne Passwort anmelden; Kämpfer und Veranstalter werden über Nachweis, Social Media Code oder Einladung eines Veranstalters bestätigt und bekommen damit ihre Rechte. Öffentliche Kämpferprofile, Eventseiten, ein Kalender und „Live now“ zeigen die Daten auf Deutsch und Englisch, gut auffindbar für Suchmaschinen und ohne interne Quellen. Rechtstexte und Zustimmungen sind versioniert, die Nutzung zählen wir selbst und nur mit Zustimmung.

## Structure

Ein Sammelspec für fünf Scope Features (Spec I im Scope). Jedes Teilspec ist für sich baubar.

| Teilspec | Feature im Scope | Inhalt |
|---|---|---|
| [0009-konten-rollen.md](0009-konten-rollen.md) | 33 Konten und Rollen | Anmeldung, Rechte aus Bestätigungen, drei Wege zur Bestätigung, Konto löschen |
| [0009-rechtliches.md](0009-rechtliches.md) | 34 Rechtliches, Datenschutz und Altersgrenze | Rechtstexte, Zustimmungen mit Version, Hinweis zur Zählung, Aufnahmezustimmung, Jugendregel |
| [0009-kaempferprofile.md](0009-kaempferprofile.md) | 35 Öffentliche Kämpferprofile | Profilseite, Clips, Suchmaschinen, öffentliche API mit fester Feldliste |
| [0009-events.md](0009-events.md) | 36 Events und kommende Kämpfe | Events und Karten der Veranstalter, Teilnahmeanfragen mit Einladung, eigene Ansetzungen, Eventseite, Kalender, Live now |
| [0009-kennzahlen.md](0009-kennzahlen.md) | 38 Produktkennzahlen | eigene Zählung mit Zustimmung, interne Übersicht |

**Reihenfolge beim Bauen**: alles in Slice 8; Rechtliches und Konten zuerst (vor jeder öffentlichen Seite), dann Profile, Events, Kennzahlen.

## Gemeinsame Verträge (gelten für alle Teilspecs)

**Eine App, zwei Bereiche**: Öffentliche Seiten unter `/de/...` und `/en/...` ohne Anmeldung (Profile, Events, Kalender, Live now, Rechtliches, Konto, Einladung); interne Seiten unter `/app/...` nur für `admin` und `analyst`; die Kameraseite `/camera/<token>` bleibt wie in Spec 0008. Sprache aus der Adresse, sonst aus dem Browser beim ersten Besuch.

**Öffentliche API**: alle öffentlichen Daten nur über `/api/v1/public/...` mit eigenen Antworttypen je Endpunkt, ohne Quellen, Angaben, Vertrauensstufen, Korrekturen oder Videoquellen; zwischenspeicherbar (`Cache-Control: public, s-maxage`). Begrenzung: 120 Abfragen je Minute und Adresse, je Prozess gezählt; die Adresse des Besuchers kommt aus dem vom Web gesetzten Kopf `X-Client-IP`, dem die API nur mit `INTERNAL_API_SECRET` traut; Abfragen des Webservers selbst (Seitenbau, Neuaufbau) tragen dieses Geheimnis und sind ausgenommen. Der Browser spricht die API nur über das Web an (`/api/*` wird an die API weitergereicht), deshalb gibt es weder CORS noch Cookies über fremde Herkunft.

**Rechte**: Alles außerhalb der öffentlichen und kontobezogenen Endpunkte verlangt standardmäßig `admin` oder `analyst` (Teilspec Konten AC-2); neue Konten sind `fan`.

**Eingaben von außen**: Alles, was Kämpfer und Veranstalter eintragen, wird eine Angabe (`claim`) der Quelle `fighter` oder `promoter` mit `submitted_by` und läuft durch Auflöser, Abgleich und Prüfliste aus Spec 0002 und 0003; nichts wird direkt in Spalten geschrieben.

**Datenmodell (neu und geändert)**

| Tabelle | Teilspec | Inhalt |
|---|---|---|
| `account_claim` (neu) | Konten | Anspruch eines Kontos auf einen Kämpfer oder Veranstalter mit Weg und Status |
| `consent` (neu) | Rechtliches | jede Zustimmung mit Version |
| `bout_participation_request` (neu) | Events | Teilnahmeanfrage an einen Kämpfer |
| `product_event` (neu) | Kennzahlen | gezählte Nutzung |
| `app_user` (Spec 0001) | Konten | `role` mit `fan`, dazu `deleted_at` |
| `claim` (Spec 0002) | Events | `submitted_by` |

**Konfiguration**: `INTERNAL_API_SECRET` (Web zur API), `PUBLIC_SITE_URL`, `REVALIDATE_SECRET`, `INVITE_TOKEN_SECRET`, `DEFAULT_USER_ROLE = fan`.

**Wem welche Tabelle gehört (Ergänzung zu Spec 0002)**

| Spec | Tabellen |
|---|---|
| I (dieses Spec) | `account_claim`, `consent`, `bout_participation_request`, `product_event` |

**Änderungen an anderen Specs**

- **Spec 0001**: Clerk von „nur mit Einladung“ auf öffentliche Registrierung (Google, Apple, Code per Mail); `DEFAULT_USER_ROLE = fan` in derselben Migration; bestehende Konten behalten ihre Rolle, Teammitglieder bekommen ihre Rolle von einem Admin; `app_user.role` mit `fan`; alle bisherigen internen Endpunkte verlangen `admin` oder `analyst`.
- **Spec 0002**: `claim.submitted_by`; Prüfpfadaktionen `account_claim.approve`, `account_claim.reject`, `account_claim.revoke`, `portrait.decide`, `user.role`, `user.delete` (Akteur `system` bei automatischer Bestätigung); das Zusammenführen von Kämpfern und Organisationen nimmt `account_claim` und `bout_participation_request` mit; die Abkürzung `adult_verified` über ein Regelwerk `pro` oder `elite` gilt nicht, wenn das Regelwerk nur aus einer Angabe der Quelle `promoter` stammt.
- **Spec 0008**: `POST /api/v1/events/{id}/live-sessions` verlangt die Aufnahmezustimmung (Teilspec Rechtliches AC-4) und ist auch für bestätigte Veranstalter des Events erlaubt, dann nur am Eventtag plus oder minus einen Tag.
- **design.md**: 12.26 mit den drei Wegen und Teilnahmeanfragen; 12.27 Hinweis zur Zählung mit gleich großen Knöpfen; 12.28 eigene Übersicht.

## Decision

**Chosen option**: Option 1 aus [rationale.md](rationale.md): Clerk mit öffentlicher Registrierung, Rechte nur aus bestätigten Ansprüchen, Nutzereingaben als Angaben im bestehenden Feldregister, öffentliche Seiten in Next.js auf einer öffentlichen API mit fester Feldliste, Zustimmungen und Nutzung in eigenen Tabellen.

**Implementation skills**: `clerk` · `clerk-setup` · `clerk-custom-ui` · `clerk-backend-api` (`clerk/skills`, `~/.claude/skills/<name>/`) · `nextjs-turbopack` (`affaan-m/ecc`, `~/.claude/skills/nextjs-turbopack/`) · `vercel-react-best-practices` (`~/.claude/skills/vercel-react-best-practices/`) · `tailwind-design-system` (`~/.claude/skills/tailwind-design-system/`) · `axum-web-framework` (`manutej/luxor-claude-marketplace`, `~/.claude/skills/axum-web-framework/`) · `sqlx` (`melonask/sqlx-skills`, `~/.claude/skills/sqlx/`) · `postgres` (`timescale/pg-aiguide`, `~/.claude/skills/postgres/`) · `ffmpeg` (`~/.claude/skills/ffmpeg/`)

## Build plan

Die Einzelschritte stehen in den Teilspecs.

Slice 8:
1. Rechtliches Schritte 1 bis 3 ([0009-rechtliches.md](0009-rechtliches.md)) und Konten Schritte 1 bis 4 ([0009-konten-rollen.md](0009-konten-rollen.md)).
2. Kämpferprofile Schritte 1 bis 4 ([0009-kaempferprofile.md](0009-kaempferprofile.md)).
3. Events Schritte 1 bis 4 ([0009-events.md](0009-events.md)), danach Rechtliches Schritt 4 (Aufnahmezustimmung, Tests zur Jugend).
4. Kennzahlen Schritte 1 bis 3 ([0009-kennzahlen.md](0009-kennzahlen.md)).

## Consequences

**Positive**:
- Kämpfer und Veranstalter pflegen ihre Daten selbst, ohne dass Vertrauensstufen und Prüfliste umgangen werden.
- Zehntausende Profile sind auffindbar, billig ausgeliefert und frei von internen Quellen.
- Jede Zustimmung und jede Bestätigung ist nachweisbar.

**Negative / tradeoffs**:
- Das Team prüft Nachweise und unklare Codes von Hand.
- Kämpfer mit Konto bekommen Teilnahmeanfragen nur im Konto, nicht per Mail (kein eigener Maildienst).
- Die eigene Zählung kann weniger als ein Analysedienst; Auswertungen über 12.28 hinaus brauchen neue Abfragen.
- Clips aus Videos brauchen Speicher und Rechenzeit beim ersten Aufruf.

**Neutral**:
- Neue öffentliche Routen, öffentliche API, Sitemap; Clerk Einstellungen ändern sich.

## Follow-up

- [ ] Eigener Maildienst für Benachrichtigungen, falls Kämpfer mit Konto Anfragen verpassen.
- [ ] Folgen von Kämpfern und Veranstaltern (Konzept Abschnitt 11) bei Bedarf als eigenes Feature.

## Rationale

Begründung und verworfene Optionen: siehe [rationale.md](rationale.md).
