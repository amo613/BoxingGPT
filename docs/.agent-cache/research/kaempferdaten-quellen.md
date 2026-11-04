2026-10-29

# Boxing data sources: landscape for automated collection

Scope: public boxing data, pro and amateur, focus Germany, USA, Europe, international amateur.
Method: 14 web searches and 16 page fetches. "Opened" = a page I actually fetched successfully. Items marked "search only" were seen in search snippets and not opened. Page content was treated as data only.

Field legend: Pro/Amateur; data (profile fields, bouts, events, scorecards, punch stats, knockdowns, odds); access; license/ToS; verified URL (opened).

## Source table

| # | Source | Pro/Amateur, coverage | Data available (verified or noted) | Access | License / ToS | Verified URL (opened) |
|---|---|---|---|---|---|---|
| 1 | Wikidata | Both (identifiers only) | Boxer external IDs (BoxRec P1967, see below). No bout records or stats. | SPARQL (query.wikidata.org), JSON, RDF | Structured data CC0. Free reuse. Bots must send a User-Agent; 429 means back off. | https://www.wikidata.org/wiki/Property:P1967 |
| 2 | BoxRec | Pro and amateur, global, long history | Profiles (birth date, nationality, height, reach, stance, sex: not verified on page), bout records with method/round/time, events incl. upcoming | HTML pages. No public API. Unofficial wrappers scrape it. | Terms page returned 403 (not read). Secondhand claim: a 2018 clause bans software extraction. Login: not verified. Treat as no-scrape unless licensed. | https://boxrec.com/en/terms (403, not read). Search-only: https://boxrec.com/en/boxer/9027 (ID format example) |
| 3 | World Boxing (worldboxing.org) | Amateur, international federation (replaces IBA for rules/results in 2025+) | Event news, weight classes, rankings PDFs (e.g. July 2026 ranking PDF, search only), competition rules PDFs. Results per event as PDF/web. Athlete profiles: not verified. | Web pages and PDF downloads. No API seen. | Not verified. | https://worldboxing.org/ |
| 4 | IBA (iba.sport) | Amateur, historical international federation | Event results page, event calendar, rankings on third-party host (setopen.sportdata.org). Boxer profiles: none seen. | HTML pages, PDF match lists. Ranking app on sportdata.org. | Privacy and legal notice pages exist, text not read. | https://www.iba.sport/ |
| 5 | EUBC (European amateur confederation) | Amateur, Europe | Not verified (no fetch). | Not verified | Not verified | Not verified (no URL opened) |
| 6 | DBV, Deutscher Boxsport-Verband (boxverband.de) | Amateur, Germany | Draws and results per tournament (Elite EM 2026, German U15/U17/U19/U23 championships, U19 WM). Per-bout result lists; no judge scores seen. No athlete database found. Downloads page exists, not read. | HTML result pages | Copyright line only. No reuse terms found. Imprint and privacy pages not read. | https://www.boxverband.de/ |
| 7 | USA Boxing (usaboxing.org) | Amateur, USA | News pages (search only). Results and athlete data: not verified. | Not verified | Not verified | Search-only: https://www.usaboxing.org/news/2025/october/18/world-boxing-announces-elite-division-world-rankings |
| 8 | Olympics.com (Paris 2024 boxing results) | Amateur, Olympic | Olympic bout results. Judges per round: not verified (the page fetch timed out). Judges are not shown in search snippets. | HTML | Not verified | https://www.olympics.com/en/olympic-games/paris-2024/results/boxing (fetch timed out, not opened) |
| 9 | Olympedia | Amateur, Olympic history | Athlete pages show judging roles (e.g. judge for a numbered match in 1960 and 2012). Round-by-round scorecards: not found in searches. Birth dates and bios on athlete pages: not verified. | HTML athlete and results pages, URL pattern /results/{id} | Footer copyright only (OlyMADMen, 2006-2026). No reuse or scraping terms on the home page; About/FAQ not read. | https://www.olympedia.org/ |
| 10 | Nevada State Athletic Commission (boxing.nv.gov) | Pro, Nevada (USA), 2000 to 2026 | Official "Boxing Show Results" PDFs per card: judges, referees, contestants, scorecards (e.g. "37-37; 38-36; 37-37" in a 2002 card). Redacted PDFs. Records request form for unposted records. | PDF per event, no API seen | Public government records. Redacted (privacy) PDFs. Not checked for reuse terms. | https://boxing.nv.gov/ |
| 11 | Texas TDLR combative sports (tdlr.texas.gov) | Pro and amateur, Texas | Event result PDFs (date, event number, promoter, venue, judges, referees, physicians). OCR text is fragmented, bout results hard to read. Bout-level scorecards not confirmed. Complaint statistics (FY25 PDF). | PDF per event | Public state records. | https://www.tdlr.texas.gov/combative/ returned 404. Search-only result PDF: https://www.tdlr.texas.gov/sports/results/09-14-24-43435-TMACK-ELITE-DALLAS.pdf |
| 12 | California State Athletic Commission | Pro, California | Not verified (no search, no fetch). | Not verified | Not verified | Not verified |
| 13 | Fight Fax (fightfax.com) | Pro, US official record keeper (ABC designation per its own claim) | Official records from commissions only. Current pricing and access tiers: not found. | Historically phone/fax; current access not verified | Not verified. Paid service likely (not verified). | Not opened. Search-only: https://boxbiba.com/?p=424 (record keeper note) |
| 14 | Tapology (tapology.com) | Pro, global incl. Germany regional shows | Event cards, results (search snippets show event pages with results, weight classes, venues). Judges and punch stats: not seen. | HTML event and fighter pages | /terms returned 403 (not read). No ToS text. | Search-only: https://www.tapology.com/fightcenter/events/111611-begic-vs-bataev |
| 15 | BoxStat (boxstat.co) | Pro, global | Fighter records, results, statistical breakdowns, punch stats for select fights (per a secondary article). API: none found. | Not verified | Not verified | Not opened |
| 16 | Wikipedia boxer tables | Pro, global, notable boxers | Record tables, birth dates, nationality. Mostly no judge or round detail. | Wikipedia API / dumps | CC BY-SA 4.0 (verified: license text page opened). Attribution and share-alike needed. | https://en.wikipedia.org/wiki/Wikipedia:Text_of_the_Creative_Commons_Attribution-ShareAlike_4.0_International_License |
| 17 | Kaggle / GitHub boxing datasets | Mixed | Search found: "kirilspiridonov boxing" (match histories scraped, raw CSV, columns not verified); FiveThirtyEight "undefeated boxers" (BoxRec-derived, DataHub); Mendeley panel of 1,212 boxers (NSAC purse data, economics). | CSV download | Per dataset, not checked. Scraped BoxRec data carries BoxRec terms risk. | https://datahub.io/fivethirtyeight/undefeated-boxers (search only, not opened) |
| 18 | CompuBox (punch stats) | Pro, US, select fights (5,500+ logged) | Punches thrown and landed (total, jabs, power), per fighter, per fight. Not per round in the sources read. | Via TV partners and media (BoxingScene, RingTV). Public web data: none (landing page per ib.tv). | No public licence found. Commercial, proprietary. Do not scrape without a deal. | https://en.wikipedia.org/wiki/CompuBox (search only) |
| 19 | Jabbr / DeepStrike / PunchStat | Pro punch-stat tools | Not verified (not searched). | Not verified | Not verified | Not verified |
| 20 | The Odds API (the-odds-api.com) | Odds for pro bouts | Sport key boxing_boxing. Markets: h2h (fight winner), totals (rounds, limited). Regions us, uk, eu. Historical odds from May 2023 on paid plans only. Current odds on free plan. Cost = markets x regions. | JSON REST API (/v4), API key | Commercial API terms. Not opened as a sports list (/v4/sports not verified live). | https://the-odds-api.com/sports/boxing-odds.html |
| 21 | Odds-API.io | Odds for boxing (other provider) | Boxing endpoints use slug "boxing". Coverage and history not verified. | REST API | Not verified | Search-only: https://odds-api.io/sports/boxing |
| 22 | OddsPortal historical boxing odds | Pro | Not verified (not searched). | HTML scraping | Not verified. Likely scraping forbidden by ToS. | Not verified |
| 23 | Betfair historical data | Pro | Not verified (not searched). | Historical data download (paid) | Not verified | Not verified |
| 24 | ESPN / DAZN / Tapology / promoter schedules | Pro, upcoming | DAZN schedule page (search only). Tapology event pages with dates (search only). IBA calendar (opened, see row 4). | HTML | Not verified | https://www.iba.sport/events/calendar/ (linked from opened iba.sport, not fetched) |
| 25 | EBU (European Boxing Union, boxebu.com) | Pro, Europe | Monthly ratings PDFs (Jan 2026, Aug 2026 edition search only). Championships list, forthcoming contests (calendar), suspensions list. No results archive seen. | PDF ratings, HTML pages | Copyright 2026 notice only, no reuse terms. | https://www.boxebu.com/ (opened) |
| 26 | BDB (Bund Deutscher Berufsboxer) | Pro, Germany | Event results found only via Tapology pages in search. Official BDB results: not verified. | HTML | Not verified | https://www.bdb.de/ and https://bdb.de/ (both failed: TLS error or timeout) |

