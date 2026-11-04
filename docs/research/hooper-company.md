# Hooper / Built Different AI Inc. — Company Research

Research date: 2026-10-26. Scope excludes what you already analyzed (website copy, current pricing, developer.hooper.gg API docs, llms.txt).

**Legend:** **[C]** confirmed in a primary source (company page, store listing, DNS/HTTP response, GitHub). **[S]** self-reported by the company or founders, not independently verified. **[I]** my inference from indirect signals. **[U]** uncertain or conflicting.

---

## 0. Executive summary

- **Hooper is one product of a multi-sport studio.** Built Different AI now calls itself a "sports-AI studio" and a "Vision AI Platform for Sports". It runs three products on "one engine": **Hooper** (basketball), **Spiker** (volleyball, iOS since May 2026) and **Tiebreaker** (tennis, web landing page only). [C] https://www.different.gg/ , https://www.linkedin.com/company/hooper-ai
- **The team is tiny.** It has two co-founders who were Yale roommates: **Mike Wu** (Stanford CS PhD, ML/CV) and **Steven Kang** (product). LinkedIn shows about 3–4 employees, and roughly three more people were tagged in posts. [C/S]
- **Funding is small.** The only confirmed investor is **a16z speedrun SR004**, at $750K per company on a post-money SAFE (Jan–Mar 2025). The company competed in the **≥$500K-funding** track at MIT SSAC 2026. No priced round has been found. [C]
- **Traction is modest, though the company's claims are large.** Google Play shows **5K+ installs** (embedded counter about 7.4K) with a 4.2★ rating from 48 reviews. The US App Store shows 4.75★ from **56 ratings**. Company claims are larger: "3M+ plays tracked, 1,000+ hours recorded, 30+ countries". [C/S]
- **The Japan push is the biggest strategic move.** The company calls itself the "official AI partner" of SoftBank Corp. (the JBA top partner). It filmed the **57th McDonald's National Mini-Basketball Tournament** (Keio Arena Tokyo, Mar 28–31 2026) at about **36 games/day using only smartphones**. It plans deployment to **30,000 JBA youth teams**. LINE Login is built into its web app. No SoftBank- or JBA-side press release was found. [S/C]
- **Stack:** React Native app, Python/FastAPI services on **Google Cloud Run**, GCS bucket CDN, Firebase Auth, Vercel React web apps, Mintlify docs, Statuspage, Segment, PostHog, Sentry, Algolia. GPU compute is likely on **RunPod** (a logo on the partner wall). **Google Gemini** is disclosed for Spiker's video analysis. [C/I]

---

## 1. Founders & team

### Mike Wu — Co-founder (technical lead)
| Item | Detail | Source / Status |
|---|---|---|
| Role | Co-founder, Hooper / Built Different AI | [C] https://speedrun.a16z.com/companies/hooper/mike-wu |
| Speedrun bio | "Prior: Stanford PhD, Sanas, Meta, Lattice Data" | [C] same |
| PhD | Stanford CS PhD, 2017–2022. Advisor: **Noah Goodman**. Thesis: *Extensions and Applications of Deep Probabilistic Inference for Generative Models*. Awards: AAAI'21 Outstanding Paper, EDM'22 Best Paper. NYT coverage of AI grading. | [C] https://www.linkedin.com/in/mike-h-wu/ ; thesis repo https://github.com/mhw32/thesis |
| Undergrad | Unnamed school, 2012–2016 on LinkedIn. Steven Kang says they were Yale roommates for 4 years, so this is **Yale**. | [I] https://speedrun.a16z.com/companies/hooper/steven-kang |
| Meta | Research Engineer, Computer Vision (Applied ML) group, Oct 2016–Sep 2017. Built infrastructure to train, deploy and scale image/video classifiers. | [S] (unverified profile) https://www.alphaxiv.org/@mike-wu |
| Lattice Data | Software engineer. Lattice was acquired by Apple in 2017. | [S] speedrun bio. Uplimit bio is now 404 (cited via search snippet). |
| Sanas | ML consultant, Jul 2022–Jan 2023. Transformer-based generative speech models (accent conversion). | [S] https://www.alphaxiv.org/@mike-wu |
| Web3 Analytic | Co-founder/CTO, Oct 2022–Jan 2024. He also did the "Macro Fellowship" (crypto) in 2022. | [S] alphaxiv; GitHub repos `macro-react-dapp`, `local-ethernauts` https://github.com/mhw32 |
| Pointable | **Chief Scientist, Feb 2024–Mar 2025** (LLM workflow platform, CEO Andrew Maas). This overlapped with the first year of Hooper, so Mike was likely full-time on Hooper only from about Mar 2025. | [S] alphaxiv; [I] on the full-time timing |
| Teaching | Co-taught "Data-Centric Deep Learning" (CoRise/Uplimit) with Andrew Maas | [C] https://github.com/mhw32/data-centric-deep-learning |
| HN identity | HN user **grub007** posted the Show HN and signs as mike@hooper.gg | [C] https://news.ycombinator.com/item?id=41062451 ; https://hacker-news.firebaseio.com/v0/user/grub007.json |
| CV interests | Forked **SAMURAI** (SAM-2-based zero-shot visual tracking) Dec 2024. Forked PyTorch-YOLOv3 (2019). Nov 2024 Show HN "SeeClickBuy" stitched **SAM-2 + Google Lens**. | [C] https://github.com/mhw32/samurai ; HN Algolia author_grub007 |

