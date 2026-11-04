# 0004. Bilderkennung: Begründung

## Context

BoxingGPT soll aus normalen Kampfvideos Ereignisse auf Ebene einzelner Schläge machen, für beide Kämpfer, bei Uploads und später live. Die Videos sind sehr verschieden: Fernsehkämpfe mit vielen Kameras, Schnitten, Zeitlupen und Einblendungen; Amateurvideos mit einer festen oder geführten Kamera und schwankender Qualität; Bildraten von 25 bis 60 fps, oft nur 30. Ein Schlag dauert 150 bis 300 ms, also vier bis neun Bilder bei 30 fps; der Kontakt selbst fällt meist zwischen zwei Bilder.

Der Projektinhaber will beide Videoarten von Anfang an, weil die Videosuche (Spec F) beliebige öffentliche Videos findet. Die Analyse soll auf einem M5 Pro mit 48 GB schneller als Echtzeit laufen, und dieselben Modelle sollen später live mitlaufen. Markierte Trainingsdaten entstehen erst in Slice 3 (Spec F); für den Durchstich markiert Claude vorab 20 Runden. Die Wucht eines Treffers soll messbar sein, zuerst über eine Formel, später gelernt.

Der Stack ist festgelegt (Spec 0001): Training in Python mit PyTorch auf der Apple GPU, Austausch über ONNX, Ausführung im Rust Worker über ONNX Runtime (CoreML auf dem Mac). Die Datenstrukturen für Läufe, Runden und Ereignisse stehen in Spec 0002; Korrekturen werden bei einem neuen Lauf übertragen.

## Options considered

### Option 1: Kette kleiner Stufen auf Körperhaltung (gewählt)

Vortrainierte Personen und Haltungserkennung, Tracking über `trackforge` mit eigener Aussehensschicht, eigene kleine zeitliche Modelle auf Körperpunkten für Schläge, Runden und Ereignisse, Bildausschnitte nur im Treffermodell, feste Zusagezeit je Ereignisart, Zwischenspeicher je Stufe.

**Pros**: schnell und klein; eigene Modelle lernen aus wenigen Markierungen; jede Stufe einzeln prüfbar und austauschbar; live ohne Umbau; ein Eckentausch kostet fast nichts.
**Cons**: was die Körperhaltung nicht sieht (verdeckte Hände), bleibt unsicher; viele Stufen bedeuten viele Fehlerquellen, die einzeln gemessen werden müssen.

### Option 2: Ein großes Videomodell auf Rohbildern

Ein Videomodell (etwa ein Video Transformer) erkennt Schläge, Technik und Treffer direkt aus Bildfolgen.

**Pros**: sieht alles, was im Bild ist, auch Handschuhkontakt; weniger eigene Logik.
**Cons**: braucht viele tausend markierte Schläge; deutlich mehr Rechenzeit, schneller als Echtzeit auf dem Mac kaum erreichbar; schwer zu erklären, warum ein Schlag gezählt wurde.

### Option 3: Fremder Dienst für Schlagstatistik

Ein kommerzieller Anbieter (etwa Jabbr oder DeepStrike) liefert Schlagzahlen über eine Schnittstelle.

**Pros**: sofort Zahlen, keine eigene Modellarbeit.
**Cons**: kein Zugriff auf Modell und Zwischenergebnisse, keine eigene Weiterentwicklung, kein Livebetrieb unter eigener Kontrolle, laufende Kosten je Video; der Kern des Produkts läge bei einem Dritten.

## Rationale

Option 1 trifft die Kräfte aus dem Kontext: Wenige Markierungen am Anfang verlangen kleine Modelle auf verdichteten Merkmalen (Körperpunkte statt Bilder), das Tempo verlangt teure Rechnung nur dort, wo sie nötig ist (Haltung je Bild, Bildausschnitte nur an Schlagkandidaten), und der spätere Livebetrieb verlangt Modelle, die höchstens eine feste Zeit in die Zukunft schauen. Option 2 scheitert an Datenmenge und Tempo; Option 3 gibt den Kern des Produkts ab.

