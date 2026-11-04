# 0007a. Kampfverlauf Prognose

## Summary

Während eines Kampfes rechnet BoxingGPT bei jedem Ereignis und jede Sekunde neu, wie der Kampf ausgeht. Startpunkt ist die letzte Prognose vor dem Kampf; dazu kommen zwei Teile: der Punkteteil (wie die verdeckten Punktzettel gerade stehen und wohl enden) und der Abbruchteil (wie wahrscheinlich ein KO oder Abbruch jetzt ist, abhängig von Knockdowns, Schaden und Ermüdung). Zuerst läuft das als Wiedergabe aufgezeichneter Kämpfe; dieselbe Rechnung läuft später live (Teilspec Live und Sperren).

## Requirements

**User stories**:
- Als Analyst will ich für einen aufgezeichneten Kampf sehen, wie sich die Siegchance über die Zeit bewegt, synchron zum Video, mit Sperren und Ereignissen.
- Als Wettpartner (später) will ich zu jedem Zeitpunkt Wahrscheinlichkeiten für alle Märkte, die zueinander passen.
- Als Entwickler will ich nachweisen, dass die Rechnung nichts aus der Zukunft nutzt.

**Acceptance criteria**:
- **AC-1**: `prognosis::inplay::price` berechnet aus der letzten Prognose vor dem Kampf, dem Regelwerk, den gültigen Ereignissen mit Zusagezeit bis jetzt, den Signalen, offiziellen Rundenpunkten (nur live bei offener Wertung, siehe Rechnung) und der Zeit eine gemeinsame Verteilung über die restlichen Ausgänge in derselben Form wie Spec 0005b (Abbruch durch Rot oder Blau je verbleibender Runde, Punktsieg Rot, Punktsieg Blau, Unentschieden), Summe 1 (Abweichung höchstens 1e-9), und daraus dieselben Märkte wie Spec 0005b AC-2 plus `round_winner` der laufenden Runde (Mehrheit der Richter: Rot, Unentschieden nur bei Profis, Blau).
- **AC-2**: Der Zustand wird bei jeder Rechnung vollständig neu aus den gültigen Ereignissen gebildet (keine fortgeschriebenen Zwischenstände); gleiche Eingaben ergeben mit derselben Programmdatei auf derselben Architektur bitgleiche Ausgaben, sonst gleiche bis 1e-9.
- **AC-3**: Vor dem Beginn von Runde 1 und in jedem Zustand ohne Beobachtung entspricht die Verteilung dem Prior mit Abweichung höchstens 1e-9. Prior ist live die letzte Prognose vor dem Kampf (`is_closing`, angezeigtes Modell); fehlt sie, sind alle Märkte mit `no_data` gesperrt. In Wiedergabe und Prüfstand ist es die gespeicherte `is_closing` Prognose, sonst eine Prognose wie im Prüfstand von Spec 0005e (Merkmale mit Stand zum Kampfbeginn, neueste Modellversion mit `calibrated_until` vor dem Kampftag), gespeichert in `state.prior`; gibt es keine solche Version, antwortet die Wiedergabe mit 409 `no_prior`.
- **AC-4**: Neu gerechnet wird bei jedem zugesagten Ereignis, bei Beginn und Ende jedes Signals, bei jeder Korrektur und jede Sekunde Videozeit. Gespeichert wird ein Tick, wenn sich ein Markt um mindestens 0,001 oder ein Marktstatus ändert, und immer bei `knockdown`, `round_start`, `round_end` und `bout_end`.
- **AC-5**: Wiedergabe: `POST /api/v1/analysis-runs/{id}/inplay-replay` oder `api prognosis replay <run_id>` reiht `inplay.replay` ein; der Auftrag spielt die Ereignisse des Laufs in `seq` Reihenfolge zu ihrer Zusagezeit (`t_video_s` plus `L`, Spec 0004) und die Signale aus dem Ergebnis der Stufe `signals` ab, rechnet nach AC-4 und schreibt Ticks und Sperren mit `mode = replay`. Eine neue Wiedergabe desselben Laufs mit derselben Modellversion ersetzt die alte in einer Transaktion. Ein Kampf über 12 Runden ist in höchstens 5 s wiedergegeben. Ohne bestätigte Ecken: 409 `corners_unconfirmed`; fehlt das Ergebnis der Stufe `signals` (aufgeräumt), 409 `signals_missing`, und ein neuer Lauf ab `signals` (Spec 0004) erzeugt es wieder.
- **AC-6**: Sperren in der Wiedergabe folgen denselben Regeln wie live (Teilspec Live und Sperren), außer Sperren wegen ausbleibender Bilder.
- **AC-7**: Eine Rechnung (`price` auf schon geladenen Ereignissen: Zustand, Verteilung, Märkte) dauert auf dem Rechner des Liveworkers (jetzt der M5 Pro) im 99. Perzentil höchstens 1 ms, gemessen bei der Wiedergabe eines Kampfes über 12 Runden mit mindestens 1.500 Ereignissen; Lesen und Schreiben eines Ticks zusammen höchstens 20 ms im 99. Perzentil.
- **AC-8**: Keine Information aus der Zukunft: (a) jeder Tick nutzt nur Ereignisse und Signale, deren Zusagezeit höchstens die Tickzeit ist (Test über alle Ticks einer Wiedergabe); (b) die Wiedergabe einer bei Zeit `c` abgeschnittenen Aufnahme ergibt für alle Ticks bis `c` minus der größten Zusagezeit (25 s, Spec 0004) dieselben Werte wie die volle Aufnahme. Jeder Tick speichert in `state.max_commit_t` die späteste Zusagezeit, die er genutzt hat; offizielle Rundenpunkte gehen nur live ein (Rechnung).
- **AC-9**: Ansicht 12.17 zeigt die Kurve (Sieg Rot, Unentschieden, Sieg Blau über die Videozeit), Sperren als Band mit Grund, Knockdowns, Rundenbeginn und Rundenende als Marken; der Abspielkopf des Videos steuert die Kurve. Solange `inplay` keinen bestandenen Bericht im Prüfstand hat, steht dort `unvalidated`; ebenso bei Amateurkämpfen, solange die Rundenwertung der Amateure `unvalidated` ist (Spec 0005c).
- **AC-10**: Der Prüfstand (Spec 0005e) bewertet `inplay` auf Wiedergaben analysierter Kämpfe mit bestätigten Ecken im Prüfzeitraum, mit Zuständen zu jedem Rundenbeginn und alle 30 s, in den Gruppen Beginn Runde 1, Runden 1 bis 3, Runden 4 bis 6, ab Runde 7 und nach einem Knockdown. Die Gruppen dienen nur dem Bericht. Zielwerte: Kalibrierfehler des Siegmarkts höchstens 0,03 je Gruppe (ab 200 Kämpfen, sonst `insufficient`); Log Loss des Siegmarkts ab Runde 2 in jeder Gruppe kleiner als der des Priors allein, das heißt die obere Grenze des 95 % Intervalls der Differenz (Bootstrap über Kämpfe) liegt unter 0. Getestet wird nur nach dem spätesten `train_until` von `inplay`, Prognose vor dem Kampf und Rundenwertung.
- **AC-11**: `uv run train --model inplay --until <datum>` schätzt die Parameter (Tabelle unten) auf analysierten Kämpfen mit bestätigten Ecken und exportiert sie als `logistic_json` mit `train_until` und `calibrated_until`. Bis dahin gelten die Startwerte `inplay` Version 0 aus `prognosis.toml`.
- **AC-12**: Für Kämpfe mit `adult_eligible = false` wird die Kurve gerechnet, aber jeder Markt hat den Status `not_offered`.

