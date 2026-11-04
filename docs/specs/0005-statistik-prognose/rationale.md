# 0005. Statistik und Prognose: Begründung

## Context

BoxingGPT soll aus Kampfdaten belastbare Zahlen machen: Kennzahlen für Analysten und Profile, ein Rating je Kämpfer und Prognosen vor dem Kampf für alle üblichen Märkte (Sieger, Methode, Runde, über oder unter, über die Distanz). Später bauen die Liveprognose (Spec G) und der Datenfeed für Wettpartner (Spec J) darauf auf; dort zählt jede Prozentzahl, denn eine schlecht kalibrierte Prognose kostet Geld.

Die Daten sind ungleich verteilt. Für sehr viele Kämpfe gibt es nur Ergebnis, Methode und Runde (aus Spec C, zunächst Deutschland und USA mit Gegnern bis Stufe 2); für wenige gibt es Videos mit eigenen Kennzahlen (Spec D). Viele Kämpfer haben nur wenige Kämpfe, lange Pausen oder wechseln die Gewichtsklasse, und Amateur und Profikämpfe folgen anderen Regeln. Neue Kämpfer kommen ständig dazu und sollen sofort eine Prognose bekommen, ohne dass ein Modell neu trainiert wird.

Der Projektinhaber hat festgelegt: Rating als Zahl um 1500 mit Spanne, getrennte Skalen für Amateur und Profi mit Übergang, Rating und Pricing in Rust, Python nur für das Training, ein Vergleich mit bezahlten historischen Quoten erst später. Als Vorbild dient das Elo mit Margenfaktor aus dem TikTok Projekt.

## Options considered

### Option 1: Elo, dann Glicko 2; gemeinsame Verteilung aus Hazard und Entscheidungsmodell; Ausführung in Rust (gewählt)

Rating zuerst als Elo mit Margenfaktor, dann Glicko 2. Prognose als gemeinsame Verteilung aus einem diskreten Abbruchmodell je Runde und einem Modell für den Ausgang über die Distanz, zuerst als kleine logistische Modelle mit Kalibrierung, ausgewertet in Rust, LightGBM später nur nach nachgewiesenem Gewinn; Rundenwertung als kleines logistisches Modell mit Richterrauschen.

**Pros**: alle Märkte passen zueinander; neue Kämpfer funktionieren ohne Training; Rundenstruktur direkt abgebildet; schnelle Prognosen ohne Python im Betrieb; Gründe exakt aus demselben Modell.
**Cons**: vier Teilmodelle statt eines; logistische Modelle brauchen von Hand angelegte Wechselwirkungen.

### Option 2: Ein Modell je Markt

Getrennte Klassifikatoren für Sieger, Methode, Runde und über oder unter.

**Pros**: einfach zu trainieren, je Markt optimierbar.
**Cons**: Märkte widersprechen sich (etwa eine Siegchance, die nicht zur Summe ihrer Wege passt); für einen späteren Wettfeed unbrauchbar ohne Nacharbeit.

### Option 3: Ein Bayes Modell über alle Kämpfe zugleich

Ein gemeinsames Modell (etwa TrueSkill Through Time oder ein hierarchisches Modell) schätzt Stärken und Ausgänge über alle Kämpfe in einem Schritt.

**Pros**: am genauesten bei alten und lückenhaften Daten, Unsicherheit eingebaut.
**Cons**: rechenaufwendig, nicht sofort nach jedem Ergebnis aktualisierbar, schwer in Rust zu betreiben, schwer zu erklären.

## Rationale

Option 1 trifft die Kräfte aus dem Kontext: Der spätere Wettfeed verlangt zueinander passende Märkte, also eine gemeinsame Verteilung; die vielen Kämpfe, für die es nur Ergebnis, Methode und Runde gibt, verlangen Modelle, die auf wenigen Merkmalen zuverlässig kalibrieren, also zuerst logistische Modelle mit Fehlmarken, Baummodelle erst, wenn sie im Rückblick gewinnen; der Wunsch nach sofortigen Ratings ohne Training verlangt ein Verfahren, das nach jedem Ergebnis rechnet, also Elo und Glicko 2 statt eines Gesamtmodells. Option 2 scheitert an der Widerspruchsfreiheit, Option 3 an Betrieb und Aktualität.

Elo zuerst, weil es im Durchstich mit wenigen Zeilen eine Siegwahrscheinlichkeit für jeden Kampf liefert und dem bekannten Muster folgt; Glicko 2 danach, weil Boxen die Unsicherheit braucht (lange Pausen, wenige Kämpfe). Glicko 2 kennt keine Marge; ein abgestuftes Ergebnis (KO näher an 1 als ein geteilter Punktsieg) übernimmt diese Rolle.

Die Rundenwertung ist bewusst klein: Offizielle Punktzettel zu analysierten Runden sind selten, und Richter sind sich untereinander nicht einig. Ein Modell mit wenigen Merkmalen und einem Rauschterm je Runde und je Richter lernt aus wenigen hundert Runden und bildet die Mehrheit von drei oder fünf Richtern ehrlich ab.

