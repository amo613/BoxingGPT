# 0005a. Rating und erste Prognose

## Summary

Jeder Kämpfer bekommt je Ebene (Amateur, Profi) und Geschlecht ein Rating als Zahl um 1500 mit Spanne, etwa „1712 ± 85“. Im Durchstich ist es ein Elo mit Margenfaktor nach dem Muster deines TikTok Projekts: Ein KO zählt mehr als ein knapper Punktsieg, und jedes neue Ergebnis ändert das Rating sofort. Daraus entsteht für jeden Kampf eine erste Siegwahrscheinlichkeit. In Slice 5 wird daraus ein Glicko 2 Rating, bei dem die Spanne echt gerechnet wird: Pausen und Klassenwechsel machen sie größer, und der Übergang vom Amateur zum Profi wird aus Daten gelernt.

## Requirements

**User stories**:
- Als Analyst will ich für jeden Kämpfer ein Rating mit Spanne und für jeden Kampf eine Siegwahrscheinlichkeit sehen.
- Als System will ich ein neues Ergebnis sofort einrechnen, ohne ein Modell neu zu trainieren.
- Als Analyst will ich, dass ein neuer Kämpfer sofort einen sinnvollen Startwert hat.

**Acceptance criteria**:
- **AC-1**: Jeder Kämpfer mit mindestens einem Kampf einer Ebene hat in `fighter_rating` für diese Ebene Wert, Spanne, Zahl der gezählten Kämpfe und Datum des letzten Kampfes; `rating_snapshot` enthält für jeden gezählten Kampf beider Kämpfer den Stand vorher und nachher. Gerechnet wird je Pool aus Ebene und Geschlecht; ist das Geschlecht unbekannt, gilt das des Gegners, sonst männlich. Die Ebene eines Kampfes gilt für beide Kämpfer.
- **AC-2**: Elo Version 1 (`elo_margin_v1`): Start 1500; erwartetes Ergebnis `E = 1 ÷ (1 + 10^((R_b minus R_a) ÷ 400))`; tatsächliches Ergebnis 1, 0,5 oder 0; Änderung `K × M × (tatsächlich minus E)` je Kämpfer mit `K` = 32 bei weniger als 10 Kämpfen (`n_eff`, siehe AC-3), sonst 20, und Margenfaktor `M` nach Methode (Tabelle unten, für beide Kämpfer gleich). Weil `K` je Kämpfer gilt, ist die Summe der Änderungen nicht immer null; das ist gewollt (neue Kämpfer bewegen sich schneller). Nicht gezählt werden `nc`, `wo`, `unknown` und Kämpfe ohne zweiten Kämpfer.
- **AC-3**: Ein Kämpfer ohne frühere gezählte Kämpfe, für den eine Bilanz (`record`) bekannt ist, startet mit `1500 + 100 × clip(log2((Siege plus 1) ÷ (Niederlagen plus 1)), minus 3, 3)`; ohne Bilanz mit 1500. Ein Profidebüt mit Amateurrating startet in Version 1 mit `1500 + 0,5 × (Amateurrating minus 1500)`, wobei das Amateurrating der Stand am Tag des Debüts ist. Die Bilanz für den Start ist `record_before` der Aufstellung des ersten gezählten Kampfes, sonst die `record` Angabe; `n_eff` ist das Maximum aus gezählten Kämpfen und den Kämpfen laut `record_before`.
- **AC-4**: Ein neues Ergebnis, das in der Reihenfolge (unten) nach dem letzten gezählten Kampf liegt, ändert beide Ratings innerhalb einer Minute (`rating.update`); ein neues oder geändertes Ergebnis, das davor liegt, oder eine Zusammenführung von Kämpfern reiht `rating.rebuild` ein (gebündelt: höchstens ein Lauf je 10 Minuten, `dedupe_key = rating.rebuild`). Die vollständige Neuberechnung ist eindeutig (gleiche Daten, gleiche Werte) und dauert für 500.000 Kämpfe höchstens 60 s; danach wird `prediction.recompute` für alle angesetzten Kämpfe der nächsten 60 Tage eingereiht.
- **AC-5**: Jeder Kampf hat eine Siegwahrscheinlichkeit (`GET /api/v1/bouts/{id}/prediction`): für angesetzte Kämpfe die gespeicherte aktuelle Prognose, für vergangene ohne gespeicherte Prognose eine aus den Ratings vor dem Kampf berechnete (gekennzeichnet `as_of_rating`). Version 1 (Modell `prefight_elo`, `distribution_kind = winner_only`): `P(rot) = (1 minus p_unentschieden) × E`, `P(blau) = (1 minus p_unentschieden) × (1 minus E)`, `p_unentschieden` je Ebene aus der Häufigkeit im Zeitraum vor dem ersten Prüffenster.
- **AC-6**: Im Rückblick auf die letzten 12 Monate (Prüfstand) ist der Log Loss des Siegmarkts (drei Ausgänge) kleiner als der des Zufallsmodells (Rot und Blau gleich, Unentschieden nach Grundrate, etwa 0,69 bis 0,72) und kleiner als der des Bilanzmodells (Prüfstand).
- **AC-7**: Die Spanne in Version 1 ist `min(350, max(40, 350 ÷ Wurzel(1 + n_eff) + 5 × Monate seit dem letzten Kampf))` und als grob gekennzeichnet (`span_kind = rough`).
- **AC-8**: Glicko 2 Version 2 (`glicko2_v2`, Slice 5) nach Glickman (Skala 173,7178, Schritte 1 bis 8): Wert, Abweichung (RD) und Schwankung je Kämpfer und Pool, Start RD 350, Schwankung 0,06, τ 0,5. Ratingperiode ist der Kalendermonat; jeder Kampf ist eine eigene Periode in der Reihenfolge unten, beide Kämpfer mit ihren Werten vor dem Kampf; für jeden Monat ohne Kampf wächst φ² um σ² (höchstens RD 350). Ein Wechsel um mindestens zwei Gewichtsklassen erhöht die RD um 50 (höchstens 350); die Klasse eines Kampfes mit Vertragsgewicht ist die kleinste Klasse, deren Grenze das Gewicht einschließt. Siegwahrscheinlichkeit: `E = 1 ÷ (1 + exp(minus g(Wurzel(φ_a² + φ_b²)) × (μ_a minus μ_b)))`. Die angezeigte Spanne ist 1,96 × RD (`span_kind = glicko`).
- **AC-9**: Der Übergang Amateur zu Profi in Version 2: Startwert = `a + b × Amateurwert am Tag des Debüts` mit Start RD 250 und festen Werten `a = 750`, `b = 0,5` in `prognosis.toml`. Ein getrennter Schritt in der ML Werkbank schätzt `a` und `b` neu (Regression der Profiwerte nach 5 Kämpfen auf den Amateurwert am Debüt, nur Debüts vor einem Stichtag, mindestens 100 Kämpfer); neue Werte gelten erst mit einer neuen Konstantenversion und Neuberechnung.
- **AC-10**: Im selben Rückblick wie AC-6 hat Version 2 einen kleineren Log Loss als Version 1; erst dann wird sie die angezeigte Version.

