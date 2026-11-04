# 0006. Videokorpus und Training: Begründung

## Context

Die Bildmodelle aus Spec 0004 lernen fast alles selbst: Schläge, Ergebnis, Runden, Ereignisse. Dafür brauchen sie Videos echter Kämpfe in großer Vielfalt (Profi und Amateur, Fernsehen und feste Kamera, 25 bis 60 Bilder je Sekunde, gute und schlechte Qualität) und Markierungen, die sagen, was in diesen Videos passiert. Im Durchstich gibt es nur 20 von Claude markierte Runden; die Zielwerte aus Spec 0004 (etwa F1 ab 0,85 für die Schlagerkennung) brauchen ein Vielfaches davon und eine Kontrollmenge, an der sich ehrlich messen lässt.

Die Datenbank aus Spec 0003 kennt tausende Kämpfe mit Ergebnis, Methode und Abbruchrunde; zu vielen gibt es öffentliche Videos auf Plattformen wie YouTube, verteilt über Kanäle von Verbänden, Veranstaltern, Sendern und Vereinen, oft mit uneinheitlichen Titeln, Rückkämpfen, Zusammenschnitten und ganzen Abendaufnahmen. Der Projektinhaber hat entschieden, dass BoxingGPT alle erreichbaren Daten selbst holt, ohne Schutzmaßnahmen zu umgehen, und dass Herkunft nur intern bleibt.

Markieren ist der teuerste Teil. Ein Mensch braucht für eine Runde mit allen Merkmalen (Hand, Technik, Ziel, Ergebnis, Wucht) eine halbe Stunde und mehr, und selbst Fachleute sind sich bei „getroffen oder geblockt“ oft uneinig. Claude kann Bilder ansehen und schnell markieren, hört aber keinen Ton und kann sich bei verdeckten Kontakten irren. Der Projektinhaber will zuerst Claude markieren lassen und selbst nur dort prüfen, wo Claude unsicher ist, mit einem fertigen, kostenlosen Werkzeug, Vorschläge korrigierend statt neu markierend.

Ohne festen Messstand wüsste niemand, ob eine neue Modellversion besser ist; Entscheidungen fielen nach Gefühl. Die Messlatten aus Feature 15 (Schlagzahl nahe an veröffentlichten Zahlen, Knockdown Schlag unter den wuchtigsten) und die Zielwerte aus Spec 0004 sollen automatisch geprüft werden, und sie sollen auf dem gemessen werden, was später wirklich in der Statistik steht.

## Options considered

### Option 1: Automatische Suche, Claude markiert mit Sicherheit, du prüfst Unsicheres, Messstand auf der echten Kette (gewählt)

`yt-dlp` sucht und lädt; ein regelbasierter Zuordnungswert entscheidet, Claude prüft unsichere Zuordnungen an einem Bilderbogen. Claude markiert jede Runde mit Sicherheit je Merkmal; du prüfst in Label Studio unsichere Stellen und eine verdeckte Stichprobe sicherer als kurze Clips mit Vorschlag. Der Messstand rechnet in Python auf Ereignissen echter Rust Läufe, Messlatten als Meilensteine, Rückschritt sperrt die Aktivierung.

**Pros**: wächst mit der Datenbank; deine Prüfzeit liegt bei Stunden statt Wochen; die Qualität der sicheren Markierungen ist gemessen; Berichte zeigen, was die Statistik später wirklich zeigt.
**Cons**: abhängig von `yt-dlp` und dem Verhalten der Plattformen; die Prüfung mit Vorschlag ist nicht unabhängig; viele Teile (Suche, Prüfclips, Messstand).

### Option 2: Von Hand gepflegter Korpus, Menschen markieren ganze Runden, Messung nur am Modell

Claude sucht Videos über die Websuche und trägt Links einzeln ein; Menschen markieren ganze Runden auf der Zeitleiste von Label Studio; gemessen wird das Modell in Python auf vorbereiteten Merkmalen.

**Pros**: wenig Code; unabhängige, genaue Markierungen; schnelle Messung.
**Cons**: der Korpus wächst nur so schnell, wie jemand sucht; 300 Runden kosten rund 150 Stunden Menschenarbeit; die Messung verschweigt Fehler der Kette (Schnitte, Ecken, Rundengrenzen).

### Option 3: Gekaufte Markierungen und offizielle Schnittstellen

Ein Markierdienst markiert ganze Runden; Videos kommen über die offizielle YouTube Schnittstelle; Messung wie in Option 1.

**Pros**: hohe, unabhängige Markierqualität; sauberer Zugang ohne Abhängigkeit von `yt-dlp`.
**Cons**: hohe laufende Kosten; die offizielle Schnittstelle erlaubt rund 100 Suchen am Tag und lädt keine Videos; Dienste kennen Boxen selten gut genug für „getroffen oder geblockt“.

