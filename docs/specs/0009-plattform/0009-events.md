# 0009d. Events, kommende Kämpfe und Live now

## Summary

Bestätigte Veranstalter legen Events mit Kampfkarte an. Jeden Kämpfer suchen sie in unserer Datenbank oder legen ihn neu an, und jeder Kämpfer bekommt eine Teilnahmeanfrage: im Konto, wenn er eins hat, sonst per Einladungsmail. Sagt er zu, ist seine Teilnahme bestätigt, und ohne bisheriges Konto gehört ihm damit auch sein Profil. Kämpfer können eigene Ansetzungen melden. Alles läuft als Angabe mit Vertrauensstufe; Widersprüche landen in der bestehenden Prüfliste. Öffentlich gibt es Eventseiten, einen Kalender der kommenden Kämpfe und „Live now“.

## Requirements

**User stories**:
- Als Veranstalter will ich ein Event mit Karte in wenigen Minuten anlegen und meine Kämpfer einladen.
- Als Kämpfer will ich bestätigen, dass ich antrete, und eigene Kämpfe melden.
- Als Fan will ich sehen, was ansteht und was gerade live läuft.

**Acceptance criteria**:
- **AC-1**: Ein Veranstalter (bestätigt für Organisation O, Teilspec Konten) legt mit `POST /api/v1/promoter/events` ein Event an (Name, Datum, Beginn, Halle, Stadt, Land, Art des Events); es entsteht ein `event` mit Angaben der Quelle `promoter` (Stufe `promoter_confirmed`, `submitted_by`) und O als Veranstalter.
- **AC-2**: Kampfkarte: Je Kampf sucht der Veranstalter beide Kämpfer (`GET /api/v1/promoter/fighter-search?q=`, Trigrammsuche aus Spec 0002, Treffer mit Bilanz, Nationalität, Alter und letztem Kampf zur Unterscheidung) oder legt einen neuen Kämpfer an (Name, Nationalität, Geschlecht, Geburtsjahr optional, Ebene; Angaben der Quelle `promoter`). Gleicht der gefaltete Name (`fold_name()` aus dem Crate `domain`) samt Nationalität (und Geburtsjahr, wenn angegeben) einem bestehenden Kämpfer, antwortet die API mit 409 `possible_duplicate` und den Treffern; erst mit `confirm_new = true` wird neu angelegt, und der Abgleich aus Spec 0003 prüft weiter. Dazu Gewichtsklasse oder Vertragsgewicht, Runden, Regelwerk, Position auf der Karte, Titel. Das Regelwerk aus einer Angabe des Veranstalters allein macht niemanden `adult_verified`; die Abkürzung über `pro` oder `elite` (Spec 0003) gilt erst mit einer Angabe ab `public_source_verified` oder nach Prüfung durch einen Admin.
- **AC-3**: Für jeden Kämpfer der Karte entsteht eine Teilnahmeanfrage; der Veranstalter bekommt immer den Link `/<sprache>/invite/<token>` zum Weitergeben. Hat der Kämpfer ein bestätigtes Konto, erscheint die Anfrage dort (12.26), ohne Token. Sonst kann der Veranstalter eine Mailadresse angeben; Clerk verschickt dann eine Einladung mit dem Link (falls es die Adresse schon gibt oder der Versand scheitert, bleibt der Link der Weg). Annehmen verlangt Anmeldung und, ohne bestätigtes Konto für diesen Kämpfer, den Token; die Mailadresse wird nicht verglichen. Ist der Kämpfer von einem anderen Konto beansprucht: 403; hat das Konto schon einen anderen Kämpfer: 409 `other_fighter_claimed`. Annehmen setzt `accepted`; ohne bestätigtes Konto für den Kämpfer entsteht ein Anspruch `promoter_invite`, automatisch bestätigt nur nach Teilspec Konten AC-5. Danach sieht das Konto auch die übrigen Anfragen für diesen Kämpfer. Ablehnen setzt `declined`; abgelehnte oder abgelaufene Anfragen (30 Tage oder Kampftag, Auftrag `participation.expire`) setzen den Kampf über eine Angabe der Quelle `promoter` auf abgesagt und zeigen das dem Veranstalter.
- **AC-4**: Ein Kämpfer kann eine eigene Ansetzung melden (Gegner aus der Suche oder neu, Datum, Event falls bekannt); sie erscheint als kommender Kampf mit Angaben der Quelle `fighter`. Angaben höherer Stufe (Veranstalter, Verbände, Abrufe aus Spec 0003) gewinnen; Widersprüche gleicher Stufe kommen in die Prüfliste.
- **AC-5**: Veranstalter ändern nur Events ihrer Organisation (sonst 403) und melden Ergebnisse über `POST /api/v1/promoter/bouts/{id}/result` (Quelle `promoter`); amtliche Quellen (Stufe `official`) gewinnen bei Widerspruch.
- **AC-6**: Eventseite `/<sprache>/events/<slug>` (12.23): Name, Datum, Ort, Veranstalter, Karte mit Hauptkampf oben, beide Namen, Gewichtsklasse, Siegwahrscheinlichkeit vor dem Kampf, Status je Kampf (`upcoming`, `live`, `result`, `cancelled`), Hinweis „unconfirmed“, solange eine Teilnahmeanfrage offen ist; bei live Sprung zu Live now. Metadaten und `SportsEvent` Daten wie bei den Profilen. Slug: gefalteter Name, sonst Datum und Stadt, plus die letzten 8 Zeichen der Kennung.
- **AC-7**: Kalender `/<sprache>/upcoming` (12.24): Kämpfe der nächsten 90 Tage nach Datum gruppiert, Filter Profi oder Amateur, Land, Gewichtsklasse, seitenweise.
- **AC-8**: Live now `/<sprache>/live` (12.32): alle laufenden Livekämpfe (Sitzung `live` mit laufendem Kampf, Spec 0008) von heutigen, nicht abgesagten Events außer der Art `sparring_session`, getrennt nach Profi und Amateur. Oben groß der wichtigste (Profi vor Amateur, dann Titelkampf, dann die Position auf der Karte) mit Runde und Zeit, Siegwahrscheinlichkeit mit Kurve (Spec 0007, live) und Kennzahlen der laufenden Runde; darunter „Later today“ (heute angesetzt) und „Just finished“ (in den letzten 2 Stunden beendet). Die Seite fragt `GET /api/v1/public/live` alle 5 s ab (zwischengespeichert für 2 s). Jugendkämpfe erscheinen mit Hinweis ohne Märkte.

