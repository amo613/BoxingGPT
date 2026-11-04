# Claude Design Entwürfe (Stand 28.10.2026, zweite Runde)

Entwürfe aus Claude Design (Projekt „Design-Anforderungen klären“) zu allen Ansichten aus [docs/design.md](../../design.md) Abschnitt 12. Sie sind die visuelle Vorlage für `/develop`. Wo Entwurf und design.md sich widersprechen, gilt **design.md**.

## Inhalt

| Ordner oder Datei | Was |
|---|---|
| `source/*.dc.html` | Die Entwürfe als Designdokumente; im Browser öffnen (brauchen `support.js` und `image-slot.js` im selben Ordner) |
| `screenshots/*.jpg` | Übersichtsbilder je Datei (halbe Größe), zum schnellen Ansehen |
| `Design-Anforderungen-klaeren.zip` | Der Originalexport, unverändert |
| Online | `https://claude.ai/design/p/5f6e4ee0-92ac-4ef2-a34c-042a9c9c17c2` |

## Abdeckung: vollständig

| Datei | Ansichten (jeweils Desktop und meist Handy) |
|---|---|
| Designsystem | Farben, Schrift, Form, Komponenten mit Zuständen |
| Slice 1 | 12.1 Anmeldung, 12.2 Bouts, 12.3 Upload, 12.5 Fighters, 12.6 Kämpferprofil, 12.7 Data Import, 12.8 Admin |
| Konto und Daten | 12.1b Einladung (auch ohne Ticket), 12.1c Konto, 12.9 Videosuche, 12.10 Vergleichsdaten, 12.11 Labeling, 12.12 Models |
| Kampfanalyse | 12.4 Kernansicht, 12.13 Strikes, 12.14 Ring, 12.15 Corrections, 12.16 Forecast vor dem Kampf, 12.17 Forecast Kampfverlauf |
| Wertung und Abend | 12.18 Rundenwertung, 12.19 Abendansicht |
| Live und Oeffentlich | 12.20 Livekontrolle (auch Signal verloren), 12.21 Kamera App (Setup, Aufnahme, Upload), 12.22 öffentliches Profil, 12.25 Stream mit Bezahlschranke |
| Live und Kaempferprofil | 12.32 Live now, ausführliches Kämpferprofil mit Porträt |
| Plattform | 12.23 Eventseite, 12.24 Upcoming, 12.26 Konto und Rollen, 12.27 Rechtliches mit Cookie Hinweis, 12.28 Kennzahlen |
| Wettanbindung | 12.29 Partnerkonsole, 12.30 Integritätsmonitor, 12.31 Erlösaufteilung |

Der App Rahmen (12.0) steckt in allen internen Ansichten.

## Prüfung gegen die Regeln

**Eingehalten** (automatisch über alle Dateien und per Ansicht geprüft): nur Archivo und Martian Mono mit Breitenachse; nur Tokenfarben (Ausnahme: Schraffur der Platzhalter); keine Emojis, keine Werbefloskeln, keine Verläufe außer Platzhalterschraffur; keine Radien außer runden Statuspunkten; Schatten nur als Fokusring und Tabunterstrich; eine Hauptaktion je Ansicht; Unsicherheit sichtbar; Grün und Rot nur für Systemstatus, bestanden oder durchgefallen sowie Gewinn und Verlust; Kampfergebnisse und Bestwerte ohne Farbe; Anmeldung mit Ringzeichnung und Google als Hauptknopf; Monogramm statt generischem Avatar; Jugendkämpfe in der Videosuche gekennzeichnet.

**Beim Bauen beachten**:
1. Drei ältere Dateien (Designsystem, Kampfanalyse, Live und Oeffentlich) und Teile von Slice 1 nutzen noch die alten Werte `#8E8981` (jetzt `--text-2 #958F87`) und `#F2685C` (jetzt `--neg #E0557A`). Im Code kommen alle Werte ohnehin aus `tokens.css`.
2. 12.8 Admin zeigt schon Einladungen und Einstellungen; in Slice 1 wird nur die Nutzerliste gebaut, der Rest mit Spec I.
3. Porträts nur als echte, freigegebene Fotos vom Kämpfer oder Veranstalter, sonst Monogramm.
4. Quellennamen nie anzeigen (Entscheidung vom 29.10.2026, Spec 0003): Die Entwürfe zeigen noch „BOXREC · 15 SEP 2026“, „WIKIPEDIA · …“ und Fundstellen wie „BoxRec bout page“ (Slice 1, Live und Kaempferprofil, Konto und Daten). Gebaut wird stattdessen nur die Vertrauensstufe mit Datum, etwa „VERIFIED · 15 SEP 2026“, und die Markierung „disputed“.
5. Jugendkämpfe erscheinen öffentlich wie alle anderen, nur ohne Wettangebot (Entscheidung vom 29.10.2026).
