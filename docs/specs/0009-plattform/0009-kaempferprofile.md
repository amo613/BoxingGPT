# 0009c. Öffentliche Kämpferprofile

## Summary

Jeder Kämpfer mit mindestens einem Kampf bekommt eine öffentliche Profilseite auf Deutsch und Englisch: Bilanz, Rating, Statistiken mit Vergleich zur Gewichtsklasse, beste und schlechteste Runden mit kurzen Clips, kommende und letzte Kämpfe. Die Seiten werden auf dem Server gebaut und zwischengespeichert, haben Titel, Beschreibung, Vorschaubild und strukturierte Daten für Suchmaschinen und stehen in einer Sitemap. Quellen, Korrekturen und interne Hinweise erscheinen nie.

## Requirements

**User stories**:
- Als Fan will ich zu jedem Kämpfer eine Seite mit echten Leistungsdaten finden, auch über Google.
- Als Kämpfer will ich, dass mein Profil richtig und aktuell ist.

**Acceptance criteria**:
- **AC-1**: `/de/fighters/<slug>` und `/en/fighters/<slug>` zeigen für jeden nicht zusammengeführten Kämpfer mit mindestens einem Kampf: Name, Spitzname, Nationalität, Alter (nur wenn der Geburtszeitraum es eindeutig auf ein Jahr festlegt), Gewichtsklasse, Auslage, Größe, Reichweite, Bilanz getrennt nach Profi und Amateur, Rating je Ebene mit Spanne (Spec 0005a), Karrierewerte mit Perzentil und Gruppe, sobald es analysierte Kämpfe gibt (Spec 0005d, mit Hinweis bei wenigen Kämpfen), beste und schlechteste Runden mit Clip, kommende Kämpfe mit Siegwahrscheinlichkeit, letzte Kämpfe mit Ergebnis. Umstrittene Felder tragen den Hinweis „disputed“; Quellen, Vertrauensstufen, Korrekturen und interne Felder erscheinen nie.
- **AC-2**: `<slug>` ist der gefaltete Name (`fold_name()` aus dem Crate `domain`) plus die letzten 8 Zeichen der Kennung (bei einer Überschneidung 12); aufgelöst wird über diesen Teil der Kennung (Index auf dem Ende der Kennung), ein veralteter Namensteil leitet dauerhaft (301) auf den aktuellen um, ebenso ein zusammengeführter Kämpfer auf den bleibenden. Kämpfer ohne Kampf: 404 mit `noindex`.
- **AC-3**: Clips der besten und schlechtesten Runden: 15 s um den stärksten Moment der Runde (Knockdown, sonst der wuchtigste gelandete Schlag), 720p, aus der Arbeitskopie des Hauptvideos. `clip.render` wird eingereiht, wenn ein Lauf mit bestätigten Ecken aktuell wird (nie durch einen Seitenaufruf), mit `priority` minus 10; die Clips stehen in `analysis_run.artifacts`, deshalb entfernt das Löschen eines Videos (Spec 0002) sie mit, und `media.deleted` baut die betroffenen Profile neu. Ausgeliefert über signierte Adressen mit 7 Tagen Gültigkeit. Ohne Video gibt es keinen Clip, die Runde steht trotzdem da.
- **AC-4**: Suchmaschinen: Titel und Beschreibung je Sprache nach Vorlage, `canonical`, `hreflang` für beide Sprachen, Vorschaubild (1200 × 630, im Designsystem, mit Name, Bilanz, Rating) über `opengraph-image`, strukturierte Daten `Person` (Name, Nationalität, Sportart Boxen), Sitemap als Index mit Teilen zu höchstens 50.000 Adressen (Kämpfer und Events), `robots.txt` erlaubt öffentliche Seiten und sperrt `/app`, `/api`, `/camera`.
- **AC-5**: Die Seiten werden auf dem Server gebaut und eine Stunde zwischengespeichert (Eventseiten und Kalender 5 Minuten); bei Änderungen baut das Web sofort neu: ein Ergebnis oder neuer Kampf erneuert beide Kämpfer, das Event und den Kalender (Marken `fighter:<id>`, `event:<id>`, `upcoming`), eine Ratingrechnung nur Kämpfer, deren angezeigter Wert sich geändert hat. Scheitert der Aufruf, greift die zeitliche Erneuerung. Antwortzeit aus dem Zwischenspeicher höchstens 300 ms. Kämpfer, deren einzige Quelle `promoter` ist und die noch kein bestätigtes Konto haben, tragen `noindex` und fehlen in der Sitemap.
- **AC-6**: Öffentliche Daten kommen nur über `GET /api/v1/public/fighters/{id}`; jede öffentliche Antwort ist ein eigener Antworttyp ohne Durchreichen interner Typen, und ein Schnappschusstest hält die erlaubten Schlüssel fest (keine Quelle, Angabe, Vertrauensstufe außer `disputed`, Korrektur, Videoquelle oder interne Kennung außer der Kämpferkennung). Kämpfe tragen `adult_eligible` und den Altersstatus als Information (Spec 0003). Öffentliche Endpunkte sind je Adresse begrenzt (120 Abfragen je Minute) und dürfen zwischengespeichert werden.
- **AC-7**: Jugendkämpfer erscheinen wie alle anderen (Entscheidung vom 29.10.2026); ihre kommenden Kämpfe zeigen die Siegwahrscheinlichkeit, aber nie Märkte.