## Decision

**Chosen option**: Eingaben von Veranstaltern und Kämpfern als Angaben im bestehenden Feldregister, Teilnahmeanfragen mit Einladung über Clerk, öffentliche Seiten über die öffentliche API wie bei den Profilen, Live now per kurzer Abfrage.

Kurze Begründung: Das Feldregister aus Spec 0002 kann schon Vertrauensstufen, Widersprüche und die Prüfliste; ein zweiter Weg für Nutzereingaben würde das doppeln. Clerk verschickt Einladungen selbst, deshalb braucht es keinen eigenen Maildienst. Abfragen alle 5 s sind für eine öffentliche Seite billiger und robuster als offene Verbindungen für jeden Besucher. Zweitbeste Wahl wären eigene Tabellen für Veranstaltereingaben gewesen; schneller gebaut, aber ohne Abgleich mit öffentlichen Quellen.

## Feature design

### Datenmodell

`bout_participation_request`: `id`, `bout_id`, `fighter_id`, `organization_id`, `email` (optional), `status` (`sent`, `accepted`, `declined`, `expired`), `responded_by`, `responded_at`, `created_by`, `created_at`; eindeutig (`bout_id`, `fighter_id`) für nicht abgelaufene Zeilen. Die Bestätigung der Teilnahme ist dieser Status (keine eigene Angabe zur Aufstellung). Token des Links: `HMAC(INVITE_TOKEN_SECRET, id)`, nicht gespeichert. Auftrag `participation.expire` täglich.

`claim.submitted_by` (Spec 0002): Konto, das die Angabe eingetragen hat.

### API surface