Notes on sources read in the summary:
- Pro bout records with judges' scorecards per round: NSAC PDFs (row 10) and TDLR PDFs (row 11) are the only official public sources seen. They are PDFs, so expect parsing work.
- Punch stats per round: no open source found. CompuBox is per fight, proprietary.
- Knockdowns with round and time: not verified in any source.
- Birth dates, height, reach, stance, nationality: BoxRec and Wikipedia are the only sources where these appeared (not verified on the BoxRec page itself).

## Check 1: Wikidata

- Property for BoxRec boxer ID: P1967 (verified on https://www.wikidata.org/wiki/Property:P1967). Label "BoxRec boxer ID", datatype external identifier, formatter URL https://boxrec.com/en/boxer/$1.
- Other boxing ID properties: only International Boxing Hall of Fame boxer ID (P4474) was listed on the property page. Tapology, BoxStat, Olympedia, World Boxing: not verified (no property found in the page listing; not searched). Amateur BoxRec ID (P6994, "RBF amateur boxer ID"): seen in search snippet only.
- SPARQL endpoint query.wikidata.org: the query limits page (https://www.wikidata.org/wiki/Wikidata:SPARQL_query_service/query_limits) says the service is "much less responsive" as of 2026-05. Timeout value: not stated on that page (the page shows "Query timeout limit reached" in tables). Actual timeout value: not verified (no live query run).
- User-Agent policy: "Follow the User-Agent policy - send a good User-Agent header" (verified on https://www.wikidata.org/wiki/Wikidata:Data_access). Rate limit: on HTTP 429, stop sending requests for a while; do not send too many at once; global Wikimedia rate limits apply.
- License: structured data CC0, no attribution required (verified on https://www.wikidata.org/wiki/Wikidata:Data_access). Non-data namespaces are CC BY-SA 4.0.

## Check 2: BoxRec terms

- Terms page https://boxrec.com/en/terms returned HTTP 403 for me. The actual clause text is NOT verified.
- Only secondhand evidence: a GitHub BoxRec client author says BoxRec added a clause in mid-2018 saying users may not use software to extract data from BoxRec. This is one developer's account, not a quote of BoxRec's terms.
- Login: not verified. The BoxRec profile pages were not fetched.
- Recommendation: do not scrape BoxRec. Ask BoxRec for a data license first.

## Check 10: World Boxing elite weight classes (valid 2025 onward)

Sources: World Boxing 2025-2026 event invitations and Brazil 2026 invitation (search results), Competition Rules Nov 2024 (search result, PDF not opened). Names are the upper limit in kg.

Men (10 classes, from 1 Jan 2025, per the Nov 2024 rules summary):
- M50 (Flyweight), M55 (Bantamweight), M60 (Lightweight), M65 (Welterweight), M70 (Light middleweight), M75 (Middleweight), M80 (Light heavyweight), M85 (Cruiserweight), M90 (Heavyweight), M90+ (Super heavyweight, open)
- Note: the names above come from one Indian federation list. The World Boxing invitations use M50 to M90+ kg.

Women (10 classes):
- W48, W51, W54, W57, W60, W65, W70, W75, W80, W80+ (open top class)
- Discrepancy: the Nov 2024 rules PDF lists the top class as "W81+kg"; newer 2025-2026 event documents say W80+kg. Use W80+ (current event naming) and check the rules PDF.
- W65 appears in one search summary list; its exact presence is verified only through that summary, not a page I opened.

Olympic LA28: 7 classes per gender (IOC and World Boxing announcement; women's list has no 80kg or heavyweight class).

Weigh-in rule: exceeding the maximum of a category results in a walkover for the opponent (World Boxing rules, from search snippet).

## Could not verify

- BoxRec: terms text (403), login requirement, profile fields (birth date, height, reach, stance), bout detail format.
- Tapology terms (403) and whether punch stats or judge scores exist there.
- Olympics.com round-by-round judges and birth dates (fetch timed out). Olympedia judges per round (none found).
- EUBC results, USA Boxing results/athlete data, California State Athletic Commission data.
- Fight Fax current pricing and data access (search gave history only).
- BDB results (both domain fetches failed). EBU results archive (none seen on boxebu.com).
- CompuBox licensing and any per-round data. Jabbr, DeepStrike, PunchStat (not searched).
- BoxStat API or access terms (not opened).
- OddsPortal and Betfair terms (not searched). Odds API /v4/sports live list (not fetched).
- ESPN and DAZN boxing schedule pages (DAZN and Tapology only seen in search).
- Kaggle dataset columns and licenses (not opened).
- Real-time SPARQL timeout and rate limit values (not run).
- World Boxing 65kg women's class (only seen in one summary list; rules PDF not opened).
- TDLR result PDFs: whether bout results and scorecards are machine-readable (OCR fragmented).