## Decision

**Chosen option**: Strukturmodell auf der Prognose vor dem Kampf: Abbruchrate je Sekunde aus den Rundenwerten der Prognose mal einem Faktor aus Knockdowns, Schaden und Ermüdung; Punkte über die Rundenwertung aus Spec 0005c mit gemeinsamem Rundenrauschen und Richterrauschen, geschlossen ausgewertet; wenige gelernte Parameter.

Kurze Begründung: Die Prognose vor dem Kampf kennt schon die Stärke beider Kämpfer und die Abbruchchance je Runde; während des Kampfes muss nur noch verschoben werden, was das Geschehen verrät. Wenige Parameter lassen sich auf den anfangs wenigen analysierten Kämpfen schätzen, und Startwerte funktionieren schon vorher. Eine geschlossene Rechnung statt Simulation hält jede Rechnung unter 1 ms und eindeutig. Zweitbeste Wahl wäre ein direkt gelerntes Modell für die Siegchance je Zeitpunkt gewesen; es braucht tausende analysierte Kämpfe und liefert keine zueinander passenden Märkte für Methode und Runde.

## Feature design

### Rechnung

Alle Zeiten sind Videozeit. **Merkmalszeit** `T_m` ist die Tickzeit minus 2,5 s (Zusagezeit der Schläge); Schaden, Ermüdung, `z_obs` und der vergangene Anteil der Runde werden zur Merkmalszeit gebildet, damit sie zueinander passen. Der Uhrtakt liegt in beiden Arten auf vollen Sekunden der Videozeit (`k` mal 1 s).