Statt einer einzigen festen Verzögerung hat jede Ereignisart ihre eigene Zusagezeit, weil die Fenster sehr verschieden sind: Schläge brauchen 2,5 s (Schnitterkennung mit 50 Bildern Vorlauf, Treffer bis 0,6 s nach Beginn, Wucht bis 1,6 s), Knockdowns 3 s, Rundenenden ohne Gong 25 s. Eine gemeinsame Grenze hätte entweder schnelle Ereignisse unnötig verzögert oder langsame unehrlich früh gemeldet. Alles, was sonst über das ganze Video rechnet (Gruppen, Mediane, Glättung), läuft laufend, damit Upload und live gleich sind.

Die Ecke einer Gruppe kommt im Amateurboxen aus der vorgeschriebenen roten und blauen Kleidung, sonst aus der Aufstellung und einer Bestätigung. Ohne Bestätigung zählen Kennzahlen nur je Ecke, weil eine vertauschte Zuordnung Ratings beider Kämpfer still verfälschen würde. Das ist strenger als nötig für die Seite selbst, aber billig: eine Bestätigung ist ein Klick.

Die Wuchtformel steht vor dem gelernten Modell, weil es für Wucht keine direkte Messung gibt. Die Formel ist sofort erklärbar, ihre Teilwerte werden gespeichert, und sie liefert die Merkmale, auf denen das gelernte Modell später aufbaut. Geprüft wird beides an derselben Messlatte (auslösender Schlag eines Knockdowns unter den wuchtigsten 5 %).

## Evidence

**Bausteine** (Webprüfung am 30.10.2026)
- Personenerkennung: D-FINE mit Exportskript nach ONNX; RF-DETR und DEIM als Alternativen.
- Körperhaltung: RTMPose, RTMO, RTMW (MMPose) mit fertigen ONNX Dateien über `rtmlib`.
- Tracking: `trackforge` (Rust, ByteTrack, OC SORT, BoT SORT und weitere, in aktiver Entwicklung).
- Schnitte: TransNetV2 als ONNX verfügbar, Eingang `[1, 100, 27, 48, 3]`, zwei Ausgänge je Bild.
- Ton: AudioSet kennt die Klassen Bell und Gong; vortrainierte Tonmodelle (PANNs) erkennen sie, ein eigenes kleines Modell ist für einen einzigen Laut ausreichend.
- Schlagerkennung auf Körperpunkten mit Lokalisierung (E2E Spot, T DEED) existiert als Forschungscode; das eigene Modell ist bewusst kleiner und kausal.
- ONNX Runtime für Rust: `ort` 2.0 Release Candidate mit ONNX Runtime 1.31 und CoreML Ausführung.

**Boxspezifische Befunde**
- BoxingVI (November 2025): 6.915 Schlagclips aus 20 Sparringsvideos, 18 Athleten, sechs Schlagklassen.
- Stefański und andere (Entropy, Juli 2024): ausgewogene Genauigkeit 95 %, aber F1 für Schlagbilder nur 49 %; Erkennung des genauen Zeitpunkts ist der schwere Teil.
- Jabbr und DeepStrike geben 98 bis 99 % Erkennung und 95 bis 99 % Einordnung an, ohne unabhängige Prüfung.
- Zur Erkennung von Wiederholungen in Sportübertragungen gibt es vor allem ältere Verfahren (Logoübergänge, Bewegungsstatistik); ein aktuelles Lernverfahren wurde nicht gefunden.

**Rechenbudget** (Schätzung, gemessen wird mit AC-9 des Teilspecs Ablauf): Bei 30 Analysebildern je Sekunde sind es 108.000 Bilder je Kampfstunde; Personenerkennung und Haltung für bis zu vier Personen bleiben auf dem M5 Pro voraussichtlich unter 0,8 mal Echtzeit, die zeitlichen Modelle auf Körperpunkten fallen kaum ins Gewicht.