## Decision

**Chosen option**: Next.js baut die Seiten auf dem Server mit zeitlichem und sofortigem Neuaufbau, eine öffentliche API mit fester Feldliste, Clips als einmal erzeugte Dateien.

Kurze Begründung: Suchmaschinen brauchen fertiges HTML; der Zwischenspeicher hält zehntausende Profile billig. Eine eigene öffentliche API mit fester Liste macht „Quellen nur intern“ prüfbar, statt sich auf das Weglassen im Frontend zu verlassen. Zweitbeste Wahl wäre ein komplett vorab gebauter statischer Export gewesen; zu langsam für zehntausende Seiten bei jeder Änderung.

## Feature design

### API surface

| Endpoint | Method | Key inputs | Key outputs | Auth | Key errors |
|---|---|---|---|---|---|
| `/api/v1/public/fighters/{id}` | GET | `lang` | Felder nach AC-1, Clip Adressen | offen, begrenzt | 404, 301 (zusammengeführt) |
| `/api/v1/public/sitemap/fighters` | GET | `page` | Kennungen, Slugs, letzte Änderung | offen | |

Neuaufbau: Nach jeder Änderung an einem Kämpfer (Auflöser aus Spec 0002, Rating, Kennzahlen) ruft die API `revalidateTag('fighter:<id>')` im Web über `POST /api/revalidate` mit `REVALIDATE_SECRET` auf.

### Value sourcing

| Aktion | Wert | Quelle |
|---|---|---|
| Profil | Stammdaten, Bilanz | aufgelöste Felder von `fighter` (Spec 0002), `fighter.record` |
| Profil | Rating | `fighter_rating` je Ebene (Spec 0005a) |
| Profil | Karrierewerte, beste und schlechteste Runden | `GET /api/v1/fighters/{id}/profile` (Spec 0005d) |
| Profil | kommende Kämpfe, Wahrscheinlichkeit | `bout` mit Status angesetzt, `prediction` des angezeigten Modells (Spec 0005b) |
| Profil | „disputed“ | offener `conflict` am Feld (Spec 0002) |
| Clip | Moment | `knockdown`, sonst `strike` mit höchster Wucht der Runde (Spec 0004) |
| Vorschaubild | Werte | dieselbe öffentliche API |

### Key invariants

- Keine öffentliche Antwort enthält Quellen, Angaben oder Korrekturen.
- Jede Profiladresse hat genau eine kanonische Form.

### Security model

Öffentlich lesbar, begrenzt je Adresse; Clips nur über signierte Adressen.

### Configuration required

- `PUBLIC_SITE_URL` (für `metadataBase`, Sitemap, `canonical`)
- `REVALIDATE_SECRET`

### Critical test scenarios

- Profil eines analysierten Profis: alle Bereiche mit Clip, verifies **AC-1**, **AC-3**.
- Namensänderung: alter Slug leitet um; zusammengeführter Kämpfer leitet um, verifies **AC-2**.
- Schnappschuss der öffentlichen Antwort: nur erlaubte Schlüssel, verifies **AC-6**.
- Ein Ergebnis erneuert beide Kämpfer, das Event und den Kalender, verifies **AC-5**.
- Sitemap, `hreflang`, Vorschaubild und `Person` Daten vorhanden, verifies **AC-4**.
- Neues Ergebnis: Seite sofort neu gebaut, verifies **AC-5**.
- Jugendkämpfer: Profil wie alle, kein Markt, verifies **AC-7**.

## Build plan

Slice 8:
1. Öffentliche API mit fester Feldliste und Begrenzung, Slug und Umleitungen, satisfies **AC-2**, **AC-6**
2. Profilseite 12.22 in beiden Sprachen mit Zwischenspeicher und Neuaufbau, satisfies **AC-1**, **AC-5**, **AC-7**
3. `clip.render` und Clips der besten und schlechtesten Runden, satisfies **AC-3**
4. Metadaten, Vorschaubild, strukturierte Daten, Sitemap, `robots.txt`, satisfies **AC-4**