## Decision

**Chosen option**: Elo mit Margenfaktor und grober Spanne im Durchstich, danach Glicko 2 mit Margen über ein abgestuftes Ergebnis; Ratings als abgeleitete Tabellen, die sich jederzeit eindeutig aus den Kämpfen neu berechnen lassen.

Kurze Begründung: Elo liefert im Durchstich sofort brauchbare Zahlen mit wenigen Zeilen Code und folgt deinem Muster. Glicko 2 bringt die Unsicherheit, die Boxen braucht (lange Pausen, wenige Kämpfe, Klassenwechsel), und bleibt rechnerisch einfach. Zweitbeste Wahl wäre ein Bayes Modell über alle Kämpfe zugleich gewesen (etwa TrueSkill Through Time); genauer bei alten Daten, aber deutlich aufwendiger und nicht sofort nach jedem Ergebnis rechenbar.

## Feature design

### Margenfaktor und abgestuftes Ergebnis

| Methode | `M` (Elo Version 1) | Ergebnis für den Sieger (Glicko 2 Version 2) |
|---|---|---|
| `ko`, `tko`, `rtd`, `rsc`, `rsci` | 1,5 | 1,0 |
| `ud` | 1,25 | 0,90 |
| `pts` | 1,15 | 0,85 |
| `md`, `sd` | 1,0 | 0,75 |
| `td` | 1,0 | 0,70 |
| `dq` | 1,0 | 0,60 |
| Unentschieden (jede Art) | 1,0 | 0,5 für beide |
| `nc`, `wo`, `unknown` | nicht gezählt | nicht gezählt |