### Steven Kang — Co-founder (product / mobile)
| Item | Detail | Source / Status |
|---|---|---|
| Bio | "10 years of experience in product dev and management at early to late stage startups", most recently on **generative AI products at Attentive**. Self-taught coder who has built 3 mobile apps. Won a 2017 hackathon with Mike using CV sentiment tracking on video chats. | [S] https://speedrun.a16z.com/companies/hooper/steven-kang |
| Education | Yale University, 2012–2016. Another source says BA Economics. | [C] https://www.linkedin.com/in/stevenykang/ ; [U] https://me.sh/profile/steven-kang |
| Other role | PM at Rulai, Inc. (AI virtual assistant) | [U] https://me.sh/profile/steven-kang (AI-generated profile) |
| Location | Mountain View, CA | [C] LinkedIn |
| GitHub | `stevenkang12`. Forked react-native back in 2016, so long-time RN experience. | [C] https://github.com/stevenkang12 |
| Email | steven@hooper.gg | [C] Notion take-home page (below) |

**About "experts with backgrounds in leading tech companies" (FAQ):** this maps to Meta, Lattice Data/Apple, Sanas and Attentive. [I] FAQ quote: https://www.hooper.gg/faq

### Team size & other people
- a16z speedrun lists **3 employees**, founded **2024**, **Palo Alto**. [C] https://speedrun.a16z.com/companies/hooper
- The LinkedIn company page "Built Different AI" (linkedin.com/company/hooper-ai) shows 2–10 employees, **4 listed**, HQ Palo Alto, founded 2024, website different.gg, 382 followers. [C] https://www.linkedin.com/company/hooper-ai
- People tagged in the SoftBank LinkedIn post: **André Pereira, Victor Dias, Beno Inkart**. Their roles are unknown and I found no profiles. The names suggest Portuguese/Brazilian contractors or engineers. [S/U] https://www.linkedin.com/in/mike-h-wu/
- **Hiring signal:** On Dec 1 2025 the company published a full-stack take-home ("Video Transcoder Service"). Submissions go to mike@ and steven@hooper.gg. About 10 months earlier, Mike posted on LinkedIn that they were hiring. No ATS board exists (Ashby, Lever and Greenhouse slugs `hooper`, `hooper-ai`, `builtdifferent` etc. all return 404/not found). [C] https://github.com/hooper-ai/full-stack-take-home-project , https://hooper-ai.notion.site/Take-Home-Project-Full-Stack-2bcc5674762780f28449e6ef24bbb133
- **Location:**
  - Operations are Palo Alto / Mountain View. [C]
  - The legal and mailing address is **2261 Market St STE 10002, San Francisco, CA 94114**, from the privacy policy and Google Play. [C] https://www.hooper.gg/privacy-policy
  - That address is a common virtual-mailbox address. [I]
  - The Google Play developer phone number has a 703 (Northern Virginia) area code. [C] Google Play listing.
- **"EST." conflicts:** different.gg says "EST. 2025", speedrun says "Founded 2024", and the GitHub org `hooper-ai` was created **2023-08-06**. The App Store record id6458646707 also fits an app record created around mid-2023. Likely sequence: side project in 2023, company formed in 2024, studio rebrand in 2025. [U/I]

---

## 2. Funding

