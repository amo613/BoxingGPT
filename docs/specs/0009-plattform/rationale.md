# 0009. Plattform: Begründung

## Context

Bis Slice 7 ist BoxingGPT intern: eingeladene Nutzer, keine öffentlichen Seiten. Slice 8 öffnet die Plattform für Fans, Kämpfer und Veranstalter. Fans sollen ohne Hürde hinein, Kämpfer ihr Profil übernehmen, Veranstalter Events mit Karte anlegen, und alles soll über Suchmaschinen auffindbar sein, auf Deutsch und Englisch.

Die Daten der Plattform stammen aus vielen Quellen mit Vertrauensstufen (Spec 0002, 0003); Herkunft bleibt intern. Eingaben von Kämpfern und Veranstaltern sind eine weitere Quelle, die zu den übrigen passen muss, statt sie zu überschreiben. Es gibt zehntausende Kämpfer, die meisten ohne Konto und viele ohne bekanntes Social Media Profil.

Der Projektinhaber hat festgelegt: Anmeldung mit Google, Apple und Code per Mail; Bestätigung über alle drei Wege (Nachweis, Social Media Code, Einladung durch Veranstalter), mit Teilnahmebestätigung durch die Kämpfer und neuen Kämpfern direkt durch den Veranstalter; Nutzungszahlen selbst zählen.

## Options considered

### Option 1: Rechte aus Bestätigungen, Eingaben als Angaben, öffentliche API mit fester Feldliste (gewählt)

**Pros**: ein Weg für alle Daten mit Vertrauensstufen und Prüfliste; Rechte immer an einen konkreten Kämpfer oder Veranstalter gebunden; „Quellen nur intern“ an einer Stelle prüfbar.
**Cons**: Eingaben brauchen den Umweg über Angaben und Auflöser; das Team prüft unklare Anträge.

### Option 2: Rollenfeld je Nutzer, Eingaben direkt in die Tabellen

**Pros**: schnell gebaut, einfach zu verstehen.
**Cons**: Eingaben überschreiben Daten höherer Stufe; Rolle „Kämpfer“ ohne Bezug, welcher; Widersprüche bleiben unentdeckt.

### Option 3: Eigene getrennte Profilwelt für Nutzer

Nutzerprofile und Events in eigenen Tabellen neben den Stammdaten, später zusammengeführt.

**Pros**: keine Gefahr für die Stammdaten.
**Cons**: doppelte Daten, doppelte Seiten, späteres Zusammenführen ist schwerer als ein gemeinsamer Weg von Anfang an.

## Rationale

Option 1 nutzt, was Spec 0002 und 0003 schon können: Angaben mit Quelle und Stufe, Auflöser, Abgleich, Prüfliste. Eingaben von Kämpfern und Veranstaltern sind damit nur zwei weitere Quellen, und amtliche Daten gewinnen weiterhin. Rechte aus bestätigten Ansprüchen machen jede Berechtigung nachvollziehbar. Die drei Wege zur Bestätigung folgen dem Projektinhaber; die Einladung durch einen bestätigten Veranstalter erreicht gerade die vielen Amateure ohne bekanntes Profil, und der Code bestätigt nur automatisch, wenn das Profil schon als Link des Kämpfers bekannt ist, damit niemand mit einem frischen Konto fremde Profile übernimmt.

Öffentliche Seiten laufen über eine eigene API mit fester Feldliste, weil sich nur so „Quellen nur intern“ mit einem Test beweisen lässt. Clerk verschickt die Einladungen und deckt alle Anmeldearten ab, deshalb kommt kein Maildienst dazu. Die Nutzung zählen wir in Postgres, wie gewünscht; bei der erwarteten Menge reicht Rechnen beim Lesen.

## Evidence