**Gegenprüfung durch ein zweites Modell** (30.10.2026, nur lesend): 34 Hinweise; 32 übernommen, zwei angepasst. Die wichtigsten:
- Eine einzige Verzögerung von 2 s passte nicht zu allen Fenstern; jetzt hat jede Ereignisart ihre Zusagezeit, und `seq` folgt der Zusage.
- Mehrere Schritte rechneten über das ganze Video (Gruppen über k Means, Mediane, Glättung beider Richtungen, Auslage je Abschnitt); alle laufen jetzt laufend mit Startwerten.
- Die Stufen hatten Zirkel; jetzt gibt es einen Abhängigkeitsplan, Erkennung und Haltung laufen auf allen Bildern, und Abschnitte filtern danach.
- Der Schlüssel des Zwischenspeichers enthält jetzt Überschreibungen, Fenster, Ausführungsart und `analysis.toml`; Datenbankabhängiges rechnen nur billige Stufen ohne Zwischenspeicher.
- Ecken entstehen erst in `corners` und `write`; ein Tausch rechnet nur diese zwei Stufen, Korrekturen werden über die Gruppen übertragen.
- Die Wucht Messlatte enthielt ihr eigenes Ergebnis (`stagger`); gemessen wird jetzt ohne diesen Teil und auf getrennten Knockdowns.
- Dazu: Kameraausgleich und Masken für fehlende Körperpunkte, Tempotest als erster Schritt, `trackforge` statt eigenem Tracker, Halbbilder und Drehung in der Arbeitskopie, Fehlercodes, Fortsetzen nach Absturz, Fenster bei Abendaufnahmen, Abstände in Rumpflängen statt geschätzter Meter, eigener Zustandskopf für Abende.
- Angepasst: Die Umrechnung auf 30 Hz bleibt (sie braucht nur ein Bild Vorlauf), statt auf jede Bildrate einzeln zu trainieren. Die Zielwerte bleiben wie bestätigt, auch die 5 % zwischen Bildraten, die das Modell für schwer hielt; sie werden mit der Kontrollmenge geprüft.

## References

**Project sources**
- [Konzept](../../concept/boxinggpt-konzept.md), Abschnitte 5.0 bis 5.12, 6, 9.2, 9.3
- [Spec 0001 Fundament](../0001-fundament/index.md): Arbeitskopie, Zeitbasis, Warteschlange, ML Werkbank, `ModelManifest`
- [Spec 0002 Domäne und Datenmodell](../0002-domaene-datenmodell/index.md): Taxonomie, `analysis_run`, `round_segment`, `bout_event`, Korrekturen, Kennzahlen
- [Spec 0003 Kämpferdaten](../0003-kaempferdaten/index.md): Aufstellung mit und ohne Eckenwissen
- [Scope](../../scope/index.md), Spec D mit den Features 9, 16 bis 20 und 28; Messlatten in Feature 15
- `design.md`, Ansichten 12.3, 12.4, 12.13, 12.14, 12.19

**Practices and standards**
- Kausale Modelle mit festem Vorlauf für gleiche Ergebnisse offline und live
- Teure Rechnung nur an Kandidaten (zweistufige Erkennung)
- Kalibrierung vor Genauigkeit (Temperaturskalierung, Kalibrierfehler)
- Zwischenspeicher über Inhaltsschlüssel statt Zeitstempel
- Tracking nach dem Muster ByteTrack mit Aussehensprüfung

**Links** (in der Webprüfung geöffnet)
- [D-FINE](https://github.com/Peterande/D-FINE)
- [RF-DETR](https://github.com/roboflow/rf-detr)
- [DEIM](https://github.com/Intellindust-AI-Lab/DEIM)
- [rtmlib](https://github.com/Tau-J/rtmlib)
- [MMPose](https://github.com/open-mmlab/mmpose)
- [TransNetV2](https://github.com/soCzech/TransNetV2)
- [TransNetV2 als ONNX](https://huggingface.co/edgetools/transnetv2)
- [trackforge](https://github.com/onuralpszr/trackforge)
- [PANNs](https://github.com/qiuqiangkong/audioset_tagging_cnn)
- [BoxingVI](https://arxiv.org/abs/2511.16524)
- [ort](https://github.com/pykeio/ort)

Nicht geöffnet und daher nicht verlinkt: Stefański und andere 2024 (Seite gesperrt), Herstellerangaben von Jabbr und DeepStrike, YAMNet, ActionFormer, TriDet.