## Rationale

Option 1 trifft die Kräfte aus dem Kontext. Weil die Datenbank tausende Kämpfe hat und der Projektinhaber alles selbst holen will, muss die Suche automatisch laufen; `yt-dlp` ist dafür das verbreitete Werkzeug ohne Kontingent, und der regelbasierte Zuordnungswert folgt demselben Muster wie der Abgleich der Kämpfer in Spec 0003 (sicher automatisch, unsicher in die Prüfliste, Präzisionsprüfung vor dem Einschalten). Nur das beste Video je Kampf zu laden, und davon nur die Arbeitskopie, hält den Speicher im Budget einer SSD.

Beim Markieren ist die knappe Ressource deine Zeit. Claude zuerst und du nur bei Unsicherheit ist die Antwort des Projektinhabers; die verdeckte Stichprobe sicherer Stellen ist die kleinste Ergänzung, die trotzdem eine ehrliche Zahl liefert, wie gut der Großteil der Markierungen ist. Kurze Clips mit vorausgewählten Werten sind dafür schneller als ganze Runden. Der feste Ablauf bei Schwäche (zuerst den Leitfaden schärfen, dann mehr menschliche Prüfung) ist ebenfalls die Wahl des Projektinhabers und hält die Kosten niedrig, solange Claude lernfähig ist. Label Studio passt, weil es kostenlos lokal läuft, Videos mit Auswahlfeldern und Vorschlägen kann und über sein SDK skriptbar ist; CVAT ist stärker für Rahmen um Personen, aber umständlicher für Zeitpunkte mit Merkmalen.

Der Messstand misst die echte Kette, weil Feature 15 und Spec 0004 Zielwerte für das setzen, was in der Statistik steht, und die Kette eigene Fehlerquellen hat. Die Rechnung liegt in Python, weil dort die Markierungen und MLflow liegen; anders als beim Prüfstand der Prognose (Spec 0005e) gibt es hier keinen Grund, Markierungen in die Datenbank zu kopieren. Messlatten blockieren die Aktivierung nicht, weil frühe Versionen sie absichtlich noch nicht erreichen; ein Rückschritt gegenüber der aktiven Version blockiert, weil er nie gewollt ist.

Abweichung von der Empfehlung: Empfohlen war, die Kontrollrunden ohne Vorschläge zu markieren. Der Projektinhaber hat „Vorschläge korrigieren“ gewählt, weil es schneller geht. Das funktioniert; der bewusst getragene Preis ist eine zu günstige Übereinstimmung. Das Spec hält das in Decision und Consequences fest, und die Markierung Bild für Bild in der Kontrollmenge verringert das Risiko übersehener Schläge.

## Evidence

**Werkzeugstand am 30.10.2026** (Prüfung im Web, nur lesend; Einzelheiten in `docs/.agent-cache/research/videokorpus-werkzeuge.md`):
- `yt-dlp` neueste Version 2026.10.26; braucht Python ab 3.11. Für YouTube ist eine JavaScript Laufzeit nötig, Deno ab 2.3 ist der Standard; ohne sie erscheinen nur Bildformate. Installation mit den Standardzusätzen bringt die nötigen Skripte mit. Gegen Botprüfungen empfiehlt die Gemeinschaft Cookies; das schließt dieses Spec bewusst aus und pausiert stattdessen.
- Label Studio neueste Version 1.23.2; der Video Baustein hat `frameRate` (Bildrate des Clips), `defaultPlaybackSpeed` und `minPlaybackSpeed`, Auswahlfelder zusammen mit Video sind dokumentiert. Video mit konstanter Bildrate (H.264 MP4) wird empfohlen, sonst verschieben sich Markierungen. Lokale Dateien nur mit `LABEL_STUDIO_LOCAL_FILES_SERVING_ENABLED` und einem begrenzten `LABEL_STUDIO_LOCAL_FILES_DOCUMENT_ROOT`.
- `label-studio-sdk` Version 2.1.3 (Python ab 3.11); Vorschläge lassen sich je Aufgabe anlegen oder beim Import mitgeben.
- Ungeprüft und deshalb beim Bauen mit `yt-dlp --help` der festgelegten Version zu bestätigen: genaue Fehlertexte bei HTTP 429 und Botprüfung, Bild für Bild Tasten im Video Baustein.

