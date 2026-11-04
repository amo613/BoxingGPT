# Hooper Teardown — Grundlage für „Hooper fürs Boxen“

Stand: 26.10.2026. Quellen: hooper.gg (alle Sitemap-Seiten, `llms.txt`, `agents-md`), developer.hooper.gg (`openapi.json`, `llms-full.txt`), hub.hooper.gg (öffentlich ausgelieferte Source Maps), App Store / Play Store, Statuspage.
Nicht analysiert: das native Mobile-Binary (siehe [Offene Punkte](#10-offene-punkte)).

---

## 1. TL;DR

- **Produkt:** Handy auf Stativ → Spiel aufnehmen → Cloud-KI liefert pro Spieler Stats, Shot-Chart, Play-by-Play und automatisch geschnittene Highlight-Clips (vertikal für Social + horizontal). Danach Social-Layer: Gruppen, Leaderboards, Badges, Profile mit „Skill Ratings“.
- **Geschäft:** B2C-Abo (Free 2 h/Monat, Pro $11.99, Team $29.99) + **B2B-API** (Prepaid-Credits, $7.20 pro Videostunde Listenpreis) + Enterprise-Deals (SoftBank / Japan Basketball Association). Die B2C-Traction ist klein (Android 5K+ Downloads, iOS 56 Ratings) — der Wert liegt in Pipeline + B2B.
- **Kern-IP ist die Video-Pipeline**, nicht die App: Transcoding → Hoop/Court-Erkennung → Ball- & Spielertracking → Action Recognition (Wurfversuche finden) → Clip Inference (Treffer/Fehlwurf, Schütze, Position) → Spieler-Clustering (Trikotnummer oder Aussehen) → Highlight-Rendering.
- **Human-in-the-loop ist fester Teil des Produkts:** Nutzer „taggen sich selbst“ und verifizieren Clips („80 % verified“); Admins können Hoop/Court/Trikots manuell korrigieren und neu rechnen lassen.
- **Stack:** React Native (iOS+Android), React/CRA + MUI Web-Hub auf Vercel, Python/FastAPI-Backend auf Cloud Run, Firebase (Auth/Firestore/Storage), Google Cloud (GCS, Cloud Run GPU), Modal (GPU-Inference), Stripe, PostHog, Segment, Sentry, Mintlify-Docs, MCP-Server.
- **Firma:** 3–4 Personen, $750K von a16z speedrun, und eine Multi-Sport-Engine (Hooper, Spiker/Volleyball, Tiebreaker/Tennis). Ein Einstieg ins Boxen ist für sie jederzeit möglich.
- **Boxen-Markt:** Profi-/Broadcast-Segment besetzt (Jabbr, CompuBox/Combat IQ), Consumer-Kamera-Apps nur Solo und kurze Clips. **Lücke: ein Handy, zwei Kämpfer, Stats pro Kämpfer über ganze Runden + Social.** Hauptrisiko technisch: „gelandet vs. geblockt“ aus einer Kamera.

---

## 2. Produkt & Positionierung

Drei Zielgruppen-Säulen (= Website-Navigation):

| Säule | Zielgruppe | Kernversprechen |
|---|---|---|
| **Compete** | Pickup-Spieler, Freundesgruppen | Highlights + Stats, Gruppen-Chat, Gruppen- & globale Leaderboards, Gruppen-Mixtapes, Profil („Prove your game“) |
| **Improve** | Spieler im Training, Eltern, Trainer | Workout-Aufnahme, Wurfquoten ohne manuelles Loggen, Shot-Chart, Badges/Streaks, Drills taggen, Shooting-Challenges; „Live training“ (Noah Basketball) *coming soon* |
| **Organize** | Teams, Coaches, Camps, Ligen | Roster, Spielplan/RSVP, Saison-Stats, Videobibliothek, Web-Film-Room (Hub), Ligen/Turniere mit Tabellen, Spieler-Datenbank |
| **API & MCP** (neu) | Ligen, Verbände, Kamera-/Streaming-Plattformen (Veo, XBotGo), Camps | Video rein → Clips pro Spieler (nach Trikotnummer), jeder Wurf, Box Score raus; per Webhook |

Positionierungs-Claims: „A phone is all you need“, „Watch a 2 hour game in just 15 minutes“ (Dead-Time-Entfernung), „Your AI cameraman“ (Clip-Engine zentriert die Action), „the setup that used to cost thousands, for $29.99 a month“.

Social Proof: a16z speedrun (Investor), MIT Sloan Sports Analytics Conference, Drew Hanlen (NBA Skills Coach) Testimonial, JLIN NextGen Camp (Jeremy Lin), SoftBank Corp./JBA (Japan, 36 Spiele/Tag, ~90 % Stats-Genauigkeit).

Claimed Metrics: 1.000.000+ Würfe getrackt, 10.000+ Spiele, 30+ Länder, Genauigkeit „92 % mit empfohlenem Setup“.

Sprachen: EN + JA (Japan ist Fokusmarkt, inkl. LINE-Login und LINE-Sharing). JLIN-Seite auch auf Chinesisch.

---

## 3. Pricing & Monetarisierung

### B2C / Teams
| | Free | Pro | Team |
|---|---|---|---|
| Preis | $0 | $11.99/Monat | $29.99/Monat (≈ $2.50/Spieler) |
| Aufnahme-Kontingent | 2 h/Monat | 10 h/Monat | 10 h geteilt/Monat |
| Seats | 1 | 1 | unbegrenzt |
| Clips filtern (nach Spieler) | ✗ | ✓ | ✓ |
| Clips speichern | 5 | unbegrenzt | unbegrenzt |
| Gruppen-Stats | ✗ | ✓ | ✓ |
| Web-Hub | ✗ | ✓ | ✓ |
| Extra-Stunden | ✗ | kaufbar | kaufbar |

Im Hub per Paywall gesperrte Pro-Features (`ProFeatureDialog`): Spielerfilter, Downloads (Clips + volles Video), öffentlicher Share-Link (optional mit Passwort), Box Score als CSV, Audio-Notizen pro Wurf.
Pro bekommt außerdem „higher-quality clip inference“ und **Priority Processing**.

Zahlungen: Stripe (Web-Checkout, Customer Portal, Extra-Stunden-Checkout), Apple/Google IAP in der App. Weitere Hebel: Referral-Codes (`/referrals/...`), Free Trial, „Beta Reward“, Subscription-Typen `free | pro | beta`.

### B2B-API
- Prepaid-Credits in Cent, **sekundengenau** abgerechnet; Listenpreis **$7.20/Videostunde** ($0.002/s), $10 Startguthaben (~1 h 23 min).
- Hold beim Submit → Messung nach Download → Settle bei Erfolg / Void bei Fehler. Pricing-Codes senken den Satz pro Organisation.
- Self-Serve-API-Keys im Hub (`hk_prod_…` / `hk_stg_…`), Webhooks Stripe-kompatibel signiert (`Hooper-Signature`).

---

## 4. User Journey (App)

1. **Setup-Guide:** Handy auf Stativ ≥ 5 ft (~1,5 m), Blick Richtung Korb, Halbfeld aus einer von 3 empfohlenen Positionen; Vollfeld per Schwenk-Kamera oder **zwei synchronisierte Handys** (je ein Halbfeld → später als „Siblings“ verknüpft). Alternativ „Ground Mode“ (Handy an Wasserflasche gelehnt) – dann kein Shot-Chart und keine 2er/3er-Unterscheidung.
2. **Session konfigurieren:** Modus (Game / Practice / Shootaround), Typ (Solo, 1v1 … 5v5), Recording-Setup (Tripod / Ground), Kamera (Stationary / Panning), Court-Typ (HS, NCAA, FIBA, NBA …), Punktesystem (2+3 / 1+2 / nur 1er), Teams.
3. **Aufnehmen in der App oder Upload** (Fotomediathek, Dateien; XBotGo, Veo etc. unterstützt). Upload über WLAN, chunked/resumable direkt nach Google Cloud Storage; lokale Datei wird nach Backup gelöscht. Limits: 30 s bis 75 min pro Video (Hub), ≤ 1080p, ≤ 10 GB, MP4/MOV.
4. **Processing in der Cloud:** 10 min bis 2 h; Status `created → uploading → uploaded → waiting → processed → tagged → verified` (bzw. `error`). Push-Notification wenn fertig.
5. **Spieler bestätigen / sich selbst taggen:** Die KI hat Spieler als *Cluster* gruppiert (Crops jeder Aktion). Nutzer bestätigen den Roster („Confirm your player roster“) und verifizieren Clips („Verify clip tagging“); Fortschritt als „80 % verified“. Mit Roster + Trikotnummern geht das automatisch (Auto-Tag).
6. **Konsumieren:** Spielansicht mit Ergebnis, Tabs *Highlights / Stats / Play-by-Play*; Mixtapes („All makes“, „All misses“), Game Footage ohne Dead Time; Shot-Chart; Box Scores.
7. **Teilen & Wettbewerb:** Share-Sheet (Instagram, TikTok, YouTube, Messages), Gruppen-Leaderboards (PPG, Zeitraum), Head-to-Head, globaler Rank, Badges.

---

## 5. Feature-Inventar (aus Screenshots + Hub-Code)

**App-Navigation (Bottom Bar):** Home · Hoopers (Gruppen/Community) · ➕ (Aufnehmen) · Games · Profile.

**Spiel (Session)**
- Header: Ergebnis (z. B. 41–38), Datum, Filmer, Spieltyp, Stativ, Dauer, Verifizierungsgrad.
- „Edit stats & players“: Würfe manuell korrigieren (Treffer/Fehlwurf, 2/3 Punkte, Schütze), Würfe hinzufügen/ignorieren, Spieler umbenennen/zuordnen, Teams tauschen.
- Box Score pro Spieler: PTS, FG%, FG, 3P, 3P%, FT%; Assists, Rebounds.
- Play-by-Play: Zeit, Thumbnail, Spieler, 2pt/3pt, Make/Miss, Assist/Rebound.
- Highlight-Player: vertikal (Auto-Tracking-Crop) / horizontal, Filter (Makes/Misses, 2PT/3PT, Spieler), Minimap mit Wurfpositionen, Segment-Timeline, Clip-Navigation („13 / 54 clips“), Live-Scoreboard-Overlay, Abspielgeschwindigkeit.
- Audio-Notizen pro Wurf (Coach spricht ein, wird transkribiert) – aktuell per Feature-Flag ausgeblendet; „Starred“ Plays ebenfalls.
- Download-Center: einzelne Clips, Compilations, ZIP.
- Teilen: öffentlicher Link mit Passwort, eigenem Logo/Brand, Stats/Shot-Chart ausblendbar.

**Profil**
- Streak („773 days“), Refer-a-Friend, Time Played, Global Rank.
- **Skill Ratings** à la NBA 2K (2-Punkt-Wurf 69, 3-Punkt 33, Rebounding 82, Assists 19).
- Karriere-Stats (True Shooting %, eFG %, FG/3P/FT %, PPG, RPG, APG, getaggte Sessions, Court Time), Zeitraumfilter.
- Training-Bereich: Praxis-Shot-Chart nach Zonen, Trainings-Logs, „Next training milestone“.
- Mixtapes (automatisch + eigene).

**Gruppen („Hoopers“)** – z. B. Pickup-Gruppe: About, Mitglieder, Spiele nach Monat, Stats (Leaderboard nach PPG etc., Head-to-Head-Tabelle), Gruppen-Chat, Einladungen, Admins.

**Teams & Ligen** – Team mit Saison (z. B. „Winter 2025–2026“), Roster mit Nummer + Position, Follower, Spiele, Stats; Ligen mit Tabelle (W/L/T/PCT), Teams, Spielen; Competitions.

**Gamification (Badges)** – Meilensteine: 1./5./10./20./50./100. Spiel; 10/100/200 Buckets; 1./10./100./200./300./400 Rebounds; 1./10./100./200./400 Dimes (Assists); Wochen-Streaks 2/4/8/10/20; Trainings-Workouts 5/10/20/50/100; „Game Leader“: Top Scorer, Top Rebounder, Most Assists, Most Threes; Sonderbadge „Hooper Originals“.

**Account / Compliance** – Eltern-verwaltete Accounts für Minderjährige (Geburtsdatum, Eltern-E-Mail, Eltern-Freigabe), Username-Prüfung gegen „Protected Words“, Account-Löschung, Support-Cases, In-App-Feature-Requests, Onboarding-Touren im Hub, Nutzersegmente `player | coach | parent | league | other`.

**Hub (Web, Pro/Team)** – Film-Room: Spiele, Clips-Grid mit Download, Plays-Tabelle, Roster, Starred, Notes, Settings; Community (Teams, Gruppen, Competitions, Spieler-Stats); Billing; Developer-Bereich (API-Keys, Logs, Usage, Credits kaufen, Pricing-Code, Webhooks).

**Admin-Konsole (im selben Hub-Bundle)** – Dashboards (User/Sessions/Subscriptions über Zeit, Referrals, bezahlte Rechnungen, API-Nutzung pro Org), Queue-Monitoring (hängende Jobs), Session-Werkzeuge: Hoop/Court manuell annotieren oder überschreiben (`BoxAnnotator`, `CourtAnnotator`, „Annotate Paint“), FPS/Kamera/Modus ändern, Inference neu starten (Engine/Region/Modell wählen), Keyframes neu generieren, **Jersey Rescue** (Trikotnummern-Cluster nachträglich zusammenführen; dry-run/apply/undo), **Stat Sheets** (offizielle Anschreibebögen hochladen, abgleichen, bestätigen), Score annotieren, Session teilen/übertragen, Rechnungen erstatten, Organisationen & API-Konditionen verwalten.

---

## 6. Technische Architektur

```
 iOS / Android App (React Native)          Hub (React 18 + MUI, CRA, Vercel)        Partner (REST / MCP)
            │  Firebase Auth (Google, Apple*, E-Mail, LINE→Custom Token)              │ Bearer hk_prod_…
            ▼                                                                         ▼
     App-Backend (Python; REACT_APP_API_URL)  ◄──────────────►  Public API (api.hooper.gg / zeus.hooper.gg) + mcp.hooper.gg
            │  Firestore (Settings, Echtzeit), Firebase Storage                       │
            ▼                                                                         ▼
  Google Cloud Storage (resumable Uploads)  →  Job-Queues  →  GPU-Workers  →  JSONL-Artefakte + gerenderte Clips (CDN)
```
\* Apple Sign-In nicht direkt belegt (nur im nativen Binary sichtbar), ist für iOS-Apps mit Google-Login aber Pflicht.

| Schicht | Technologie | Beleg |
|---|---|---|
| Mobile | React Native (iOS 16+, Android), 152 MB | Bundle-ID `org.reactjs.native.example.Hooper` (RN-Template-Default nie umbenannt) |
| Web-Hub | React 18, TypeScript, CRA/Webpack, MUI + Emotion, react-router, axios, luxon | Source Maps |
| Marketing | ehemals Webflow-Export, jetzt Vite-Build auf Vercel; Docs auf Mintlify; Statuspage.io | HTML/Headers |
| Auth | Firebase Auth (Projekt `hooper-ac7b0`), Google, E-Mail/Passwort, LINE über Custom Token | `shared/firebase.ts`, `auth.tsx` |
| Daten | Firestore (Settings/Maintenance-Flag, vermutlich Chat/Echtzeit in der App) + eigene REST-API mit ~300 Endpunkten | `services.ts` |
| Storage | Google Cloud Storage, chunked resumable Upload direkt vom Client | `uploadUtils.ts`, API-Docs |
| Queues | `video-processing-queue`, `video-compression-queue`, `hoop-detection-queue`, `clip-inference-queue`, `app-notification-queue` | `constants.ts` |
| Inference | **Action Recognition auf Google Cloud Run** (Regionen „central“/„east“, prod/dev), **Clip Inference auf Modal** | `services.ts` (Kommentar: „Each stage supports exactly one cloud engine“) |
| Backend-Sprache | Python (`jobs/utils.py`, `jobs/jersey_rescue/plan.py`) | Code-Kommentare |
| Payments | Stripe (Checkout, Portal, Extra-Stunden), Apple/Google IAP | Endpunkte, Privacy Policy |
| Analytics | PostHog, Segment, Firebase/Google Analytics, Vercel Analytics + Speed Insights | Bundle |
| Monitoring | Sentry | Bundle |
| Statuspage-Komponenten | API, iOS, Inference, Mobile, Workers, Infrastructure | hooper.statuspage.io |

### 6.1 ML-Pipeline (rekonstruiert)

Aus API-Doku, Fehlercodes, Artefakten und Admin-Tools:

1. **Ingest & Normalisierung:** Download/Upload → ffprobe (Auflösung ≤ 1080p, Dauer messen → Billing) → Transcoding/Compression (Renditions 144p–1080p).
2. **Hoop-Detection** (eigene Queue): Bei `stationary` nur im oberen mittleren Bilddrittel gesucht (Annahme des App-Framings), bei `panning` im ganzen Bild. Fehler → `no_hoops`. Admin-Override per Bounding Box.
3. **Court-/Paint-Keypoints:** Fehler → `no_court`. Dient der Homographie Bild → Spielfeld (`shot_world_normed`, Minimap, 2er/3er). 3er-Stats werden **ausgeblendet statt geraten**, wenn die Linie nicht erkannt wurde. Admin kann Paint-Keypoints annotieren.
4. **Ball-Detection & Tracking** → Artefakt `balls.jsonl`; `keyFrameBallTs` pro Wurf.
5. **Spieler-Detection, Tracking & Clustering** → Artefakt `clusters.jsonl`. Identität entweder über **Trikotnummern-OCR** (`jerseys: auto` prüft 5 Frames, ob Nummern-Trikots getragen werden; Nummer muss bei ≥ 2 Aktionen gelesen werden) oder über **Aussehen** (Pickup). Teams per Trikotfarbe (`teamId`, Auto-Tag).
6. **Action Recognition** (Cloud Run) → `actions.jsonl`: findet Wurfversuche zeitlich (Start/Ende).
7. **Clip Inference** (Modal) pro gefundener Aktion: Make/Miss, Freiwurf, gefoult, 2/3 Punkte, Schütze/Assist/Rebound, Wurfposition, `excitement_score` (Ranking für Highlights/Mixtapes).
8. **Rendering:** Highlight pro Wurf (vertikal mit Auto-Crop, horizontal, Vorschaubild, mehrere Auflösungen), Full-Game-Video ohne Dead Time, Mixtapes, optional Branding (Cover 5 s + Logo-Overlay).
9. **Post-Processing durch Menschen:** Nutzer verifizieren/taggen; Edits werden gespeichert (`annotatedShotOutcome`, `annotatedShotType`, `annotatedIsTwoPoint` überschreiben Modellwerte); `runVersion` versioniert Neuberechnungen.

Zwei Pipeline-Generationen: `beta` (ältere Mehrstufen-Pipeline) und `flash` („single-pass pipeline“, gleiches Ausgabeformat). Es gibt einen `infer/preview`-Modus (schnelle Vorschau).

Betriebsdaten: Verarbeitung „Minuten bis eine Stunde“ (API) bzw. 10 min–2 h (FAQ); Turnierbetrieb 36 Spiele/Tag mit Ergebnissen am nächsten Morgen; Jobs ohne Rückmeldung werden nach 24 h als `timeout` abgeräumt.

### 6.2 Datenmodell (Kern)

| Entität | Wichtige Felder |
|---|---|
| **Session** | id, status, sessionMode, sessionType, numPlayers, cameraSetup, recordingSetup, courtType, pointSystem, hasJerseys, videoUrl/Renditions, videoFps/Width/Height, sessionLength, runVersion, processingProgress, verifiedPercent, teamNames/recordingTeam/opponentTeam, annotatedScore, groupId, recorderUserId, shareCode, webPassword, shareLogoUrl, locked, visible, errorReason, overrideHoopBoxes, overridePaintKeypoints, siblings (zweites Halbfeld) |
| **Shot** (`FBShotV`) | shotId, startTs, endTs, keyFrameBallTs, shotType (fieldgoal/freethrow), shotOutcome (0 pending / 1 make / 2 miss), isTwoPoint, shotIsFreeThrow, shotIsFouled, location (Bild), shotWorldPointNormed (Feld), scorerId, assisterId, rebounder, clusterId, ignore, annotated*-Overrides, excitement_score |
| **Cluster** (`FBClusterTagV`) | clusterId, clusterClass, teamId, jersey, userId / nameId / teamPlayerId (Zuordnung zu Account, Freitextname oder Roster-Spieler), ignore |
| **Tag** (`FBTagV`) | tagId, clusterId, actionId, shotId, tagImage (Crop), verified, invalid, ignore |
| **Highlight** (`FBHighlightV`) | highlightId, shotId, video (vertikal) / videoHorizontal, preview / previewHorizontal, visible, showInFeed, is_lowlight, is_manual |
| **Keyframe**, **AudioNote** (timestamp, audioUrl, content = Transkript, shotId, runVersion), **Mixtape** (auto/custom) | |
| **User** | username, firstName/lastName, userType, subscriptionType, dob, heightCm, parentEmail, language, loginProviders, tutorialsSeen, autoTag, individualGroup |
| **Group** (Pickup-Gruppe) / **Team** (mit Saison, Level, Roster, Stadt/Land) / **Competition** (Liga/Turnier) / **Organization** (API-Kunde mit Keys, Credits, Webhooks) | |

API-IDs sind präfixiert und stabil: `sess_`, `hl_`, `shot_`, `plr_`, `up_`, `evt_`.

---

## 7. Erkenntnisse zur Produktstrategie

1. **Dateneingabe = null Aufwand** ist das Versprechen. Alles, was die KI nicht sicher kann, wird **ausgeblendet** (3er-Stats ohne Linie) oder über einen leichtgewichtigen Verifizierungsschritt **an den Nutzer delegiert** (Selbst-Tagging). Das ist der Trick, mit dem ~90 % Modellgenauigkeit trotzdem ein brauchbares Produkt ergeben.
2. **Highlights sind der Wachstumsmotor**, Stats der Bindungsmotor: Vertikale Clips für TikTok/IG sind Share-Content (= Akquise), Leaderboards/Badges/Streaks halten Gruppen aktiv.
3. **Das Kontingent in Videostunden** ist die Monetarisierungseinheit, weil die GPU-Kosten pro Stunde Video anfallen. Free 2 h hält die Kosten im Griff.
4. **Der B2B-Pivot ist sichtbar:** API + MCP + Branding-Optionen + Veo-Integration + Verbandsdeals. Der Consumer-Markt allein trägt offensichtlich nicht.
5. **Setup-Strenge:** Hooper macht harte Annahmen zur Kameraposition (Korb oben mittig) und schreibt das in Onboarding und API fest. Das reduziert das ML-Problem stark.

---

## 8. Übertragung aufs Boxen (erste Zuordnung)

| Hooper (Basketball) | Boxen-Äquivalent | Anmerkung |
|---|---|---|
| Shot (Wurfversuch) | **Punch** (Schlag) bzw. **Exchange** (Schlagabtausch) | Viel höhere Ereignisdichte (Profi-Runde ~40–70 Schläge/Kämpfer) und deutlich kürzere Ereignisse (< 300 ms) → höhere FPS (60 fps) wahrscheinlich nötig |
| Make / Miss | **Landed / Missed / Blocked / Parried** | Schwerstes ML-Problem: Treffer vs. Deckung aus einer Kamera |
| 2 / 3 Punkte, Freiwurf | Schlagtyp **Jab, Cross, Hook, Uppercut** × Ziel **Kopf / Körper** × Hand **lead / rear**, Power vs. Jab | Entspricht CompuBox-Kategorien |
| Hoop-Detection | **Ring-/Matten-Detection** bzw. Sandsack/Pratzen-Detection | Ankerobjekt für Kamera-Kalibrierung |
| Court-Keypoints / Shot-Chart | **Ring-Keypoints** → Positionskarte (Ringmitte vs. Seile/Ecken, Ring-Generalship), **Treffer-Heatmap** am Körper | |
| Trikotnummer / Aussehen | **Ecke (rot/blau)**, Handschuh-/Hosenfarbe, Kopfschutz | Nur 2 Personen + Ringrichter → Clustering einfacher als 10 Spieler |
| session_mode game/practice/shootaround | **Bout (Kampf) / Sparring / Pratzen / Sandsack / Schattenboxen** | Solo-Modi brauchen keine Treffer-Erkennung, nur Schlagzählung + Typ + Tempo |
| session_type solo…5v5 | **solo / 1v1 (+ Trainer bei Pratzen)** | |
| court_type (NBA/FIBA…) | **Regelwerk**: Amateur/Olympisch (3×3), Profi (bis 12×3, 10-Point-Must), Kickboxen, Muay Thai, Frauen/Jugend-Rundenlängen | Bestimmt Rundenstruktur und Scoring |
| Box Score (PTS/FG%/REB/AST) | **Punch Stats**: thrown/landed/% gesamt, Jabs, Power Punches, pro Runde, Schläge pro Minute, Körper/Kopf-Verteilung, Defense (ausgewichen, geblockt), Output-Verlauf (Ermüdung) | |
| Quarter / Spielzeit | **Runden** + Pausen-Erkennung (Dead-Time-Removal = Pausen rausschneiden) | Runden-Erkennung ist ein eigenes Feature |
| Skill Ratings (2PT, 3PT, REB, AST) | Power, Speed/Output, Accuracy, Defense, Combinations, Cardio | |
| Badges (Buckets, Dimes, Streaks) | 1.000 Jabs, 100 gelandete Uppercuts, 10 Sparrings, Trainings-Streaks, „Round Winner“ | |
| Mixtapes „All makes“ | „Best combos“, „Clean shots landed“, „Knockdowns“ | `excitement_score` → Schlagwucht/Combo-Länge |
| Ligen / Turniere / Verbände (SoftBank/JBA) | **Boxgyms, Landesverbände (z. B. DBV), Amateur-Turniere, Promoter** | B2B-Analogie |
| Veo / XBotGo als Videoquelle | Livestream-/Kamera-Anbieter im Kampfsport | |

### Bekannte harte Probleme fürs Boxen
- **Okklusion:** zwei Kämpfer verdecken sich gegenseitig, die Schlaghand ist oft unsichtbar → Kamerawinkel und eventuell zwei Handys (wie Hoopers Vollfeld-Lösung) vorgeben.
- **Landed vs. geblockt** aus einer Perspektive ist die Kernschwierigkeit; Strategie wie Hooper: was unsicher ist, ehrlich als „thrown“ zählen und „landed“ erst mit hoher Konfidenz bzw. Nutzer-Verifikation ausweisen.
- **Motion Blur / FPS:** Schläge sind kürzer als ein Basketballwurf; 1080p@60 als Mindestanforderung prüfen.
- **Ringrichter** im Bild (dritte Person), Seile verdecken Beine, Käfig beim MMA.
- **Disziplinen** unterscheiden sich im Datenmodell (Kicks, Knie, Ellbogen, Clinch bei Muay Thai) → Schlag-Taxonomie von Anfang an erweiterbar anlegen.

---

## 9. Markt, Firma & Wettbewerb

Details mit Quellen: [hooper-company.md](hooper-company.md) und [boxing-landscape.md](boxing-landscape.md).

### 9.1 Die Firma hinter Hooper
- **Built Different AI Inc.** versteht sich als Multi-Sport-Studio: „Three sports. One engine.“ (different.gg). Hooper (Basketball), **Spiker (Volleyball, iOS seit 11.05.2026, gleiches RN-Template)**, Tiebreaker (Tennis, bisher nur Landingpage). → **Die Pipeline ist sportartübergreifend gebaut; ein Einstieg in Kampfsport ist jederzeit möglich.** Neue Apps unter ihrer App-Store-Developer-ID 999531121 beobachten.
- Winziges Team (3–4 Personen, Palo Alto/Mountain View): Mike Wu (Stanford CS PhD, ex Meta Computer Vision) und Steven Kang (Product).
- Finanzierung: bestätigt nur **a16z speedrun SR004, $750K** (SAFE, 2025). Keine Preisrunde bekannt.
- Zeitleiste: Show HN/Product Hunt Juli 2024 → Google Play Feb 2025 → App Store 18.02.2025 → v2.0 Dez 2025 → API/MCP 2026 → Japan-Turnier März 2026.
- Weitere Stack-Belege: Backend-Hosts (api, zeus, mcp, titan) auf **Google Cloud Run** mit **FastAPI**-Fehlerformat, Python-MCP-Server, `cdn.hooper.gg` = GCS-Bucket, eigener **FFmpegKit-Fork** in der App (Video-Verarbeitung auf dem Gerät), Algolia, Zendesk. Laut Gründern eigene Per-Frame-Detektoren plus leichte Videomodelle, trainiert auf 5.000+ h Footage. Spiker nennt Google Gemini im Store-Listing (für Hooper nicht belegt).
- Traction: Google Play 5K+ (~7.400) Installationen, 4,2★/48; iOS 4,75★/56 (Launch-Reviews wirken befreundet). Firmenweit „3M+ Plays, 1.000+ Stunden, 30+ Länder“, 38 % 30-Tage-Retention (laut speedrun).
- **Nutzerbeschwerden = unsere Chancen:** verpasste Würfe, verwechselte Spieler (v. a. bei XbotGo-Footage), viel manuelles Nacharbeiten, langsame Uploads, Abstürze, verlorene Aufnahmen, keine Defensiv-Stats, lange Verarbeitung („über Nacht“), keine Antworten des Entwicklers auf Reviews.

### 9.2 Wettbewerb im Boxen
| Segment | Player | Lage |
|---|---|---|
| Broadcast / Profi-B2B | **Jabbr (DeepStrike)**: $5M Seed Okt 2025, Live-Stats Usyk–Fury (TNT/DAZN), 250k gelabelte Schläge; **CompuBox** (manuell, 2 Tasten-Operatoren) + **Combat IQ** (3–4 TV-Kameras, Wetten) | Stark, aber Hardware/Multi-Kamera, Gym-Produkt nur Warteliste, kein Social-Layer. **Jabbr ist die Hauptgefahr**, falls sie in den Consumer-Markt gehen. |
| Wearables | Hykso (→ FightCamp, App seit 2017 tot), Corner ($14.99/Monat), StrikeTec | Stagniert; unabhängige Studie 2023: Messwerte korrelieren schlecht mit Laborwerten; können „gelandet“ nicht erkennen. |
| Handy ohne Kamera | PunchLab (Handy am Sandsack, 350k+ Downloads, ab $79.99/Jahr) | Nur Sandsack. |
| Handy-Kamera-Apps | JAB AI (4,7★/503), Punch AI, Boxing AI, Boxer AI, HitSmart, Stryk, FormMatch | Viele, aber flach: **eine Person, kurze Clips (30–90 s)**, kaum Zwei-Kämpfer-Stats. |

**Die Lücke:** Amateur-, Sparrings- und Vereinsboxer mit ihren Trainern, die **Zwei-Personen-Runden mit einem Handy auf dem Stativ** filmen und **pro Kämpfer** Stats (thrown/landed nach Typ, pro Runde) + vertikale Highlights + Gruppen/Leaderboards bekommen. Diese Kombination bietet niemand.

### 9.3 Technische Machbarkeit (Kurzfassung)
- **Machbar:** Schläge zählen und Typ klassifizieren mit kommerziell nutzbaren Open-Source-Bausteinen: RTMPose/RTMO oder ViTPose (Apache) für Pose, ByteTrack/BoT-SORT (MIT) für Tracking, PoseC3D (Apache) für Pose-basierte Aktionserkennung, ActionFormer/TriDet (MIT) oder E2E-Spot (BSD) für zeitliche Lokalisierung.
- **Lizenzfallen:** Ultralytics YOLO (AGPL ohne Kauflizenz), AlphaPose, Meta Sapiens, originales VideoMAE (non-commercial).
- **Hart:** landed vs. blocked vs. missed aus einer Kamera. Olympia-Studie: 49 % F1 mit einer statischen Kamera vs. 93 % mit 11 Kameras; selbst Experten stimmen bei „signifikanten“ Treffern kaum überein (ICC 0,16–0,44).
- **Daten:** Kein kommerziell lizenzierbarer Zwei-Kämpfer-Datensatz mit Treffer-Labels. Bester Datensatz (Olympic Boxing Punch Classification, Kaggle) ist non-commercial. → **Nutzer-Verifikation à la Hooper muss unsere Daten-Engine werden.**
- **FPS:** Faust 7–12 m/s, Kontakt ~20–30 ms → bei 30 fps 24–40 cm Bewegung pro Frame. **60 fps als Minimum**, 120 fps optional.
- **Identität:** Amateur-Regeln schreiben rote/blaue Handschuhe + Trikots nach Ecke vor (einfach); Sparring braucht Tap-to-Tag + Farb-Clustering.
- **Datenmodell:** versioniertes `Ruleset`; generisches `StrikeEvent` (Gliedmaße, Technik-Hierarchie → Jab/Power, Ziel, Outcome nullable, Wirkung, Konfidenz + Quelle Modell/Nutzer); `DefenseEvent`, `ClinchSegment`; Rundenwertung je Ruleset; Rolle + Eckenfarbe; Session-Typ bestimmt, welche Stats gültig sind.

---

## 10. Mobile-App (Android 4.3.6, XAPK)

Statisch analysiert (entpackt, Hermes-String-Tabelle, Dex-Strings, TFLite-Struktur); nichts ausgeführt. Ghidra war nicht nötig: Die App-Logik liegt im Hermes-Bytecode (v96), die eigenen nativen Module sind Java/Kotlin.

**Stack:** React Native + Hermes, Expo-Module + **EAS Updates (OTA)**, Redux Toolkit, React Navigation, Reanimated/Worklets, **react-native-vision-camera** (Frame Processors, Skia, Resize-Plugin, **TFLite-Plugin + GPU-Delegate**), OpenCV 4 (nativ), Firebase (Auth, Firestore, Messaging), PostHog (inkl. Surveys), Sentry, Giphy (Chat), Google Places (Spielorte), ExoPlayer/Media3, PDFium.

**On-Device-ML:** genau ein Modell: `hoop_model_640` (TFLite, float16 5,4 MB / float32 10,7 MB). Eingang 640×640×3, Ausgang `[1,300,6]` (Box, Score, Klasse, NMS eingebaut). Ein Ultralytics-YOLO-„nano“-Export über onnx2tf (vermutlich YOLO11n). Läuft während des Setups gedrosselt über `runAtTargetFps` als Frame Processor.

**Eigene native Module:**
- `PnPSolverPlugin`: OpenCV `solvePnP` (P3P/DLS) mit Kamera-Intrinsics (Brennweiten aus Camera2) → Kamerapose relativ zum Spielfeld (Paint-Ecken `PAINT_UPPER_LEFT/RIGHT`, Court-Projektion).
- `HooperUploadModule/Service`: nativer Hintergrund-Upload als Foreground-Service (resumable, „nur über WLAN“, Upload-Speedtest vorab).
- `HooperVideoUtils`: MediaCodec-Surface-Transcoding + Frame-Sampling (`sampleFrame(s)`).

**Aufnahme-Leitplanken (das Setup wird auf dem Gerät erzwungen):**
- „Position hoop in the box“ → „Hoop found, press start“; Fehlermeldungen „No hoops detected. Position the camera closer“, „More than 1 hoop detected“, „Hoops found outside of box“. → Das stellt sicher, dass die Server-Pipeline ihre Annahme „Korb oben mittig“ bekommt.
- Nur Querformat; 1080p; Upload-Validierung „only MP4 1080p and 30fps“ (60 fps-Option im UI, für Uploads abgelehnt).
- Akku-Mindeststand (Aufnahme stoppt + speichert), Speicher-Mindeststand, Bildschirm wird zum Akkusparen schwarz, Accelerometer/Gyroskop gegen Bewegung.

**Zusätzliche App-Features (nicht im Hub):** Feed mit Posts/Likes/Kommentaren, Freunde, Blockieren/Melden, Kinder-Accounts, Gruppen-/User-Leaderboards inkl. Vorschlägen, Badges, sichtbare **Queue-Position** während der Verarbeitung, Outage-Flags (`/outage/app`, `/outage/inference`), serverseitige Transkription (`/transcribe`), Clip-Trimmen, App-Store-Review-Prompt, Nutzungsbedingungs-Versionierung.

**Skill Ratings:** „Inspired by NBA 2K“, werden nach jedem Spiel inkrementell angepasst („the better or worse you perform, the more your ratings will change“), Kalibrierungsphase ≈ 10 Spiele → Elo-artiges Rating-System.

**Lehren für uns:**
1. Ein winziges On-Device-Modell, das nur das **Setup erzwingt**, macht die teure Server-Pipeline robuster und billiger. Fürs Boxen: Ring-/Pfosten-Detektor + Höhen-/Winkelcheck vor Aufnahmestart.
2. 30 fps reichen Hooper, für Schläge nicht (siehe 9.3). Unsere Pipeline muss 60 fps können; das verdoppelt Upload und Compute.
3. Upload-Zuverlässigkeit (nativer Hintergrund-Service, Resume, Speedtest) ist ein eigenes Engineering-Thema, und genau dort beschweren sich Hooper-Nutzer.

## 10b. Offene Punkte

- Genaue Server-Modellarchitekturen (welche Detektoren/Action-Modelle) sind nicht öffentlich. Die Pipeline-Stufen in 6.1 sind aus Schnittstellen rekonstruiert, nicht aus Modellgewichten.

## 11. Rechtliche Leitplanken

- Analysiert wurden ausschließlich öffentlich ausgelieferte Inhalte (Website, Docs, OpenAPI, Source Maps, Store-Seiten). Das ist Wettbewerbsanalyse.
- **Nicht übernehmen:** Code aus den Source Maps, Grafiken/Badges, Texte, Markenname/Branding, Modellgewichte. Konzepte, Feature-Ideen, Datenmodell-Muster und Preislogik sind frei, die konkrete Umsetzung muss eigenständig sein.
- Hoopers ToS untersagen voraussichtlich Reverse Engineering der App; vor einer Binary-Analyse prüfen.