Der Verlierer bekommt in Version 2 eins minus den Wert des Siegers. Die Werte stehen in `prognosis.toml` und werden auf einem Zeitraum vor dem ersten Prüffenster eingestellt (Prüfstand); der Einstellzeitraum steht im Bericht.

### Reihenfolge

Reihenfolge: `bout.date`, dann `event.start_at` (leer zuletzt), dann `card_order` aufsteigend (kleiner heißt früher am Abend, leer zuletzt), dann `bout.id`. Hat ein Kämpfer mehrere Kämpfe am selben Tag (Turnier), werden sie in dieser Reihenfolge nacheinander gezählt. Zusammengeführte Kämpfer (Spec 0002) zählen als ein Kämpfer; gespeicherte Prognosen behalten ihre Kämpferkennung, die API folgt `merged_into`.

### Neuberechnung

`rating.rebuild` liest alle zählbaren Kämpfe in Reihenfolge, rechnet im Speicher und schreibt `rating_snapshot` und `fighter_rating` einer Version in einer Transaktion neu (alte Zeilen dieser Version werden ersetzt). `rating.update` rechnet nur Kämpfe nach dem letzten gezählten Kampf. Beide sperren dieselbe Sperre je Version, damit sie nie gleichzeitig laufen.

### Datenmodell (Tabellen dieses Teilspecs)

`rating_snapshot`
| Feld | Typ | Pflicht | Hinweis |
|---|---|---|---|
| `rating_version` | int | ja | 1 Elo, 2 Glicko 2 |
| `fighter_id`, `bout_id` | uuid | ja | |
| `level` | text | ja | `pro`, `amateur` |
| `as_of` | timestamptz | ja | Kampfbeginn nach der gemeinsamen Regel |
| `rating_before`, `rating_after` | float8 | ja | |
| `rd_before`, `rd_after` | float8 | ja | in Version 1 die grobe Spanne geteilt durch 1,96 |
| `volatility_after` | float8 | nein | nur Version 2 |

Primärschlüssel (`rating_version`, `fighter_id`, `bout_id`). Index (`rating_version`, `bout_id`).

`fighter_rating`: `rating_version`, `fighter_id`, `level`, `rating`, `rd`, `volatility`, `span`, `span_kind` (`rough`, `glicko`), `bouts_counted`, `last_bout_date`, `updated_at`; Primärschlüssel (`rating_version`, `fighter_id`, `level`). Welche Version angezeigt wird, steht in `prognosis.toml` (`display_rating_version`).

### API surface

| Endpoint | Method | Key inputs | Key outputs | Auth | Key errors |
|---|---|---|---|---|---|
| `/api/v1/fighters/{id}/ratings` | GET | `level` (optional), `version` (optional) | aktueller Wert, Spanne, `span_kind` je Ebene; Verlauf je Kampf | angemeldet | 404 |
| `/api/v1/fighters` (Spec 0002) | GET | zusätzlich `sort=rating`, `level` | Liste mit Rating und Spanne | angemeldet | 422 (`sort=rating` ohne `level`) |
| `/api/v1/bouts/{id}/prediction` | GET | | `p_red`, `p_draw`, `p_blue`, Herkunft (`stored` oder `as_of_rating`), Modell und Version, Zeitpunkt; ab Slice 5 alle Märkte (Teilspec Prognose) | angemeldet | 404, 409 (Kampf ohne zwei Kämpfer) |

### Value sourcing