Gerechnet wird beim Lesen, wo es geht (Kennzahlen, Profile, Rundenwertung), und gespeichert, wo es nötig ist: Ratings, weil sie eine Folge über die Zeit sind; Prognosen, weil später nachweisbar sein muss, was wann vorhergesagt wurde; Vergleichswerte, weil sie über alle Kämpfer einer Klasse gehen.

## Evidence

- Elo mit Margenfaktor aus dem TikTok Projekt (`packages/domain/src/rating/elo.ts`): Start 1500, K 24, erwartetes Ergebnis über die Formel mit 400 Punkten, Faktor `1 + ln(1 + Anteil des Vorsprungs)`; Spec 0005 übernimmt das Muster mit einer Marge aus der Methode statt aus dem Punktestand.
- Glicko 2 (Glickman): Wert, Abweichung und Schwankung je Spieler; Abweichung wächst mit der Zeit ohne Spiele.
- Diskrete Hazard Modelle für die Runde eines Ereignisses: Wahrscheinlichkeit eines Ereignisses in Periode r gegeben Überleben bis dahin.
- Kalibrierung: Temperaturskalierung und isotonische Regression; Kalibrierkurven und Brier Score als Prüfung.
- Werkzeugsuche am 30.10.2026: Skills für LightGBM, SHAP, Überlebensmodelle, Polars, Kalibrierung, Elo und Rückblicktests gefunden und installiert.

**Gegenprüfung durch ein zweites Modell** (30.10.2026, nur lesend): 30 Hinweise; 28 übernommen, zwei angepasst. Die wichtigsten:
- Die aktuelle Bilanz (`fighter.record`) enthält spätere Kämpfe; für vergangene Kämpfe zählen jetzt nur gezählte frühere Kämpfe und `record_before` der Aufstellung, Körperwerte gelten ausdrücklich als zeitlich fest.
- Regeln für unbekannte Rundenzahl, technische Entscheidung, Aufgabe, Disqualifikation und unbekannte Methoden in den Trainingszeilen.
- Rot und Blau folgen der aufgelösten Aufstellung; die Antwort nennt beide Kämpfer und `corners_known`.
- Der Prüfstand trainiert nicht selbst; die ML Werkbank erzeugt je Quartal eine Version mit Trainings und Kalibrierende, Konstanten werden vor dem ersten Prüffenster eingestellt.
- Reihenfolge Rohwert, Spiegelung, Temperatur, Verteilung; optionale Siegkalibrierung, die die Märkte zueinander passend lässt.
- Zufall als Grundratenmodell mit drei Ausgängen, Basismodelle je Markt, Kalibrierfehler gepoolt über den ganzen Prüfzeitraum mit Mindestzahl, Auftrag `prediction.close`, tägliche Rechnung, `distribution_kind` für die Elo Prognose, Glicko 2 mit Monatsperioden, Pools nach Ebene und Geschlecht, `n_eff` für lückenhafte Historien, fester Übergang Amateur zu Profi, Rundenwertung zuerst für Profis, Punkte nur aus Knockdowns und Abzügen, Perzentile mit Richtung und Platzhalter für die erweiterte Gruppe.
- Angepasst: Die Prognose startet mit logistischen Modellen statt mit LightGBM und TreeSHAP (der Prüfer riet dazu, die Datenlage spricht dafür); LightGBM kommt als ONNX, sobald es im Rückblick gewinnt. Die Eigenkennzahlen früherer Kämpfe zählen, auch wenn sie später analysiert wurden; der Bericht weist ihren Anteil aus.

## References

**Project sources**
- [Konzept](../../concept/boxinggpt-konzept.md), Abschnitte 7, 8.1 bis 8.5, Anhang B
- [Spec 0002 Domäne und Datenmodell](../0002-domaene-datenmodell/index.md): Ergebnis mit Sieger als Kämpfer, Kennzahlen, Korrekturen
- [Spec 0003 Kämpferdaten](../0003-kaempferdaten/index.md): Ergebnisse, Punktzettel, Schlussquoten
- [Spec 0004 Bilderkennung](../0004-bilderkennung/index.md): Kennzahlen Version 2, `corners_confirmed`
- [Spec 0001 Fundament](../0001-fundament/index.md): ML Werkbank, `ModelManifest`
- TikTok Projekt: `packages/domain/src/rating/elo.ts`, `packages/domain/src/pricing/model.ts`
- Installierte Skills: `xgboost-lightgbm`, `shap`, `scikit-survival`, `polars`, `probability-calibration`, `elo-engineering`, `backtesting`

**Practices and standards**
- Kalibrierung vor Genauigkeit
- Zeitlich vorwärts laufende Rückblicktests ohne Leck
- Gemeinsame Verteilung statt getrennter Märkte
- Abgeleitete Werte beim Lesen berechnen (Spec 0002)

**Links** (in der Scope Recherche geprüft)
- [The Glicko 2 System, Mark Glickman](https://www.glicko.net/glicko/glicko2.html)
- [scikit-learn: Probability calibration](https://scikit-learn.org/stable/modules/calibration.html)
- [Fitting Basic Discrete Time Hazard Models](https://solomon.quarto.pub/alda/11.html)