**Prior** (einmal je Kampf): aus der Prognose vor dem Kampf die Rundenwerte `h_r = (h_r^none, h_r^red, h_r^blue)` für r = 1 … `R`, die Entscheidungswerte `(d_red, d_draw, d_blue)` (bedingt auf „über die Distanz“, wie in Spec 0005b) und die Anteile der Methoden. Dazu die Rundenstärke `q`: der Logit für „Rot gewinnt die Runde beim einzelnen Richter“, bei dem die Punkterechnung unten über `R` Runden im neutralen Zustand (keine Beobachtung) das Verhältnis `d_red` zu `d_blue` ergibt (Bisektion, 40 Schritte).

**Abbruchteil** (Rate je Sekunde, dass X den Kampf gegen Y beendet):
- Grundrate in Runde r: `λ0_X(r) = minus ln(h_r^none) × h_r^X / (h_r^red + h_r^blue) / Rundenlänge`; bei `h_r^none = 1` ist sie 0, `h_r^none` wird unten bei 1e-6 begrenzt. Ohne Beobachtung ergibt das über eine volle Runde genau `h_r^X`.
- Faktor laufende Runde: `m_X = exp(a × KD_Y + e × SC_Y + b × D_Y + c × F_Y)` mit `KD_Y` erlittenen Knockdowns von Y in diesem Kampf, `SC_Y` Anzählungen (Amateure), `D_Y` Schaden (Summe von `p_landed` mal Wucht der Power Schläge von X zum Kopf von Y in den letzten 60 s Kampfzeit, Pausen nicht mitgezählt, je Minute), `F_Y` Ermüdung (Schläge je Minute von Y in der laufenden Runde geteilt durch seinen Mittelwert der ersten zwei Runden, minus 1, auf minus 1 bis 1 begrenzt; vor Runde 3 gleich 0).
- Runde r nach der laufenden Runde `r_now`: `exp(a × KD_Y + e × SC_Y + ρ^(r minus r_now) × (b × D_Y + c × F_Y))`.
- Rate innerhalb einer Runde konstant, daher geschlossen: mit restlicher Zeit `t_r` der Runde (nie unter 0; für spätere Runden die volle Rundenlänge) und `Λ = λ_red + λ_blue` gilt `P(Abbruch durch X in r) = S_r × λ_X / Λ × (1 minus exp(minus Λ × t_r))` und `S_{r+1} = S_r × exp(minus Λ × t_r)`; `S` startet bei 1. Die Dreiknockdownregel wird nicht eigens abgebildet; sie endet als `bout_end`.

**Punkteteil** (Punktdifferenz Rot minus Blau je Richter):
- Je Runde und Richter die Wahrscheinlichkeiten für Rot, Unentschieden, Blau aus der Rundenwertung (Spec 0005c) mit dem Logit der Runde; dazu Zusatzpunkte aus Knockdowns (je Knockdown 1 Punkt) und Abzüge als feste Verschiebung ab ihrer Zusage.
- Logit der Runde: abgeschlossene Runden `z_obs` aus ihren Merkmalen; laufende Runde `z = w × z_obs + (1 minus w) × q` mit `w` = vergangener Anteil der Runde zur Merkmalszeit; spätere Runden `q + k × Mittel der z_obs der abgeschlossenen Runden` (ohne Zusatzpunkte).
- Je Runde aus der Quadratur über das Rundenrauschen `u_r` (20 Punkte Gauß Hermite): Erwartung, Varianz je Richter und Kovarianz zweier Richter der Rundendifferenz. Summe über die Runden: Endstand je Richter `D_j = C + E_j` mit gemeinsamem Teil `C` (Mittel = Summe der Erwartungen, Varianz = Summe der Kovarianzen) und Richterteil `E_j` (Varianz = Summe aus Varianz minus Kovarianz), beide normal.
- Gegeben `C` (20 Punkte Gauß Hermite über `C`): Richter j wertet Rot bei `D_j > 0,5`, Unentschieden bei `D_j` von minus 0,5 bis 0,5 (nur Profis), Blau bei `D_j < minus 0,5`; bei Amateuren zählt der Bereich minus 0,5 bis 0,5 je zur Hälfte für Rot und Blau, weil Amateurrichter immer einen Sieger wählen.
- Mehrheit: Profis (3 Richter): Rot bei mindestens 2 Stimmen für Rot, Blau bei mindestens 2 für Blau, sonst Unentschieden (auch Rot, Unentschieden, Blau). Amateure (5 Richter): Sieger mit mindestens 3 Stimmen. Ergebnis `p(Zustand) = (p_red, p_draw, p_blue)`.
- Offizielle Rundenpunkte ersetzen die Schätzung einer Runde nur live und nur bei `ruleset.open_scoring = true`, wenn sie während des Kampfes vor der Tickzeit eingetragen wurden; Wiedergabe, Training und Prüfstand nutzen sie nie (sie würden das Ergebnis verraten).

