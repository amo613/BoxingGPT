# 0007. Liveprognose: Begründung

## Context

Während eines Kampfes ändert sich die Lage schnell und ungleichmäßig: Punkte sammeln sich verdeckt über Runden und drei oder fünf Richter, und ein einzelner Treffer kann den Kampf jederzeit beenden. Eine Prognose während des Kampfes muss beides abbilden, für alle Märkte zueinander passend, schnell genug für jedes Ereignis (Ziel unter 1 ms je Rechnung) und so, dass nachweislich nichts aus der Zukunft einfließt. Sie soll zuerst auf aufgezeichneten Kämpfen laufen und später live, mit demselben Ergebnis.

Die Eingaben sind unsicher: Schläge kommen mit Wahrscheinlichkeiten für Treffer und Wucht, Ereignisse stehen erst nach ihrer Zusagezeit fest (Schläge 2,5 s, Knockdown 3 s, Kampfende 10 s), und live kann das Signal ausfallen. Für einen späteren Wettpartner zählt vor allem, dass in den gefährlichen Sekunden (Knockdown, Abbruch, Ausfall) kein offener Markt mit altem Preis steht.

Der Projektinhaber hat festgelegt: vollautomatisch, niemand muss ständig bestätigen; Sperren heben sich selbst auf; nur harte Auslöser (Knockdown, Unterbrechung, Punktabzug, Signalausfall, Kampfende), Rundenpausen bleiben offen. Als Vorbild dient das Preismodell aus dem TikTok Projekt (Vorsprung als Brownsche Bewegung mit Prior als Drift und einem Sockel für späte Wendungen).

## Options considered

### Option 1: Strukturmodell auf der Prognose vor dem Kampf, geschlossen gerechnet (gewählt)

Abbruchrate je Sekunde aus den Rundenwerten der Prognose vor dem Kampf mal einem Faktor aus Knockdowns, Schaden und Ermüdung; Punkte über die Rundenwertung mit Runden und Richterrauschen; Mehrheit über Gauß Hermite Quadratur; wenige gelernte Parameter mit Startwerten.

**Pros**: alle Märkte aus einer Verteilung; funktioniert vom ersten Kampf an mit Startwerten; unter 1 ms; erklärbar; nutzt Spec E vollständig.
**Cons**: Annahmen (konstante Rate je Runde, Normalverteilung der Punktdifferenz) vereinfachen; Qualität hängt an Wucht und Treffererkennung.

### Option 2: Direkt gelerntes Modell je Zeitpunkt

Ein Modell (etwa Gradient Boosting) sagt aus dem Zustand die Siegchance direkt voraus.

**Pros**: lernt beliebige Zusammenhänge; einfach zu trainieren, sobald Daten da sind.
**Cons**: braucht tausende analysierte Kämpfe; Methode, Runde und Rundengewinner passen nicht von selbst zur Siegchance; schwer zu prüfen, ob es Zufall auswendig lernt.

### Option 3: Simulation des Restkampfes

Den Rest des Kampfes viele Male zufällig durchspielen (Schläge, Treffer, Runden, Richter) und auszählen.

**Pros**: sehr flexibel, bildet Regeln wie die Dreiknockdownregel direkt ab.
**Cons**: langsam für jedes Ereignis, Ergebnisse streuen von Rechnung zu Rechnung, Wiedergabe und Livebetrieb wären nicht bitgleich.

## Rationale

