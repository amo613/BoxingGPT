# 0001c. Interner Zugang

## Summary

Nur eingeladene Personen kommen in BoxingGPT. Angemeldet wird über Clerk mit Google; einen Passkey (Anmeldung per Fingerabdruck oder Gesicht) richtet man nach der ersten Anmeldung ein, sofern der Clerk Tarif es erlaubt. Das Rust Backend prüft jedes Clerk Token selbst und führt eine eigene Nutzertabelle mit Rolle; am Anfang sind alle Admin, die Trennung in Admin und Analyst ist vorbereitet. Videos werden nur über signierte Adressen ausgeliefert, die nicht erratbar sind und ablaufen.

## Requirements

**User stories**:
- Als Projektinhaber will ich, dass nur eingeladene Personen BoxingGPT sehen, damit Daten und Videos geschützt sind.
- Als Nutzer will ich mich ohne Passwort anmelden (Google, danach optional Passkey).
- Als Admin will ich einen Adminbereich, der jetzt die Nutzer zeigt und später Team und Einstellungen verwaltet.

**Acceptance criteria**:
- **AC-1**: Wer nicht angemeldet ist, wird von jeder Seite außer `/sign-in` und `/sign-up` zur Anmeldung geleitet; jeder API Aufruf ohne gültiges Token liefert 401, außer `GET /health` und `GET /openapi.json`.
- **AC-2**: Neue Konten entstehen nur über eine Clerk Einladung: der Einladungslink führt auf `/sign-up`, das nur mit Einladungsticket funktioniert; eine Registrierung ohne Ticket schlägt fehl und zeigt einen verständlichen Text.
- **AC-3**: Anmeldung funktioniert mit Google. Wer angemeldet ist, kann unter `/account` einen Passkey anlegen und sich danach damit anmelden, sofern der Clerk Tarif Passkeys enthält (sonst ist das vermerkt und die Oberfläche zeigt nur Google).
- **AC-4**: Beim ersten Aufruf eines neuen Nutzers entsteht genau ein interner Nutzerdatensatz mit Mail und Name aus dem Token; weitere oder gleichzeitige Aufrufe erzeugen keine Dublette.
- **AC-5**: Der Adminbereich (`/admin` in der Oberfläche, `/api/v1/admin/*` im Backend) ist nur für die Rolle `admin` erreichbar; `analyst` bekommt 403. Neue Nutzer bekommen `DEFAULT_USER_ROLE` (jetzt `admin`; ab Slice 8 `fan` und öffentliche Registrierung, Spec 0009a; dann verlangen alle internen Endpunkte `admin` oder `analyst`). Eine Rollenänderung wirkt spätestens nach 60 Sekunden.
- **AC-6**: Nach dem Abmelden ist die Oberfläche gesperrt; ein altes Token wird vom Backend spätestens nach seinem Ablauf abgewiesen.
- **AC-7**: Das Backend weist Token mit falschem Aussteller, abgelaufener Zeit, nicht erlaubter Herkunft (`azp`) oder unbekanntem Schlüssel mit 401 ab; wechselt Clerk die Schlüssel, lädt das Backend sie ohne Neustart neu.
- **AC-8**: Medien sind nur über eine signierte Adresse erreichbar, die `max(2 × Dauer, 1 Stunde)` gilt; abgelaufene oder veränderte Adressen liefern 403. Abspielen über die ganze Dauer und Springen funktionieren (Teilabrufe über `Range`, auch die Safari Probe `bytes=0-1` und `HEAD`).
- **AC-9**: Anmelde und Registrierungsseite folgen dem Designsystem ([0001-designsystem.md](0001-designsystem.md)), nicht der Standardoptik von Clerk.

## Decision

**Chosen option**: Clerk als Anmeldedienst mit Einladungspflicht, eigene Anmelde und Registrierungsseiten über die Clerk Hooks, Mail und Name als Zusatzangaben im Clerk Sitzungstoken, Tokenprüfung im Rust Backend über die öffentlichen Clerk Schlüssel, Rollen in der eigenen Datenbank.

Runner up: die vorgefertigten Clerk Seiten mit angepasster Optik (weniger Code, aber schwer ganz vom Clerk Look zu lösen).

**Implementation skills**: `clerk` · `clerk-setup` · `clerk-custom-ui` · `clerk-backend-api` · `clerk-testing` (alle `clerk/skills`, `~/.claude/skills/<name>/`) · `axum-web-framework` (`manutej/luxor-claude-marketplace`, `~/.claude/skills/axum-web-framework/`) · `nextjs-turbopack` (`affaan-m/ecc`, `~/.claude/skills/nextjs-turbopack/`)

## Feature design

**Data model sketch**

`app_user`
| Feld | Typ | Pflicht | Hinweis |
|---|---|---|---|
| `id` | uuid (v7) | ja | Primärschlüssel, in der Anwendung erzeugt |
| `clerk_user_id` | text | ja | eindeutig |
| `email` | text | nein | aus dem Token (Claim `email`) |
| `display_name` | text | nein | aus dem Token (Claim `name`) |
| `role` | text | ja | `admin` oder `analyst` (Check Constraint) |
| `created_at` | timestamptz | ja | Postgres `now()` |
| `last_seen_at` | timestamptz | ja | höchstens einmal pro Minute aktualisiert |