**Zusammensetzen**:
- Entscheidung über die Distanz: `d(Zustand) = d_prior × (p(Zustand) / p(neutral))^τ`, je Ausgang, danach auf 1 normiert; `p(neutral)` ist die Punkterechnung ohne Beobachtungen und ohne `k`. Abbruchteil ebenso mit Faktor `m^τ`. Im neutralen Zustand sind alle Faktoren 1, deshalb gilt AC-3 genau.
- `P(Abbruch durch X)` als Summe über die Runden; `P(Punktsieg X) = S_ende × d_X(Zustand)`, ebenso Unentschieden.
- Methoden (KO, TKO, Aufgabe, Disqualifikation) und Arten des Punktsiegs behalten die Anteile des Priors (Version 0; ein Knockdown verschiebt sie nicht).
- `round_winner`: Mehrheit der Richter für die laufende Runde aus ihrem Logit.
- Nach dem `round_end` der Runde `R` gibt es keinen Abbruchteil mehr (`S = 1`); nach einem `bout_end` mit Sieger durch Abbruch ist die Verteilung auf diesen Ausgang festgelegt. Ein `round_start` mit Runde größer als `R` setzt eine Sperre `no_data`.

**Unsichere Ereignisse**: Schläge zählen mit ihrer Wahrscheinlichkeit (`p_landed`, Wucht als Erwartungswert, Spec 0004b); ein Knockdown zählt ab seiner Zusage voll. Manuelle Ereignisse (etwa `point_deduction`, die nie aus dem Video kommen) zählen live ab ihrer Eintragung, in der Wiedergabe ab ihrer `t_video_s`.

**Parameter** (`inplay`, Format `logistic_json`; Startwerte Version 0 in `prognosis.toml`):

| Parameter | Bedeutung | Startwert |
|---|---|---|
| `a` | Wirkung je erlittenem Knockdown auf die Abbruchrate | 1,0 |
| `e` | Wirkung je Anzählung (Amateure) | 0,7 |
| `b` | Wirkung des Schadens der letzten 60 s | 0,3 |
| `c` | Wirkung der Ermüdung | 0,3 |
| `ρ` | Anteil von Schaden und Ermüdung, der je Runde weiter mitgeht | 0,5 |
| `k` | Wie stark die bisherigen Runden die späteren verschieben | 0,5 |
| `τ` | eine Temperatur für alle Verschiebungen gegenüber dem Prior | 1,0 |

Training (AC-11): Zustände alle 10 s aus analysierten Kämpfen; `a`, `e`, `b`, `c`, `ρ` über ein diskretes Abbruchmodell (Abbruch durch X in den nächsten 10 s), `k` und `τ` über den Log Loss des Siegmarkts; zeitlich getrennt wie in Spec 0005e. `train_until` von `inplay` liegt nie vor dem der Prognose vor dem Kampf und der Rundenwertung.

**Gleichheit der Rechnung**: feste Reihenfolge der Ereignisse (`seq`), keine Reihenfolge aus Hashtabellen, keine parallelen Summen, Gauß Hermite Punkte als Konstanten. Bitgleich ist das für dieselbe Programmdatei auf derselben Architektur, sonst gleich bis 1e-9.

### Datenmodell

Ticks und Sperren stehen in `inplay_tick` und `market_lock` (Sammelspec). Wiedergaben sind Ticks mit `mode = replay` je Lauf und Modellversion.

### API surface

| Endpoint | Method | Key inputs | Key outputs | Auth | Key errors |
|---|---|---|---|---|---|
| `/api/v1/analysis-runs/{id}/inplay-replay` | POST | `model_version` (optional, Standard aus `prognosis.toml`) | Auftrag, 202 | angemeldet | 404, 409 `corners_unconfirmed`, `no_prior`, `signals_missing`, Lauf nicht `succeeded` |
| `/api/v1/bouts/{id}/inplay` | GET | `mode` (`live`, `replay`), `model_version`, `analysis_run_id` (Standard: aktueller Lauf des Hauptvideos, live der laufende Livelauf) | neuester Tick mit Märkten und Status, aktive Sperren | angemeldet | 404 |
| `/api/v1/bouts/{id}/inplay/ticks` | GET | `mode`, `model_version`, `from_t`, `to_t`, `cursor`, `limit` | Ticks nach `t_video_s` | angemeldet | 404 |
| `/api/v1/bouts/{id}/inplay/locks` | GET | `mode`, `model_version` | Sperren mit Grund und Zeiten | angemeldet | 404 |