**Gegenprüfung durch ein zweites Modell** (30.10.2026, nur lesend): 30 Hinweise; 26 übernommen, 4 bewusst anders. Die wichtigsten:
- Merkmalsdateien werden über `analysis_run.stages.<stufe>.cache_key` gefunden, an einer einzigen Stelle (`vision::pipeline::stage_dir`).
- Prüfläufe schreiben keine Zeilen in die Datenbank, nur Dateien; ein Check verhindert, dass sie aktuell oder festgehalten werden.
- Vergleichsläufe der aktiven Version entstehen im selben Befehl; Rückschritt mit gepaartem Bootstrap über Events; ohne aktive Version kein Vergleich.
- Knockdown Runden bekommen eine eigene Auswahl mit Markierung Bild für Bild; Events aller Prüfmengen werden vor dem Training reserviert; die Leckprüfung deckt alle Quellen ab, auch `bout_id` und `media_sha256`.
- Jeder Schlag hat eine feste `strike_uid`, `review pull` ist wiederholbar, Neumarkierungen ändern nie geprüfte Werte.
- Status je Merkmal über Intervallgrenzen aus einem Bootstrap über Runden, mit `inconclusive`; Stufe 2 mit 20 zufälligen Runden für alle schwachen Merkmale gemeinsam.
- Sperren und Entdoppeln bei Suche und Download, Priorität in der Warteschlange, Pause nur bei Plattformsperren, Zählung des Tageslimits, Verwerfen statt Löschen bei `no_live_ring_segments` bis zur Prüfung.
- Schlagzahl: Anbieterreihenfolge, Nullen ausgelassen, Runden nur bei gleicher Rundenzahl verglichen; Wucht: Rang mit Gleichstandsregel, Einstellung der Gewichte als Befehl.
- Bewusst anders: Messlatten entscheiden nach dem Wert, nicht nach der Intervallgrenze (sie sind Meilensteine, das Intervall steht daneben); Messlatten der Kette zählen nicht in `passed`, statt nur für bestimmte Stufen gerechnet zu werden; keine Erkennung doppelter Uploads über Bildvergleich, stattdessen höchstens ein Video je Kampf im Training; Spiegeltabellen und getrennter Auftrag `video.link` bleiben (12.11 braucht die Tabellen, `video.link` wartet auf die Arbeitskopie im anderen Worker).

**Werkzeugsuche am 30.10.2026**: Skills für `yt-dlp`, Markierabläufe, Übereinstimmung zwischen Markierern und DVC gefunden und global installiert; offizieller Label Studio MCP Server gefunden, nicht verbunden (Follow-up).

## References

**Project sources**
- [Konzept](../../concept/boxinggpt-konzept.md), Abschnitte 9.1, 9.2, 9.3, 15 und 17
- [Spec 0001 Fundament](../0001-fundament/index.md): Arbeitskopie, `media_asset`, Auftragswarteschlange, ML Werkbank, `ModelManifest`
- [Spec 0002 Domäne und Datenmodell](../0002-domaene-datenmodell/index.md): `bout_video`, `analysis_run`, Löschen von Videos, Prüfpfad
- [Spec 0003 Kämpferdaten](../0003-kaempferdaten/index.md): Abgleich mit Prüfliste, Präzisionsprüfung, Abruftempo und Pausen, Altersstatus, Vergleichsdaten
- [Spec 0004 Bilderkennung](../0004-bilderkennung/index.md): Stufen, Zwischenspeicher, `strike_labels_v1`, Zielwerte
- [Spec 0005 Statistik und Prognose](../0005-statistik-prognose/index.md): Prüfstand der Prognose, Modellberichte
- [design.md](../../design.md), Ansichten 12.9, 12.11, 12.12
- Installierte Skills: `yt-dlp`, `data-labeling`, `irr-report`, `dvc-ml-workflow`, `ffmpeg`, `computer-vision-opencv`, `uv`, `polars`, `mlflow-docs`, `probability-calibration`

**Practices and standards**
- Training und Prüfung nach Gruppe getrennt (hier nach Event), damit nichts aus der Prüfung ins Training sickert
- Übereinstimmung zwischen Markierern mit Cohens Kappa und Bootstrap Intervallen
- Aktive Auswahl: zuerst markieren, wo das Modell unsicher ist
- Höfliches Abrufen: Mindestabstand, Tageslimit, Pause bei Sperre, keine Umgehung

**Links** (am 30.10.2026 im Web geprüft)
- [yt-dlp Releases](https://github.com/yt-dlp/yt-dlp/releases/latest)
- [yt-dlp Wiki: EJS (JavaScript Laufzeit für YouTube)](https://github.com/yt-dlp/yt-dlp/wiki/EJS)
- [Label Studio Releases](https://github.com/HumanSignal/label-studio/releases/latest)
- [Label Studio: Video Baustein](https://labelstud.io/tags/video)
- [Label Studio SDK Releases](https://github.com/HumanSignal/label-studio-sdk/releases/latest)