**API surface**

| Endpoint | Method | Key inputs | Key outputs | Auth | Key errors |
|---|---|---|---|---|---|
| `/health` | GET | keine | `status`, `db`, `version` | keine | 503 nur bei arbeitsunfähigem Prozess |
| `/openapi.json` | GET | keine | OpenAPI Beschreibung | keine | |
| `/api/v1/me` | GET | Token | `id`, `email`, `display_name`, `role` | Clerk Token | 401 |
| `/api/v1/admin/users` | GET | Token, `cursor` | Liste der Nutzer mit Rolle | Clerk Token, Rolle `admin` | 401, 403 |
| `/api/v1/media/{id}` | GET | Medienkennung | `MediaAsset` Felder (Dauer, Bildrate, Größe, Auflösung, Typ) plus `url`, `expires_at` | Clerk Token | 401, 404 |
| `/media/{id}` | GET, HEAD | `exp`, `sig` (Abfrageparameter), `Range` | Bytes, 206 bei Teilabruf mit `Content-Range` | signierte Adresse | 403, 404, 416 |

**Ablauf**
- Oberfläche: `ClerkProvider` um die App. `proxy.ts` (Next.js 16 Name für die Middleware) schützt alle Routen außer `/sign-in(.*)` und `/sign-up(.*)`.
- `/sign-in`: eigener Code über die Clerk Hooks; Hauptknopf „Continue with Google“, zweiter Knopf „Use passkey“ für alle, die schon einen haben.
- `/sign-up`: nur mit Einladungsticket aus dem Link (`__clerk_ticket`, Clerk Strategie `ticket`); ohne Ticket kein Formular, sondern ein Hinweis.
- `/account`: Passkey anlegen (Clerk `user.createPasskey()`), Abmelden.
- Clerk Fehler werden über ihren `code` auf eigene Texte abgebildet; unbekannte Codes zeigen einen allgemeinen Text mit Anfragekennung.
- Einladungen verschickst du bis Spec I über das Clerk Dashboard, mit Weiterleitung auf `APP_URL/sign-up`.
- Clerk Sitzungstoken wird im Dashboard um die Claims `email` und `name` erweitert. Die Oberfläche sendet das Token als `Authorization: Bearer` an das Backend (Server über `API_URL`, Browser über `NEXT_PUBLIC_API_URL`).
- Backend: eine axum Middleware prüft das Token (RS256) gegen `CLERK_ISSUER/.well-known/jwks.json`. Schlüssel im Speicher, Neuladen bei unbekannter Schlüsselkennung, höchstens einmal pro Minute. Geprüft: `iss`, `exp`, `nbf` (5 Sekunden Spielraum), `azp` in `CLERK_AUTHORIZED_PARTIES`. CORS erlaubt `CORS_ALLOWED_ORIGINS` mit Kopfzeile `Authorization`.
- Danach `app_user` per `INSERT … ON CONFLICT (clerk_user_id) DO UPDATE`. Ein Zwischenspeicher im Prozess (`sub` → Nutzerkennung und Rolle, 60 Sekunden gültig) sorgt dafür, dass das höchstens einmal pro Minute und Nutzer schreibt.

**Signierte Medienadressen**
- `url` ist ein relativer Pfad `/media/{id}?exp=<unix sekunden>&sig=<signatur>`; die Oberfläche setzt `NEXT_PUBLIC_API_URL` davor. Das Video lädt direkt vom Backend, nie über Next.js.
- `sig = base64url(HMAC_SHA256(MEDIA_URL_SECRET, "{media_id}\n{exp}"))`, geprüft mit zeitkonstantem Vergleich; während eines Schlüsselwechsels wird auch `MEDIA_URL_SECRET_PREVIOUS` akzeptiert.
- Gültigkeit: `exp = jetzt + max(2 × duration_s, 3600)`.
- Antworten tragen `Accept-Ranges: bytes` und `Cache-Control: private, max-age=<Restgültigkeit>`; die Oberfläche setzt `Referrer-Policy: no-referrer`. Das Protokoll speichert `/media/{id}` ohne Abfrageparameter.

**Value sourcing**

| Aktion | Wert | Quelle |
|---|---|---|
| Tokenprüfung | Clerk Nutzerkennung | Claim `sub` |
| Tokenprüfung | erlaubte Herkunft | `CLERK_AUTHORIZED_PARTIES` |
| Nutzer anlegen | Mail, Name | Claims `email`, `name` im Sitzungstoken |
| Nutzer anlegen | Rolle | `DEFAULT_USER_ROLE` |
| Rollenprüfung | Rolle | `app_user.role` über den 60 Sekunden Zwischenspeicher |
| Medienmetadaten | Dauer, Bildrate, Größe, Typ | `media_asset` (Teilspec Stack) |
| Medienadresse | Ablauf | `max(2 × media_asset.duration_s, 3600)` Sekunden ab jetzt |
| Medienabruf | Datei | `media_asset.storage_key` über `MEDIA_ROOT` |
| Einladungsziel | Adresse | `APP_URL/sign-up` |