| Date | Event | Amount / Terms | Source / Status |
|---|---|---|---|
| Jan 6 – Mar 23, 2025 | **a16z speedrun SR004** (cohort of about 42, chosen from 6,000+ applicants) | **$750K per company, post-money SAFE** (SR004 terms. The $1M / "$500K for 10% + $500K follow-on" structure applies to SR005/SR006, not Hooper.) | [C] Hooper listed in SR004: https://speedrun.a16z.com/companies/hooper ; terms: https://startupintros.com/news/2025-03-18-a16z-speedrun-sr004 ; [S] Game Developer, via search snippet: https://gamedeveloper.com/business/a16z-games-offering-750k-investments-and-mentorship-through-speedrun-accelerator |
| Mar 6–7, 2026 | **MIT Sloan Sports Analytics Conference Startup Competition**. Built Different AI Inc. competed in the "**$500K or more in funding**" bracket. No 2026 winner was listed. | n/a | [C] https://www.sloansportsconference.com/startup-competition-trade-show |
| — | "Partners & backers" wall on different.gg: **SoftBank, a16z Speedrun, MIT Sloan SSAC, Google, RunPod, Stanford** | Google and RunPod are most likely startup-credit programs (Google for Startups Cloud / RunPod startup credits), not equity investors. SoftBank appears as a commercial partner, not a confirmed investor. | [C] logos at https://www.different.gg/ ; [I] on what they mean |

- **No Crunchbase, PitchBook or Tracxn profile was found** in search; Crunchbase returns 403. No priced seed round has been announced. [U]
- **Beware name collisions:**
  - "Hoopers" (Portugal, €2.1–2.3M seed, fan intelligence) is a different company.
  - "Built Different AI" on LinkedIn (Dubai, deal sourcing) is a different company.
  - William K. Hooper (Pillar Vision / Noah board) is unrelated.

---

## 3. Tech stack & infrastructure signals

### 3.1 Hosts, DNS and HTTP fingerprints (checked 2026-10-26 with dig and curl)
| Host | Resolves to | Fingerprint | Interpretation |
|---|---|---|---|
| `api.hooper.gg` | CNAME `ghs.googlehosted.com` | `server: Google Frontend`, `x-cloud-trace-context`. `/` returns `{"message":"Hooper Web Server","status":"running"}` and a 404 returns `{"detail":"Not Found"}` | **Google Cloud Run** custom-domain mapping [I, high confidence]. The 404 body is FastAPI's signature, so the service is Python **FastAPI** [I, high]. |
| `zeus.hooper.gg` | `ghs.googlehosted.com` | Same "Hooper Web Server" | A second Cloud Run service or environment (possibly API v2 or internal) [I] |
| `titan.hooper.gg` (**new, not in your list**) | `ghs.googlehosted.com` | Same "Hooper Web Server". It is `REACT_APP_API_URL` for hub.hooper.gg. | Backend for the web Hub and Admin console [C] |
| `mcp.hooper.gg` | `ghs.googlehosted.com` | `/` returns 404 text/plain. **`/mcp` returns `text/event-stream`** with ping `: ping - 2026-10-26 14:35:56.444252+00:00` | Live MCP server over SSE. The ping format is the **sse-starlette** default, so it is a Python MCP SDK / FastMCP server on Cloud Run [I, high] |
| `cdn.hooper.gg` | `34.111.222.57` (Google Cloud LB IP) | `x-guploader-customer: cloud-storage`, `via: 1.1 google`, 403 AccessDenied XML | **GCS bucket behind a Google external HTTPS load balancer**, likely Cloud CDN; objects need signed URLs [C/I] |
| `hub.hooper.gg` | Vercel | CRA React SPA ("Hooper Hub"). Web dashboard plus `/admin`. | [C] |
| `app.hooper.gg` | Vercel | CRA React SPA ("Someone shared something with you on Hooper"): share/deep-link viewer | [C] |
| `www.hooper.gg` | Vercel | **Vite** SPA. Before about Apr–Jun 2026 it was a **Webflow** site (Wayback). | [C] Wayback snapshots, e.g. https://web.archive.org/web/20260317100918/https://www.hooper.gg/ |
| `developer.hooper.gg` | `cname.mintlify.builders` | **Mintlify** docs | [C] |
| `status.hooper.gg` / `hooper.statuspage.io` | `stspg-customer.com` | **Atlassian Statuspage**, created 2024-03-21. Components: **API** ("Web server for Hooper API endpoints"), **Inference** ("AI infrastructure for video inference"), **Workers** ("Worker nodes to run video processing tasks"), **iOS**. Only the template incident exists. | [C] https://hooper.statuspage.io/api/v2/components.json |
| `api.spiker.gg`, `titan.spiker.gg` | `ghs.googlehosted.com` | `{"message":"Spiker Web Server","status":"running","docs":"/docs"}` | The same Cloud Run/FastAPI template is cloned per sport [C/I] |
| `different.gg`, `spiker.gg`, `tiebreaker.gg` | Vercel | Static sites | [C] |
| DNS TXT/MX | — | `firebase=hooper-ac7b0`; SPF includes `_spf.google.com`, `_spf.firebasemail.com`, `mail.zendesk.com`, `stspg-customer.com`; MX is Google Workspace; NS is Namecheap (`registrar-servers.com`) | Firebase project **hooper-ac7b0** (Auth emails), Google Workspace, **Zendesk** support desk [C] |