Option 1 trifft die Kräfte aus dem Kontext. Die Prognose vor dem Kampf (Spec 0005b) enthält schon Abbruchwerte je Runde und den Ausgang über die Distanz; das ist genau der Prior, den das TikTok Modell als Drift nutzt, hier nur nach Runden aufgelöst. Der Abbruchteil ersetzt den festen Sockel des TikTok Modells durch eine Rate, die mit Knockdowns und Schaden steigt (die „Puncher's Chance“). Der Punkteteil ersetzt die Brownsche Bewegung des Vorsprungs durch die Rundenwertung aus Spec 0005c, weil Boxen nach Runden und Richtern gewertet wird, nicht nach einer laufenden Punktzahl. Weil alles geschlossen gerechnet wird, bleibt jede Rechnung unter 1 ms und bitgleich, und der Lecktest kann Wiedergabe und abgeschnittene Aufnahme direkt vergleichen.

Die Sperren folgen der Wahl des Projektinhabers (nur harte Auslöser). Dass die schnellen Signale trotzdem nötig sind, folgt aus den Zusagezeiten: Ohne sie stünde der Markt nach einem Knockdown 3 s und nach dem Abbruch durch den Ringrichter bis zu 10 s offen. Signale ändern nie die Quote, damit eine Fehlmeldung höchstens kurz sperrt und nie falsch rechnet. Der Ablauf jeder Quote nach 2 s macht „ohne Signal gesperrt“ unabhängig davon, ob der Worker noch lebt. Ein eigener Preisdienst oder Nachrichtendienst lohnt sich bei einem Livekampf zur Zeit nicht; `NOTIFY` und WebSocket reichen, bis Spec J viele Empfänger braucht.

Bewusst nicht im Spec: ein Schattenbetrieb oder eine eigene Freigabe für Livequoten. Ob und wann Quoten echten Wetten dienen, entscheidet Spec J; der Prüfstand aus Spec 0005e berichtet die Qualität, und 12.17 zeigt bis zum ersten bestandenen Bericht `unvalidated`.

## Evidence

- TikTok Projekt, `packages/domain/src/pricing/model.ts`: `p_model = f + (1 minus 2f) × Φ((Vorsprung + μ × τ) / (σ × √τ))` mit Prior als Drift (`muFromPrior`) und Sockel `f(τ)` abhängig von der Restzeit; kalibriert auf 3.546 aufgezeichneten Battles, Log Loss 0,503 gegen 0,693 der Grundrate. Übernommen: Prior als Startpunkt, der mit dem Fortschritt verblasst (hier über den Anteil `w` und die Restrunden), Kalibrierung auf Mitschnitten, kein Handel auf altem Preis (hier `valid_until` und Sperren).
- Konzept Abschnitt 8.3: Zustand, zwei Bausteine, Kombination über Überleben und Hazard, Latenzbudget.
- Zusagezeiten aus Spec 0004 (Knockdown 3 s, `referee_pause` 6 s, `bout_end` 10 s) als Grund für die schnellen Signale.

**Gegenprüfung durch ein zweites Modell** (04.11.2026, nur lesend): 25 Hinweise, alle übernommen, ohne neue Tabelle oder neuen Dienst. Die wichtigsten:
- Offizielle Rundenpunkte nur live bei offener Wertung, nie in Wiedergabe und Prüfstand (sonst verraten sie das Ergebnis).
- Entscheidungsteil als Verschiebung des Priors (`d_prior` mal Verhältnis), eine Temperatur auf die Verschiebung; damit ist die Rechnung ohne Beobachtung genau der Prior.
- Märkte schließen auch mit dem Ende der letzten Runde, nicht nur mit `bout_end`.
- Herzschlag nur aus der Rechenschleife, Ablauf nach der Uhr der API, `valid_until` auch im Browser.
- Neustart des Workers mitten im Kampf, eigene `change_seq` Meldungen überspringen, Lesen in einer Transaktion, Uhrtakt in Videozeit.
- Fristen der Sperren in Videozeit, kein Flattern beim spät zugesagten Knockdown, `view_lost` nur innerhalb einer Runde, Verzögerungsgrenze 2 s statt 5 s.
- Bericht über rechtzeitige und unnötige Sperren; strengeres Signal `down_suspect` (Ducken löst es nicht mehr aus).
- Ausgeschriebene Punkterechnung mit gemeinsamem Teil und Mehrheitsregeln, Grenzfälle der Abbruchrate, Merkmalszeit 2,5 s vor der Tickzeit, Prior für alte Kämpfe wie im Prüfstand.

## References

**Project sources**
- [Konzept](../../concept/boxinggpt-konzept.md), Abschnitte 8.3, 8.4, 10.3, 12.2, Anhang B
- [Spec 0005 Statistik und Prognose](../0005-statistik-prognose/index.md): Prognose vor dem Kampf (Prior, Märkte), Rundenwertung (Richterrauschen), Prüfstand
- [Spec 0004 Bilderkennung](../0004-bilderkennung/index.md): Zusagezeiten, Stufen, Upload und live gleich
- [Spec 0002 Domäne und Datenmodell](../0002-domaene-datenmodell/index.md): gültige Ereignisse, Korrekturen, `change_seq`, `adult_eligible`
- TikTok Projekt: `packages/domain/src/pricing/model.ts`
- Installierte Skills: `rust-concurrency`, `rust-async-patterns`, `axum-web-framework`, `sqlx`, `postgres`, `m10-performance`, `probability-calibration`, `backtesting`

**Practices and standards**
- Diskrete Hazard Modelle und konkurrierende Risiken für Abbruch durch Rot oder Blau
- Gauß Hermite Quadratur für Mehrheiten mit gemeinsamem Rauschen
- Kein Handel auf veraltetem Preis (Ablaufzeit je Quote, Sperren)
- Ausfallsicher sperren (fail closed)

**Links** (im Web geprüft am 04.11.2026, der Link zu Hazard Modellen schon in der Scope Recherche)
- [axum: WebSocket Extraktor](https://docs.rs/axum/latest/axum/extract/ws/index.html)
- [PostgreSQL: NOTIFY](https://www.postgresql.org/docs/current/sql-notify.html)
- [PostgreSQL: LISTEN](https://www.postgresql.org/docs/current/sql-listen.html)
- [sqlx: PgListener](https://docs.rs/sqlx/latest/sqlx/postgres/struct.PgListener.html)
- [Gauss Hermite quadrature (Wikipedia)](https://en.wikipedia.org/wiki/Gauss%E2%80%93Hermite_quadrature)
- [NumPy: hermgauss](https://numpy.org/doc/stable/reference/generated/numpy.polynomial.hermite.hermgauss.html)
- [Fitting Basic Discrete Time Hazard Models](https://solomon.quarto.pub/alda/11.html)