**Key invariants**
- Berechtigungen entscheidet das Backend aus der eigenen Datenbank, nie die Oberfläche allein.
- Pro Clerk Nutzer genau ein `app_user` (Unique Constraint).
- Kein Medienzugriff ohne gültige Signatur; Signaturen erscheinen in keinem Log.

**Security model**: Registrierung nur auf Einladung (Clerk Einstellung „Restricted“). Rollen `admin` (alles, inklusive Adminbereich) und `analyst` (alles außer Adminbereich). Personenbezogene Daten: Mail und Name des Teams, verarbeitet in Clerk und Neon (EU Region). Jede Anfrage wird mit Nutzerkennung und `x-request-id` protokolliert.

**Configuration required**:
- Web: `CLERK_SECRET_KEY`, `NEXT_PUBLIC_CLERK_PUBLISHABLE_KEY` (vorhanden), `NEXT_PUBLIC_API_URL`, `API_URL`, `APP_URL`.
- Backend: `CLERK_ISSUER`, `CLERK_AUTHORIZED_PARTIES`, `CORS_ALLOWED_ORIGINS`, `DEFAULT_USER_ROLE`, `MEDIA_URL_SECRET`, optional `MEDIA_URL_SECRET_PREVIOUS`.
- Clerk Dashboard: Registrierung „Restricted“, Google aktiv, Passkeys aktiv (falls im Tarif), Sitzungstoken mit Claims `email` und `name`.

**Critical test scenarios**:
- Happy path: Einladung annehmen über `/sign-up`, mit Google anmelden, Startseite sehen, `/api/v1/me` liefert den Datensatz mit Mail, verifies **AC-1**, **AC-2**, **AC-3**, **AC-4**.
- Failure case: `/sign-up` ohne Ticket zeigt den Hinweis, kein Konto entsteht, verifies **AC-2**.
- Failure case: zwei gleichzeitige erste Aufrufe erzeugen genau einen Datensatz, verifies **AC-4**.
- Failure case: Token mit falschem `azp` oder abgelaufen liefert 401, verifies **AC-7**.
- Auth/permission: Nutzer mit Rolle `analyst` bekommt auf `/api/v1/admin/users` 403, verifies **AC-5**.
- Medien: ein 90 Minuten Video spielt bis zum Ende und lässt sich in Minute 80 anspringen; veränderte oder abgelaufene Adresse liefert 403; `Range: bytes=0-1` liefert 206, verifies **AC-8**.

## Build plan

1. Clerk einstellen: Registrierung nur auf Einladung, Google, Passkeys (Tarif prüfen), Claims `email` und `name`, Schlüssel in `web/.env.local` und `backend/.env.local`, satisfies **AC-2**, **AC-3**, **AC-4**
2. Oberfläche: Clerk Provider, `proxy.ts`, eigene `/sign-in`, `/sign-up` (Ticket), `/account` (Passkey, Abmelden), Fehlertexte, alles im Designsystem, satisfies **AC-1**, **AC-2**, **AC-3**, **AC-6**, **AC-9**
3. Backend: Tokenprüfung mit Schlüsselcache und Neuladen, CORS, satisfies **AC-1**, **AC-7**
4. Migration `app_user`, Anlegen beim ersten Aufruf mit Zwischenspeicher, `GET /api/v1/me`, satisfies **AC-4**
5. Rollenprüfung, `GET /api/v1/admin/users`, Adminbereich mit Nutzerliste in der Oberfläche, satisfies **AC-5**
6. Medien: `GET /api/v1/media/{id}`, signierte Adressen mit Schlüsselwechsel, `/media/{id}` mit `HEAD` und Teilabrufen, Logs ohne Abfrageparameter, satisfies **AC-8**

## Consequences

**Positive**: Kein eigener Passwortcode, Einladung und Passkeys kommen fertig; Rollen bleiben in unserer Hand; der erste Login hängt nicht an einem zusätzlichen Clerk Aufruf.
**Negative / tradeoffs**: Abhängigkeit von Clerk und spätere Kosten pro aktivem Nutzer; ein Clerk Ausfall sperrt die Anmeldung. Passkeys hängen am Tarif. Eine Medienadresse bleibt bis zu ihrem Ablauf nutzbar, auch wenn jemand sie weitergibt.
**Neutral**: Einladungen und Einstellungen im Adminbereich kommen mit Spec I; bis dahin über das Clerk Dashboard.

## Follow-up

- [ ] Prüfen, ob Passkeys im aktuellen Clerk Tarif enthalten sind; sonst AC-3 auf Google beschränken und vermerken.
- [ ] Standardrolle auf `analyst` umstellen, sobald ein Team entsteht.