### 3.2 Web client SDKs (from public JS bundles of hub.hooper.gg / app.hooper.gg)
- **Firebase** JS SDK, project `hooper-ac7b0`: Auth plus the Storage SDK (default appspot bucket). [C]
- **Sentry** (`ingest.us.sentry.io`), **Segment** (analytics.js), **PostHog** (us.i.posthog.com), **GA4**, **Vercel Analytics/Speed Insights**, **reCAPTCHA Enterprise**, **Algolia** search. [C]
- UI: React (CRA), **MUI**, **styled-components**, axios, react-router v6. [C]
- **LINE Login** analytics events in the Hub: `LINE_LOGIN_CLICKED / CANCELLED / ERROR`. This confirms the LINE integration, which is clearly for the Japan market. [C]
- Hub/Admin route names reveal internal concepts:
  - billing: `/admin/billing/hour-credits`, `/admin/billing/groups/{id}/hour-credits` (grant hours to a group), `/admin/api-pricing-codes`, invoices
  - B2B: `/admin/organizations`
  - community: competitions, groups, teams, monthly leaderboards
  - growth: referrals
  - processing queue: `/admin/home/queue/jobs/unresolved`, so a job queue exists with manual resolution of failed jobs
  - content: `protected-words` (username filter)
  - stats: `/shots/batch/ignore` (shot-review UX), `/upload/initiate` (resumable upload start)

  So: **billing is metered in "recording hours"**, credits can be granted per group or org, and an ops person monitors unresolved jobs. [C] for the routes, [I] for the interpretation
- Hub env also has `REACT_APP_HOOPER_MCP_URL`, so the Hub talks to the MCP server. [C]

### 3.3 Mobile app
- iOS bundle id `org.reactjs.native.example.Hooper` (Spiker: `org.reactjs.native.example.Spiker`). These are default **React Native** template ids that were never renamed. [C] https://itunes.apple.com/lookup?id=6458646707
- Android package `com.builtdifferent.hooper`. [C]
- **They maintain their own fork of FFmpegKit for React Native** (`@hooper-ai/ffmpeg-kit-react-native` v1.0.12, FFmpeg 6.0, includes x264/x265). They created it 2025-03-27 after upstream arthenica/ffmpeg-kit was retired and archived, and added "hosted iOS frameworks and updated podspecs" in June 2025. All commits are by Mike Wu. This points to **on-device FFmpeg** (compress, transcode or segment before upload, and stitching clips). [C] https://github.com/hooper-ai/ffmpeg-kit-react-native ; [I] on usage
- App size is 152 MB on iOS, min iOS 16, localized EN + **JA**. [C]
- **No App Store or Play in-app purchases are listed**, while the privacy policy names **Stripe, Apple and Google** as payment processors. Paid plans are likely sold mostly via **Stripe on the web**. [I] https://www.hooper.gg/privacy-policy

### 3.4 Backend / ML pipeline signals
- **Take-home = a mini production pipeline:** "FastAPI server, Celery task queue/worker, Redis broker, FFmpeg, React, Docker Compose", up to 2 concurrent jobs, statuses QUEUED/PROCESSING/SUCCESS/ERRORED. It says: "Normally, this is where we would upload the file to cloud storage". The take-home shows screenshots of "Hooper's web app". [C] for the take-home contents. [I] that production uses FastAPI + a Celery-like queue + FFmpeg workers + GCS.
- **ML approach (founder, Jul 2024):**
  - "Baked our own image models that process each frame to detect objects. Then we added some lightweight video models to detect actions and tracking".
  - "We ended up having to collect our own data and train our own deep learning models for ball, players, court, actions, tracking".
  - Suggested YOLO, Segment Anything and Detectron as starting points.
  - About **92% highlight accuracy**; false positives on made shots were the main early issue.
  - **About 30 min processing per recording** then.

  [S] https://news.ycombinator.com/item?id=41062451