**Stand am 04.11.2026** (Prüfung im Web, Einzelheiten in `docs/.agent-cache/research/plattform-links.md`):
- Clerk: Apple als Anmeldung (in Produktion mit eigener Services ID, Schlüssel, Team ID); Zugriffsarten öffentlich, nur mit Einladung oder Warteliste, Bereiche nur für das Team prüft die App selbst. Anmeldung per Code und Einladungen mit `redirect_url` und Metadaten laut Suche vorhanden, Seiten nicht geöffnet.
- Next.js: Sitemap mit `generateSitemaps` für große Sitemaps, `opengraph-image` mit `ImageResponse`, `generateMetadata` mit `alternates.canonical` und `alternates.languages`.
- schema.org: `Person` und `SportsEvent`.

**Gegenprüfung durch ein zweites Modell** (04.11.2026, nur lesend): 25 Hinweise, alle übernommen, ohne neue Tabelle. Die wichtigsten:
- Interne Endpunkte verlangen standardmäßig `admin` oder `analyst`, neue Konten sind `fan` (vorher hätte ein Fan interne Daten lesen können).
- Einladungen bestätigen ein Profil nur automatisch, wenn der Veranstalter den Kämpfer selbst neu angelegt hat; sonst prüft ein Admin.
- Social Media Code nur in der Profilbeschreibung, nur auf fünf Plattformen, mit normalisiertem Abgleich, Ablaufzeit und Übergabe an die Admins.
- Zusammenführen nimmt Ansprüche und Anfragen mit; Regelwerk vom Veranstalter allein macht niemanden volljährig.
- Begrenzung der öffentlichen API ohne Bremse für den eigenen Seitenbau; API nur über das Web; Antworttypen mit Schnappschusstest.
- Zählung ohne Geheimnisse im Pfad, Empfangszeit statt Zeit des Browsers, Liveminuten entdoppelt.
- Fehlende Endpunkte ergänzt (eigene Angaben, Porträt, Ergebnis, Suche), Zustimmungen ohne Widersprüche, Löschen in fester Reihenfolge, Neuaufbau aller betroffenen Seiten, Clips nicht durch Seitenaufrufe.

## References

**Project sources**
- [Konzept](../../concept/boxinggpt-konzept.md), Abschnitte 9.4, 11, 12.2, 12.3
- [Spec 0001 Fundament](../0001-fundament/index.md): Clerk, `app_user`, signierte Adressen
- [Spec 0002 Domäne und Datenmodell](../0002-domaene-datenmodell/index.md): Angaben, Auflöser, Prüfliste, `adult_eligible`, Prüfpfad
- [Spec 0003 Kämpferdaten](../0003-kaempferdaten/index.md): Abgleich, Abruf, Quellen nur intern
- [Spec 0005 Statistik und Prognose](../0005-statistik-prognose/index.md): Rating, Profile, Prognose
- [Spec 0007 Liveprognose](../0007-liveprognose/index.md) und [Spec 0008 Livebetrieb](../0008-livebetrieb/index.md): Live now, Livesitzungen
- [design.md](../../design.md), Ansichten 12.22 bis 12.28, 12.32
- Installierte Skills: `clerk`, `clerk-setup`, `clerk-custom-ui`, `clerk-backend-api`, `nextjs-turbopack`, `vercel-react-best-practices`, `tailwind-design-system`

**Practices and standards**
- Feste Feldliste für öffentliche Antworten (Allowlist statt Weglassen)
- Begrenzung öffentlicher Endpunkte je Adresse
- Zustimmungen nur anhängen, nie ändern
- Server gerenderte Seiten mit zeitlichem und sofortigem Neuaufbau für Suchmaschinen

**Links** (am 04.11.2026 im Web geprüft)
- [Clerk: Apple als Anmeldung](https://clerk.com/docs/authentication/social-connections/apple)
- [Clerk: Zugriff beschränken (Registrierungsarten)](https://clerk.com/docs/guides/secure/restricting-access)
- [Next.js: sitemap.xml](https://nextjs.org/docs/app/api-reference/file-conventions/metadata/sitemap)
- [Next.js: `opengraph-image`](https://nextjs.org/docs/app/api-reference/file-conventions/metadata/opengraph-image)
- [Next.js: generateMetadata](https://nextjs.org/docs/app/api-reference/functions/generate-metadata)
- [schema.org: Person](https://schema.org/Person)
- [schema.org: SportsEvent](https://schema.org/SportsEvent)