### Value sourcing

| Aktion | Wert | Quelle |
|---|---|---|
| Prior | Rundenwerte, Entscheidung, Methodenanteile | live: `prediction` mit `is_closing` des Modells `display_prefight_model` (Spec 0005b); Wiedergabe: dieselbe, sonst Rechnung wie im Prüfstand (AC-3) |
| Rechnung | Rundenzahl, Rundenlänge, Richterzahl, Unentschieden erlaubt | `bout.scheduled_rounds`, `scheduled_round_length_s`, `ruleset` |
| Rechnung | Rot und Blau | aufgelöste Aufstellung; Ereignisecken über `corner_map` des Laufs |
| Rechnung | Ereignisse | gültige Ereignisse (Spec 0002c) des Laufs mit Zusagezeit bis zur Tickzeit |
| Rechnung | Rundengrenzen, vergangene Rundenzeit | `round_start`, `round_end` Ereignisse des Laufs |
| Punkteteil | Rundenmodell, `σ_u`, `σ_e` | Rundenwertung (Spec 0005c) |
| Punkteteil | offizielle Rundenpunkte | `scorecard_round` (Spec 0002), nur live bei `ruleset.open_scoring`, Eintrag vor der Tickzeit |
| Abbruchteil | Knockdowns, Anzählungen, Schaden, Ermüdung | Ereignisse `knockdown`, `standing_count`, `strike` mit `p_landed` und Wucht |
| Parameter | Werte | `model.logistic.json` von `inplay`, sonst Version 0 in `prognosis.toml` |
| Tick | Videozeit | Zusagezeit des auslösenden Ereignisses, sonst Uhrzeit der Wiedergabe oder des Livebilds |
| Märkte | Status | Sperrregeln (Teilspec Live und Sperren), `adult_eligible` (Spec 0002) |

### Key invariants

- Die Verteilung summiert sich zu 1; jeder Markt ist eine Summe ihrer Teile.
- Kein Tick nutzt ein Ereignis oder Signal mit späterer Zusagezeit.
- Wiedergabe und Livebetrieb derselben Aufnahme rechnen mit demselben Code.

### Security model

Lesen für angemeldete Nutzer; Wiedergabe starten für angemeldete Nutzer.

### Critical test scenarios

- Vor Runde 1: Tick gleich der letzten Prognose vor dem Kampf, verifies **AC-3**.
- Knockdown in Runde 3: Abbruchchance des Schlagenden steigt sprunghaft, Summe bleibt 1, verifies **AC-1**.
- Bitgleich: dieselbe Wiedergabe zweimal, gleiche Ticks, verifies **AC-2**, **AC-5**.
- Leck: Aufnahme bei 20 Minuten abgeschnitten, Ticks bis 19:50 unverändert, verifies **AC-8**.
- Tempo: 99. Perzentil höchstens 1 ms, verifies **AC-7**.
- Offene Wertung in der Wiedergabe: vorhandene offizielle Rundenpunkte ändern keinen Tick, verifies **AC-8**.
- Punktentscheidung: nach dem `round_end` der letzten Runde kein Abbruchteil mehr, Märkte geschlossen, verifies **AC-1**.
- Jugendkampf: Kurve da, alle Märkte `not_offered`, verifies **AC-12**.
- 12.17: Kurve folgt dem Abspielkopf, Sperrbänder an Knockdowns, verifies **AC-9**.
- Prüfstand: Bericht mit allen Phasengruppen, verifies **AC-10**.

## Build plan

Slice 5:
1. `prognosis::inplay` mit Prior, Abbruchteil, Punkteteil, Zusammensetzen, Märkten, Startwerten Version 0; Tests für Summe, Symmetrie, Gleichheit vor Runde 1 und Tempo, satisfies **AC-1**, **AC-2**, **AC-3**, **AC-7**, **AC-12**
2. Migration `inplay_tick`, `market_lock`; Stufe `signals` in Spec D; Auftrag `inplay.replay` mit Tickregel und Sperren, Endpunkte, Befehl, satisfies **AC-4**, **AC-5**, **AC-6**
3. Lecktest und Abschneidetest, satisfies **AC-8**
4. Ansicht 12.17, satisfies **AC-9**
5. Training der Parameter, Phasengruppen im Prüfstand, satisfies **AC-10**, **AC-11**