- **Product Hunt maker comment:** "built our own datasets and trained models in-house to handle mobile recording challenges like occlusion and camera angle". [S] https://www.producthunt.com/products/hooper-2
- **Training data:** "Hooper's engine was trained on **5,000+ hours** of footage" (LinkedIn post, about late 2025 / early 2026). [S] https://www.linkedin.com/in/mike-h-wu/
- **Gemini:** The Spiker App Store listing says it "uses artificial intelligence (including **Google's Gemini AI**) to analyze volleyball videos and generate highlights … not used to train AI models." [C] https://apps.apple.com/us/app/spiker-volleyball/id6759111553 . Hooper does not disclose Gemini. It probably uses custom CV models for shots/players plus possibly a VLM such as Gemini for newer sports or narrative features. [I/U]
- **Training-data policy differs between apps.** Hooper's privacy policy (Jun 6 2026) says uploaded content is used "to train and improve machine learning models" and video is retained until deletion is requested. Spiker says videos are *not* used for training. [C]
- **GPU compute:** A RunPod logo is on the partner wall and Statuspage has a separate "Inference" component. Likely split: GPU inference on **RunPod**, orchestration/API on Cloud Run, storage on GCS. [I]
- **Processing time now:** FAQ: "10 minutes to 2 hours, depending on the video's length". different.gg: "analysis comes back overnight". [S] https://www.hooper.gg/faq , https://www.different.gg/
- **Engineering blog, papers, talks:** none found for Hooper specifically. Mike's academic papers are on generative models, contrastive learning and education AI, not sports CV. [C, negative result]

---

## 4. Product history & milestones