| Aktion | Wert | Quelle |
|---|---|---|
| Rating | Pool | `ruleset.level` des Kampfes und `fighter.sex` (unbekannt: Geschlecht des Gegners, sonst männlich) |
| Rating | Ergebnis, Methode | aufgelöstes `bout_result` mit `winner_fighter_id` (Spec 0002) |
| Rating | Startwert | `record_before` der Aufstellung des ersten Kampfes, sonst `record` Angabe, sonst 1500; Amateurwert am Tag des Profidebüts |
| Rating | `n_eff` | Maximum aus gezählten Kämpfen und Kämpfen laut `record_before` |
| Rating | Reihenfolge | `bout.date`, `event.start_at`, `card_order`, `bout.id` |
| Rating | Monate Pause | Abstand zum letzten gezählten Kampf derselben Ebene |
| Rating | Klassenwechsel | `weight_class_id` des Kampfes gegen den letzten Kampf |
| Prognose Version 1 | `p_unentschieden` | Anteil der Unentschieden je Ebene im Trainingszeitraum, in `prognosis.toml` |
| Prognose | Ratings vor dem Kampf | `rating_snapshot.rating_before` oder, bei angesetzten Kämpfen, `fighter_rating` |

### Key invariants
- Ratings sind vollständig aus den Kämpfen ableitbar; zwei Neuberechnungen auf denselben Daten ergeben dieselben Werte.
- Ein Kampf beeinflusst nur Ratings mit späterem Stand.
- Angezeigt wird genau eine Version.

### Security model
Lesen für angemeldete Nutzer; Neuberechnung nur über Aufträge und Befehle.

### Critical test scenarios
- Elo: KO Sieg eines Außenseiters ändert beide Werte stärker als ein geteilter Punktsieg, verifies **AC-2**.
- Start: Kämpfer mit Bilanz 12 zu 2 startet über 1500, ohne Bilanz bei 1500; Profidebüt übernimmt die Hälfte des Amateurabstands, verifies **AC-3**.
- Sofort: neues Ergebnis eintragen, Rating innerhalb einer Minute geändert; Ergebnis von vor einem Jahr ändern löst Neuberechnung aus, verifies **AC-4**.
- Eindeutig: zweimal neu berechnen ergibt dieselben Werte, verifies **AC-4**.
- Jeder Kampf: vergangener Kampf ohne gespeicherte Prognose zeigt `as_of_rating`, verifies **AC-5**.
- Rückblick: Log Loss unter Zufall und Bilanz, verifies **AC-6**.
- Glicko: drei Jahre Pause vergrößern die Spanne; Klassenwechsel um zwei Stufen ebenso, verifies **AC-8**.
- Übergang: Regression aus mindestens 100 Kämpfern, sonst Standardwerte, verifies **AC-9**.
- Vergleich: Version 2 schlägt Version 1 im Rückblick, sonst bleibt Version 1 angezeigt, verifies **AC-10**.

## Build plan

Slice 1:
1. Migration `rating_snapshot`, `fighter_rating`; `prognosis.toml`; Crate `prognosis` mit Elo Version 1, Reihenfolge, Startwerten und grober Spanne, satisfies **AC-1**, **AC-2**, **AC-3**, **AC-7**
2. Aufträge `rating.update` und `rating.rebuild` mit Auslösern und Sperre; Befehl `api prognosis rating-rebuild`, satisfies **AC-4**
3. Migration `prediction` (Teilspec Prognose), Siegwahrscheinlichkeit Version 1 (`prefight_elo`) mit `prediction.recompute` für angesetzte Kämpfe, Endpunkte für Ratings und Prognose, Sortierung nach Rating; Anzeige in 12.2, 12.4, 12.5, 12.6, satisfies **AC-5**
4. Rückblick der Version 1 im Prüfstand (Grundumfang), satisfies **AC-6**

Slice 5:
5. Glicko 2 Version 2 mit Pause, Klassenwechsel und abgestuftem Ergebnis, satisfies **AC-8**
6. Gelernter Übergang Amateur zu Profi, satisfies **AC-9**
7. Vergleich im Prüfstand und Umschalten der angezeigten Version, satisfies **AC-10**