| Endpoint | Method | Key inputs | Key outputs | Auth | Key errors |
|---|---|---|---|---|---|
| `/api/v1/promoter/events` | POST | Eventdaten, `organization_id` | Event | Veranstalter von O | 403, 422 |
| `/api/v1/promoter/events/{id}` | PATCH | Felder | Event | Veranstalter von O | 403, 404 |
| `/api/v1/promoter/events/{id}/bouts` | POST | Kämpfer (Kennung oder neu, `confirm_new`), Klasse, Runden, Regelwerk, Position, Titel, Mail je Kämpfer | Kampf, Anfragen mit Link | Veranstalter von O | 403, 409 `possible_duplicate`, 422 |
| `/api/v1/promoter/bouts/{id}/result` | POST | Sieger, Methode, Runde, Zeit | Angabe | Veranstalter von O | 403, 422 |
| `/api/v1/promoter/fighter-search` | GET | `q` | Treffer | Veranstalter | |
| `/api/v1/me/participation-requests` | GET | | offene Anfragen | Kämpfer | |
| `/api/v1/participation-requests/{id}/respond` | POST | `accept` (bool), `token` (ohne bestätigtes Konto für den Kämpfer) | Anfrage | angemeldet | 403, 404, 409 (abgelaufen, `other_fighter_claimed`) |
| `/api/v1/me/fighter/bouts` | POST | Gegner, Datum, Event | Kampf | Kämpfer | 422 |
| `/api/v1/public/events/{id}` | GET | `lang` | Event mit Karte | offen | 404 |
| `/api/v1/public/upcoming` | GET | Filter, `cursor`, `limit` | Kämpfe | offen | |
| `/api/v1/public/live` | GET | | laufende Kämpfe, später heute, gerade beendet | offen | |

### Value sourcing

| Aktion | Wert | Quelle |
|---|---|---|
| Event, Karte | Felder | Angaben der Quelle `promoter` (Spec 0002), aufgelöst |
| Einladung | Versand | Clerk Einladung mit `redirect_url` auf `/invite/<token>` und der Kennung der Anfrage in den Metadaten |
| Teilnahme | Bestätigung | `bout_participation_request.status` |
| Profilanspruch | Bestätigung | `account_claim` mit `promoter_invite`, automatisch nur bei selbst angelegtem Kämpfer ohne bestätigtes Konto (Teilspec Konten AC-5) |
| Eventseite | Wahrscheinlichkeit | `prediction` des angezeigten Modells (Spec 0005b) |
| Live now | Livewerte | neuester `inplay_tick` (`mode = live`, Spec 0007), Kennzahlen der Runde (Spec 0002c) |
| Live now | Reihenfolge | Ebene, `bout_title`, `bout.card_order` |

### Key invariants

- Ein Veranstalter ändert nur Events seiner Organisation.
- Eine Teilnahmebestätigung ersetzt nie eine Angabe höherer Stufe.

### Security model

Schreiben nur mit bestätigtem Anspruch; Einladungen nur an Adressen, die der Veranstalter angibt, Token berechnet und an die Anfrage gebunden; öffentliche Endpunkte begrenzt wie bei den Profilen.

### Configuration required

- `INVITE_TOKEN_SECRET`
- Clerk: Einladungen erlaubt bei öffentlicher Registrierung

### Critical test scenarios

- Veranstalter legt Event mit drei Kämpfen an, einer davon neu: Event, Karte, neuer Kämpfer, Anfragen, verifies **AC-1**, **AC-2**, **AC-3**.
- Kämpfer, den der Veranstalter neu angelegt hat, nimmt per Link an: Teilnahme bestätigt, Profil gehört ihm; bei einem bestehenden Kämpfer bleibt der Anspruch `pending`, verifies **AC-3**.
- Neuer Kämpfer mit gleichem Namen und Land wie ein bestehender: 409 `possible_duplicate`, verifies **AC-2**.
- Ablehnung: Kampf abgesagt, Hinweis an den Veranstalter, verifies **AC-3**.
- Kämpfer schon von anderem Konto beansprucht: Anfrage nur dort, verifies **AC-3**.
- Eigene Ansetzung widerspricht einer Verbandsangabe: Verband gewinnt, verifies **AC-4**.
- Fremder Veranstalter ändert Event: 403, verifies **AC-5**.
- Live now mit einem Profi und zwei Amateurkämpfen: richtige Reihenfolge, Werte alle 5 s, verifies **AC-8**.

## Build plan

Slice 8:
1. Events und Karten für Veranstalter mit Suche und neuen Kämpfern, `claim.submitted_by`, satisfies **AC-1**, **AC-2**, **AC-5**
2. Migration `bout_participation_request`, Anfragen, Clerk Einladung, Annehmen mit Profilanspruch, Ablauf, satisfies **AC-3**
3. Eigene Ansetzungen der Kämpfer, satisfies **AC-4**
4. Eventseite, Kalender, Live now mit öffentlicher API, satisfies **AC-6**, **AC-7**, **AC-8**