| Date | Milestone | Source / Status |
|---|---|---|
| 2023-08-06 | GitHub org `hooper-ai` created ("Next level basketball analytics.", team@hooper.gg) | [C] https://api.github.com/orgs/hooper-ai |
| ~Jan 2024 | Building starts (about 6 months before the Jul 2024 launch), as a pickup-basketball side project ("who had the better jump shot") | [S] HN / Product Hunt |
| 2024-03-21 | Statuspage created (API/Inference/Workers/iOS) | [C] statuspage API |
| ~Apr–Jul 2024 | Closed beta, about 3 months | [S] HN |
| 2024-05-01 | First Wayback snapshot: Webflow waitlist site, Discord community, "© 2024 Hooper" | [C] https://web.archive.org/web/20240501231308/https://www.hooper.gg/ |
| **2024-07-24** | **Show HN** (124 points, 38 comments) and **Product Hunt** launch (173 upvotes, #12 of the day). Open beta via **TestFlight (iOS)** and Play Store (Android). | [C] https://news.ycombinator.com/item?id=41062451 , https://www.producthunt.com/products/hooper-2 |
| Jan 2025 | Site: "Now in open beta". Rookie free (1 game/month); **Pro $9.99/mo, free during beta**; 2-camera sync | [C] https://web.archive.org/web/20250116174844/https://www.hooper.gg/ |
| Jan 6 – Mar 23, 2025 | a16z speedrun SR004 | [C] |
| **2025-02-12** | Google Play listing date for `com.builtdifferent.hooper`. Android is now on v4.3.x, which implies earlier Android builds/tracks. | [C] Play page data; [I] on the earlier builds |
| **2025-02-18** | **iOS App Store public release v1.0** | [C] iTunes lookup |
| 2025-03-27 | Forked FFmpegKit RN (upstream retired) | [C] GitHub |
| Jun 2025 | Site: "Now live in the App Store!". Rookie free (1 hr/mo); Pro $9.99/mo (30 hrs/mo, career stats, medals), "free for a limited time"; pages "For camps / leagues / events" | [C] https://web.archive.org/web/20250620050729/https://www.hooper.gg/ |
| Jul–Aug 2025 | iOS 1.1.x series (frequent releases). Support for **JLIN NextGen Camp** (Jeremy Lin, AAPI college players, Palo Alto; Year 1 Aug 2025). | [C] App Store version history; [S] LinkedIn |
| 2025-09-18 | "Stealth Startup Spy" on X: "Mike W. comes out of stealth mode and debuts **@hooperaistats**" (the LinkedIn update). The web meta uses `@HooperApp`. | [C] https://x.com/StealthCoSpy/status/1968766983362466214 (date from tweet ID) |
| Oct–Dec 2025 | Site adds an EN/**JP** language switch. iOS 1.2.0 (Nov 15), **v2.0.1 (Dec 12, 2025)**, the major version. Take-home for hiring (Dec 1). | [C] Wayback 20251207; App Store |
| ~early 2026 | LinkedIn: "trained on 5,000+ hours… **1,000,000+ shots** from users in **30+ countries**… backed by a16z speedrun… hiring". #TechTourney at Stanford with StreetCode Academy & Shoe Palace (100+ kids). | [S] https://www.linkedin.com/in/mike-h-wu/ (relative dates, approximate) |
| Mar 2026 | Site redesign: "Home / Compete / Improve / Organize", "Record live or upload", team management, "1,000,000+ shots tracked, 10,000+ games processed, 30+ countries". Pricing: Free (10 h/mo) vs **Paid $11.99/mo (30 h/mo)**. Upload of existing video is supported. | [C] https://web.archive.org/web/20260317100918/https://www.hooper.gg/ |
| Mar 6–7, 2026 | MIT SSAC Startup Competition (≥$500K track) | [C] |
| **Mar 28–31, 2026** | **57th McDonald's National Mini-Basketball Tournament** (JBA, Keio Arena Tokyo; SoftBank is a sponsor). Hooper recorded it at "~36 games/day using only smartphones", generating highlights and team stats. | [S] LinkedIn (company + Mike). [C] for the tournament dates/venue and SoftBank as sponsor: https://www.japanbasketball.jp/wp-content/uploads/MINI2026_guideline.pdf |
| 2026 (exact date unknown) | **SoftBank Corp. partnership** announced: "official AI partner of SoftBank Corp. and the JBA" for youth basketball; plan to reach **30,000 JBA youth teams**. Context: SoftBank has been JBA/B.LEAGUE top partner since 2016 and runs its own "AI Smart Coach" and "MY試合記録" services. **No SoftBank or JBA press release mentioning Hooper was found.** | [S] https://www.different.gg/ , LinkedIn. [C] context: https://www.softbank.jp/corp/news/press/sbkk/2024/20240514_02 , https://www.softbank.jp/sbnews/entry/20251029_01 |
| 2026-05-01 | Independent YouTube review "Does AI Actually know Ball? Testing the HOOPER APP" (School of the SIKE!!, 420 views, Android user) | [C] https://www.youtube.com/watch?v=Ad61Ip7PsBA |
| **2026-05-11** | **Spiker: Volleyball** launched on iOS (v1.0.4 by May 31; uses Gemini; 1 rating) | [C] https://apps.apple.com/us/app/spiker-volleyball/id6759111553 |
| Jun 2026 | Marketing site migrated off Webflow to a Vite SPA. Privacy policy updated Jun 6 2026. | [C] Wayback 20260622; privacy policy |
| Jul 2026 | JLIN NextGen Camp Year 2 (live stats + highlights) | [S] LinkedIn company page |
| 2026 | "Hooper API and MCP are in the works" (Mike, LinkedIn), now live (mcp.hooper.gg SSE responds; developer docs on Mintlify). The API accepts **Veo recording links** as a source type. | [S] LinkedIn; [C] mcp.hooper.gg/mcp; Veo routing from developer docs (you already have these) |
| 2026-09-05 / 09-08 | Latest Android v4.3.6 / iOS **v2.1.6** | [C] stores |
| 2026 | Tiebreaker (tennis) landing page: "shot combos, rally trends, player identity" (no app in stores yet) | [C] https://www.tiebreaker.gg |

**Release cadence:** about 25 iOS releases from Jul 2025 to Sep 2026, every 1–3 weeks, all with notes "Feature enhancements and bug fixes". [C] https://apps.apple.com/us/app/hooper-basketball/id6458646707

### Noah Basketball connection
- The only evidence is hooper.gg/improve: "Coming soon — Live training … Hooper puts the power of Noah Basketball right in your pocket … real-time shot tracking". [C] https://www.hooper.gg/improve
- **Noah's site, blog and products pages do not mention Hooper.** Noah already has its own iPhone "HOOPS" app (arc/depth on straight-on shots). Noah also has a separate Japan distribution deal with "Sporta Japan". [C] https://www.noahbasketball.com/products , https://www.noahbasketball.com/blog
- Assessment: an **unannounced or in-progress partnership, licensing or white-label deal**. One possibility is that Hooper's phone CV powers live training for Noah, or that Noah's arc/depth engine comes into Hooper. Nothing dated or confirmed exists. The same /improve page carries a testimonial from **Drew Hanlen** (NBA skills coach). [U/I]

### Veo
- It is an **API input path** (Veo recording links are auto-routed). No consumer-app Veo import was found. Third-party directories list Veo as a *competitor or alternative*. [C] per your API docs; [U] for any deeper partnership.

---

## 5. User sentiment

### App Store (iOS)
- **US: 4.75★ from 56 ratings.** CA: 4.0 (5). AU: 2.0 (4). PH: 5.0 (5). JP: 5.0 (1). GB: none. [C] https://itunes.apple.com/lookup?id=6458646707&country=us (and other country codes)
- **The early reviews look like friends-and-family seeding.** Ten 5★ reviews arrived in launch week (Feb 18–26, 2025), all short and enthusiastic ("Calling all hoopers", "made my group chat actually have activity"). [I] Source: App Store RSS https://itunes.apple.com/us/rss/customerreviews/page=1/id=6458646707/sortby=mostrecent/json
- **Praises:**
  - Automatic highlights, including a "mobile-optimized portrait mode with ball-tracking" (5★, Jan 2026, v2.0.5).
  - Easy tagging; "THE app for pick up ball … some manual stuff … not perfect but no app is" (5★, Mar 2026).
  - Linking two half-court recordings works well; "Doesn't take too long to review/verify shots, rebounds and assists" (4★ CA, Oct 2025).
- **Complaints:**
  - "**Not really working. Does not differentiate players.** I have 47 clips marked to ref…" (1★ CA, Jun 2025, v1.0.8).
  - "Good idea. Poor execution … **missed so many shots** … still had to manually go through the whole game … uploaded video taken on the **XbotGo**" (2★ AU, Mar 2026, v2.0.8). Accuracy drops on footage from auto-tracking gimbals.
  - Feature requests: **Insta360 Flow 2 Pro** pairing to cover both ends (PH, Jan 2026).

### Google Play (Android) — `com.builtdifferent.hooper`
- **5K+ installs.** The page's embedded install counter shows **7,413**. [C] for 5K+; [I] for the embedded counter
- **4.2★ (4.16), 48 reviews.** Content rating Teen. Updated Sep 5 2026. Data safety: location, personal info and 3 more data types; encrypted in transit. [C] https://play.google.com/store/apps/details?id=com.builtdifferent.hooper&hl=en_US&gl=US
- **Complaints (2025-12 to 2026-10):**
  - **Upload speed:** "about 5 minutes to upload a 2 minute clip".
  - **Highlight quality:** it extracted only 2 of about 10 made shots, and a portrait auto-zoom crop missed the player (1★, Jul 2026).
  - **Data loss:** an error on "finish" lost the whole recorded game ("about to buy the membership") (1★, Jul 2026).
  - **Crashes:** on upload or video selection (4★, Jan and Apr 2026).
  - **Missed shots:** "would not detect most of the shots" (4★, Dec 2025); "missed plays don't get found… no way to identify steals… want defensive plays" (4★, Oct 2026).
  - **Game types:** request for more types, such as exhibition and tournament (5★, May 2026).
- **Praises:**
  - "Brilliant app for our rec pickup league. We used to manually edit our video clips and stats" (5★).
  - "Tracks everything and gives you a box score" (5★).
  - A basketball coach called it "sensational" (5★).
  - "great app that i found on **reddit**" (5★, Nov 2025). This suggests Reddit is an acquisition channel.
- **No developer replies were visible** on any review in either store. [C]

### Other channels
- **Hacker News (Jul 2024):** positive overall. Early feedback included needing **5 GB free storage**, an Android mic-permission flow that was hard to find, an over-aggressive profanity filter ("assist"), and requests for camera-roll export and defensive stats. [C] https://news.ycombinator.com/item?id=41062451
- **YouTube:**
  - Independent review (May 2026, 420 views): the Android user calls it a HomeCourt alternative for Android; title "Does AI actually know ball?"; verdict "It's a START… future looks bright". [C] https://www.youtube.com/watch?v=Ad61Ip7PsBA
  - Official channel: https://www.youtube.com/@HooperApp (stats not retrievable).
- **Instagram:** @thehooperapp, about 1,100 followers per a search snippet. [U] https://www.instagram.com/thehooperapp/
- **Reddit:** **could not be checked.** reddit.com is blocked for both the fetch and search tools here, and indexed search returned no threads. The Play review shows Reddit is a discovery channel. **Gap:** do a manual Reddit search (r/Basketball, r/BasketballTips, r/pickupbasketball, r/AppHookup) for "hooper app".
- **TikTok:** nothing indexed was found. [U]
- **Third-party estimate:** mwm.ai shows "<1k downloads" (US iPhone) and ranked outside the top 30 in US Free Sports. Low reliability. [U] https://mwm.ai/apps/hooper-basketball/6458646707

**Sentiment synthesis:**
- Core-loop love comes from pickup groups and rec leagues: auto box score, per-player vertical clips, group-chat virality.
- Recurring pain points:
  1. Missed shots and player-ID errors, especially from non-recommended setups (XbotGo, low angles). Ground mode loses the shot chart.
  2. Manual review/tagging is still required.
  3. Upload slowness and crashes.
  4. Lost recordings.
  5. No defensive stats (steals/blocks were promised in Jul 2024 and are still requested in Oct 2026).
- Small review volume overall: about 105 store ratings in total.

---

## 6. Traction metrics (public claims, newest first)

| Metric | Value | Where / when | Status |
|---|---|---|---|
| Plays tracked | **3M+** | different.gg (2026) | [S] https://www.different.gg/ |
| Hours recorded | **1,000+** | different.gg (2026) | [S] |
| Countries | **30+** | different.gg; hooper.gg (Mar 2026); LinkedIn | [S] |
| JBA rollout target | **30,000 youth teams** | Mike Wu, LinkedIn (SoftBank post) | [S] planned, not achieved |
| Tournament throughput | **~36 games/day**, smartphones only (57th McDonald's mini-basketball nationals) | LinkedIn company post | [S] |
| Shots tracked | **1,000,000+** | hooper.gg Mar 2026; LinkedIn (~early 2026) | [S] |
| Games processed | **10,000+** | hooper.gg Mar 2026 | [S] |
| Training footage | **5,000+ hours** | LinkedIn | [S] |
| Beta retention | **38% D30 vs 8% industry** | speedrun company page | [S] https://speedrun.a16z.com/companies/hooper |
| Accuracy | "92%" with recommended setup | hooper.gg FAQ, 2025–Mar 2026 (now "incredibly accurate") | [S] |
| Android installs | **5K+** (embedded counter ~7.4K) | Google Play, Oct 2026 | [C] |
| iOS ratings | 56 (US), ~71 across 6 storefronts | iTunes lookup, Oct 2026 | [C] |
| LinkedIn followers | 382 (company) / ~2K (Mike) | LinkedIn | [C] |
| Social proof | "Trusted by thousands" | hooper.gg | [S] |

**Consistency check:**
- "1,000+ hours recorded" vs "10,000+ games processed": many sessions must be short clips or shootarounds, or the units are counted differently.
- About 7.4K Android installs plus maybe a similar number on iOS fits "thousands" of users. It does not fit a large consumer base.
- The B2B/Japan deal is likely the main growth lever. [I]

---

## 7. Key takeaways for a boxing equivalent

These are inferences from the findings above.

1. **Small-team feasibility.** Two founders plus about 2–3 contractors shipped a consumer CV app, a web hub, an API and an MCP server, and two more sports in about 2 years on $750K. The playbook:
   - React Native app with on-device FFmpeg.
   - Python/FastAPI on Cloud Run.
   - GCS with signed-URL CDN.
   - Firebase Auth.
   - Rented GPUs (RunPod).
   - Vercel React web apps.
   - Off-the-shelf observability (Sentry, PostHog, Segment, Statuspage, Zendesk).
2. **The "one engine, many sports" strategy is live.** Spiker (volleyball) launched in May 2026 and leans on Gemini. They could move into combat sports. Watch for new store listings under developer id 999531121: https://apps.apple.com/us/developer/built-different-ai-inc/id999531121
3. **Metered "recording hours" plus org credit grants** is their billing primitive, and payments appear to go via Stripe/web rather than IAP.
4. **The weak spots users complain about** are where to differentiate:
   - accuracy on non-ideal footage
   - manual review burden
   - upload reliability, slow uploads and lost recordings
   - processing latency (10 min–2 h, "overnight")
   - missing defensive or advanced stats
   - no developer replies to reviews
5. **Distribution came via federations and partners**, not consumer growth: SoftBank/JBA in Japan, Jeremy Lin's camp, SSAC, Stanford community events. The boxing analogue would be gyms, amateur federations and promotions.

---

## 8. Open gaps / what could not be verified
- Reddit and TikTok threads: tool access was blocked, so these need manual checking.
- Any SoftBank- or JBA-side announcement, plus the date and terms of the partnership.
- Noah Basketball deal terms or timing.
- Funding beyond speedrun (SAFE size, angels, any 2026 seed). There is no Crunchbase/PitchBook data.
- Roles of André Pereira, Victor Dias and Beno Inkart.
- Whether Hooper itself (not just Spiker) uses Gemini or another VLM in production.
- Whether `zeus` is staging or a separate service. Note that `titan` serves the web hub.
