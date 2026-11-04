# "Hooper for Boxing": Competitor Landscape, Technical Feasibility, Discipline Rules

Research date: 2026-10-26. Every factual claim has a source link. Labels:

- **[claim]**: the company says this about itself; nobody has independently checked it.
- **[snippet]**: I saw this only in a search-result excerpt or a secondary summary, not on the full primary page.
- **[uncertain]**: sources disagree, or the item could not be checked.
- **Analysis:** my own reasoning or recommendation. It has no source and is labeled so it isn't mistaken for a sourced fact.

App Store prices are US listings as fetched on the research date. Version-history dates on App Store pages often leave out the year.

---

## 0. TL;DR

1. **The broadcast/pro tier is taken. The phone-first consumer tier for two-person bouts is not.** Jabbr (DeepStrike) is the strongest computer-vision player. It has broadcast use with TNT Sports and DAZN and a $5M / €4.3M seed round from October 2025. But it is built around its own multi-camera hardware, its gym product is waitlist-only, and it targets gyms, events and broadcasters ([jabbr.ai](https://jabbr.ai), [jabbr.ai/deepstrike](https://jabbr.ai/deepstrike), [Oresund Startups](https://oresundstartups.com/danish-ai-startup-jabbr-secures-over-e4m-to-from-reddit-co-founder-and-early-backers-of-figma/)). CompuBox is still humans pressing keys ([TNW](https://thenextweb.com/news/computer-vision-ai-can-cure-boxing-corruption)). Combat IQ uses 3-4 broadcast cameras and sells to broadcasters and betting companies ([Broadcast Now](https://broadcastnow.co.uk/production/combat-iq-brings-ai-based-real-time-insights-to-combat-sports/5181557.article)).
2. **Consumer "AI boxing" apps are crowded but shallow.** JAB AI, Punch AI, Boxing AI, Boxer AI, HitSmart, Stryk and FormMatch analyse **one person**, usually in short clips: Punch AI caps uploads at 30 s and JAB AI caps rounds at 90 s. None of their listings clearly promises per-fighter, two-person landed/thrown stats over full rounds from one tripod phone ([JAB AI](https://apps.apple.com/app/id6751054115), [Punch AI](https://apps.apple.com/us/app/punch-ai-boxing-coach/id6761316809), [HitSmart](https://apps.apple.com/us/app/hitsmart-ai-boxing-analysis/id6766178413)).
3. **Wearables have stalled.** Hykso pivoted into FightCamp, and its app was last updated in 2017. A 2023 independent study found that Corner, Hykso and StrikeTec data did not correlate strongly with gold-standard force and velocity measurements ([Hykso App Store](https://apps.apple.com/app/id1185727236), [JSCR 2023 abstract](https://lida.sport-iat.de/ta/Record/4084656?lng=en)).
4. **Feasibility:** counting thrown punches and classifying their type from one phone looks doable with today's open-source parts. Deciding **landed vs blocked vs missed** from a single camera is the hard, unsolved part. A single-static-camera Olympic study reached only **49% F1 on punch frames**, against **93% F1** for an 11-camera rig ([Stefański et al. 2024](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC11353713/), [multi-view study](https://lida.sport-iat.de/dbv/Record/4086172?lng=en)). Expert humans also disagree heavily on "significant" strikes: inter-rater ICC was 0.16-0.44 ([Rohner et al. 2024](https://publikationen.sulb.uni-saarland.de/bitstream/20.500.11880/39084/1/1-s2.0-S076515972400131X-main.pdf)).
5. **No large, commercially licensable, two-fighter, landed/blocked-labelled dataset exists.** The best one, the Olympic Boxing Punch Classification set on Kaggle, is labelled by referees but is **non-commercial only** ([Kaggle](https://www.kaggle.com/datasets/piotrstefaskiue/olympic-boxing-punch-classification-video-dataset)). Users tagging and correcting their own results, as Hooper does, would have to become the data engine.

---

## 1. Competitor landscape

### 1.1 Pro, broadcast and B2B analytics

#### Jabbr.ai: DeepStrike (Copenhagen)
- **What it does:** computer vision that produces per-boxer metrics. TNW reports 50 metrics, including punch count, impact, aggression and ring generalship ([TNW, Jun 2024](https://thenextweb.com/news/computer-vision-ai-can-cure-boxing-corruption)). The current DeepStrike page lists, for boxing: punches thrown, landed and high-impact; pressure and aggression; punch-quality and "power-commit" histograms; stance and balance; distance; and combination analysis. For MMA it lists strikes, takedowns, submission attempts and control time. It also offers **predicted round scores** with deductions for knockdowns and penalties ([jabbr.ai/deepstrike](https://jabbr.ai/deepstrike)).
- **Input:** cameras. TNW describes multiple cameras plus a new visualisation method to cope with occlusion, and a planned "Jabbr Cam" with three cameras and an integrated timer ([TNW](https://thenextweb.com/news/computer-vision-ai-can-cure-boxing-corruption)). DeepStrike now "runs on custom hardware" ([jabbr.ai/deepstrike](https://jabbr.ai/deepstrike)). An early 2023 article said it works on any video, smartphone footage included ([80.lv, Feb 2023](https://80.lv/articles/a-tech-startup-introduces-ai-for-combat-sports-analytics/)). **[uncertain]** I found no evidence that a phone-upload consumer path exists today.
- **Training data:** analysts labelled clips in slow motion. Jabbr cites more than 250,000 punches and about 20,000 hours of labelling **[claim]** ([TNW](https://thenextweb.com/news/computer-vision-ai-can-cure-boxing-corruption)).
- **Accuracy:** the CEO estimates 98-99% for punch detection and 95-99% for classification, depending on footage **[claim]** ([TNW](https://thenextweb.com/news/computer-vision-ai-can-cure-boxing-corruption)). Jabbr also says broadcast stats overstated Canelo's landed punches against Crawford **[claim]** ([jabbr.ai](https://jabbr.ai)).
- **Pricing and model:** for the Jabbr Cam, hardware sold at cost plus a subscription ([TNW](https://thenextweb.com/news/computer-vision-ai-can-cure-boxing-corruption)). The CEO talks of a "100x cost reduction" against traditional methods **[claim]** ([Oresund Startups](https://oresundstartups.com/danish-ai-startup-jabbr-secures-over-e4m-to-from-reddit-co-founder-and-early-backers-of-figma/)). Older directory listings mention a plan with up to 50 matches a month **[snippet] [uncertain]** ([techjockey](https://www.techjockey.com/us/detail/deepstrike)). No public price. The product is waitlist-only ([jabbr.ai](https://jabbr.ai)).
- **Target users:** broadcasters, events and gyms, "from gyms to global arenas" ([jabbr.ai](https://jabbr.ai)). It records and live-streams fights and sparring, with AI live scoring and overlays ([Oresund Startups](https://oresundstartups.com/danish-ai-startup-jabbr-secures-over-e4m-to-from-reddit-co-founder-and-early-backers-of-figma/)).
- **Traction and funding:**
  - Live stats for Usyk-Fury (May 2024) via TNT Sports, using cloud camera feeds ([TNW](https://thenextweb.com/news/computer-vision-ai-can-cure-boxing-corruption), [World Boxing News](https://www.worldboxingnews.com/?p=125884)). Stats reached DAZN and TNT Sports audiences ([Oresund Startups](https://oresundstartups.com/danish-ai-startup-jabbr-secures-over-e4m-to-from-reddit-co-founder-and-early-backers-of-figma/)).
  - Earlier round: about €685k / $750k ([ArcticStartup](https://arcticstartup.com/jabbr-raises-e685k/), [TNW](https://thenextweb.com/news/computer-vision-ai-can-cure-boxing-corruption)).
  - Seed round, October 2025: €4.3M / $5M, led by Buckley Ventures, with Seven Seven Six (Alexis Ohanian), John Zimmer and Andre Ward ([Oresund Startups](https://oresundstartups.com/danish-ai-startup-jabbr-secures-over-e4m-to-from-reddit-co-founder-and-early-backers-of-figma/), [jabbr.ai](https://jabbr.ai)). The money funds the first 300 DeepStrike systems **[snippet]** ([MAinsights](https://www.mainsights.io/ma-news/ai-sportstech-startup-jabbr-secures-usd-5m-to-advance-product-development)).
  - Research-paper finalist at MIT Sloan SSAC 2026 with "Interpretable Prediction and Large-Scale Analysis of Judging in Professional Boxing": 7,323 rounds of computer-vision stats mapped to judges' scores, "accuracy within the range of professional judges" ([SSAC](https://www.sloansportsconference.com/event/interpretable-prediction-and-large-scale-analysis-of-judging-in-professional-boxing), [jabbr.ai](https://jabbr.ai)).
- **Strengths:** the strongest technical team and labelled data in the space, broadcast credibility, and pro investors.
- **Weaknesses for our niche:** hardware-first; B2B and broadcast focus; gym product on a waitlist; no visible consumer social layer (groups, leaderboards, badges). Analysis: Jabbr is the most likely competitor to move down-market, so it is the main threat.

#### CompuBox (USA, since 1985)
- **What it does:** human operators count punches live. Each of two operators follows one fighter on a keypad with keys for jabs landed and missed and power punches landed and missed. Any non-jab counts as a "power punch." Canobbio has said that more categories (head/body, hook/uppercut) meant too many keys ([SI Vault, 2003](https://vault.si.com/vault/2003/10/06/what-is-compubox-every-punch-counts) **[snippet]**). About 50% of cards are counted from the TV feed rather than ringside ([The Ring](https://www.ringtv.com/504201-exclusive-compubox-counts-punches-tv-not-ringside-many-fights/) **[snippet]**).
- **Input:** human observers. Customers are TV networks such as HBO and ESPN ([Wikipedia](https://en.wikipedia.org/wiki/CompuBox) **[snippet]**). No public pricing.
- **2025:** partnership with Combat IQ, which adds "live data generation and AI" to CompuBox's 40-year database. The two companies are not merging ([BoxingScene, Jan 23 2025](https://www.boxingscene.com/compubox-and-combat-iq-announce-partnership--204820)).
- **Strengths:** brand and history. **Weaknesses:** manual work, a coarse taxonomy, possible bias ([TNW](https://thenextweb.com/news/computer-vision-ai-can-cure-boxing-corruption)).

#### Combat IQ (UK)
- **What it does:** computer vision with markerless motion tracking that fits a body mesh to each fighter. Early metrics included strike speed, accuracy, distance, kick height, clinch time and the body part each strike landed on. Inputs are **3-4 existing production cameras**. Data feeds broadcast graphics and live betting odds ([Broadcast Now, May 2023](https://broadcastnow.co.uk/production/combat-iq-brings-ai-based-real-time-insights-to-combat-sports/5181557.article)).
- **Traction:** CompuBox partnership ([BoxingScene](https://www.boxingscene.com/compubox-and-combat-iq-announce-partnership--204820)). A UFC partnership announced August 2024 is reported only by a non-independent outlet **[uncertain]** ([CoinGeek](https://coingeek.com/combat-iq-partners-with-ufc-a-block-dojo-success-story/)). UFC's officially announced AI partner is IBM (Nov 2024) ([AAP/Cision](https://www.aap.com.au/aapreleases/cision20241114ae56381)). CB Insights lists only $120K raised **[uncertain]** ([CB Insights](https://www.cbinsights.com/company/combat-iq)).
- **Target:** broadcasters, betting and leagues. Not a consumer product.

#### Others: B2B and pro
- **Fight Analytics:** combat-sports specialists plus "proprietary scouting models and software." Licensed data to Champion Gaming in 2022 **[snippet]** ([Newsfile](https://www.newsfilecorp.com/release/120118/Champion-Gaming-Enters-Licensing-Agreement-with-Fight-Analytics)). Seems to be analyst-driven rather than pure computer vision **[uncertain]**.
- **IBM x UFC:** "Official Global AI Partner" since Nov 2024, for in-fight insights ([AAP/Cision](https://www.aap.com.au/aapreleases/cision20241114ae56381)).
- **EzML "Combat Sports AI":** vendor claims on G2 only **[uncertain]** ([G2](https://www.g2.com/products/ezml/discuss)).
- **Sportlogiq** (the "Sportlogiq-style" reference): turns ordinary broadcast video into tracking and event data for hockey, soccer and football. Used by 97% of NHL teams; Teamworks acquired it in January 2026. It does not cover combat sports ([Sportlogiq tech](https://www.sportlogiq.com/technology/), [Broadcast Now](https://www.broadcastnow.co.uk/tech-innovation/teamworks-acquires-ai-sports-analytics-platform-sportlogiq/5212785.article)). Analysis: it shows that broadcast-only computer vision can grow into a large B2B data business.

### 1.2 Wearable sensors

| Product | Input | What it measures | Price | Status / traction | Evidence on accuracy |
|---|---|---|---|---|---|
| **Hykso**, later **FightCamp** | Wrist IMU (accelerometer and gyroscope, 1,000 Hz) with machine-learning punch typing ([UofT 2016](https://utoronto.ca/news/rio2016-olympic-boxers-strike-hard-help-u-t-engineering-alumnus)) | Volume, velocity, punch type ([App Store](https://apps.apple.com/app/id1185727236)) | — | Used by the Canadian and US Olympic teams in 2016 ([UofT](https://utoronto.ca/news/rio2016-olympic-boxers-strike-hard-help-u-t-engineering-alumnus)). App last updated 2017, rated 3.4 from 22 ratings ([App Store](https://apps.apple.com/app/id1185727236)). The company now operates as FightCamp **[snippet]** ([Preqin](https://www.preqin.com/data/profile/asset/hykso-inc-/434612)) | A user review says hooks and uppercuts are lumped together as "power punch" ([App Store](https://apps.apple.com/app/id1185727236)) |
| **FightCamp** | Punch trackers in the wraps, plus streamed classes | Count, speed, "power, precision" ([FightCamp](https://joinfightcamp.com/how-it-works)) | Bag $1,349 plus $39/month (2021) ([FOS](https://frontofficesports.com/article/connected-fitness-boxing-startup-fightcamp-raises-90m/)) | $90M round (June 2021, led by NEA and Connect Ventures), $98M raised in total; Tyson, Mayweather, GSP and Ngannou invested ([FOS](https://frontofficesports.com/article/connected-fitness-boxing-startup-fightcamp-raises-90m/)) | — |
| **Corner** | Sensors in wraps or wristbands | Count, speed, power, work rate, "KO Points"; premium straight vs power breakdown ([App Store](https://apps.apple.com/us/app/corner/id1401197238)) | $14.99/month, $35.99/quarter, $107.99/year ([App Store](https://apps.apple.com/us/app/corner/id1401197238)) | Rated 4.5 from 291 ratings. Also "Corner For Gyms" with live class leaderboards ([App Store](https://apps.apple.com/us/app/-/id1476168815)) | Creator claims about 98% detection **[claim]**. A reviewer's southpaw hook sometimes counted twice ([Boxing News 2019](https://boxingnewsonline.net/features/corner-the-new-technology-in-boxing-training/)) |
| **StrikeTec** | Sensor under the wraps or glove velcro | Speed, power, count, type and combinations, round-by-round ([fitness-gaming](https://www.fitness-gaming.com/news/fitness-and-sports/striketec-sensors-help-boxers-and-mma-fighters-improve-their-performance.html)) | — | Crowdfunded on Indiegogo; claims about 400 elite fighters used it **[claim]** ([gadgetsandwearables](https://gadgetsandwearables.com/2018/03/07/striketec/)) | See study below |
| **Move It gloves** | 6-axis sensors inside the gloves, "Move It Swift" app | Punches | — | Only marketplace listings found **[uncertain]** ([ricardo.ch](https://www.ricardo.ch/de/a/16oz-smart-boxhandschuhe-mit-motion-sensor-neu-und-ovp-1297408786/)) | — |
| **Jab Counter** (Apple Watch) | Watch IMU | Punch count | — | ([App Store](https://apps.apple.com/de/app/id6760536470)) | — |

**Independent validation of wearables:**
- **Force and velocity (Omcirk et al., JSCR 2023, 20 subjects):** "no strong correlations" with force-plate and 3D motion-capture data. Hykso velocity r = 0.68, StrikeTec r = 0.56. The authors conclude "none of these devices should be used" if you can't accept error ([abstract](https://lida.sport-iat.de/ta/Record/4084656?lng=en)).
- **Punch recognition (Sensors 2021, 21 boxers):** recognition was better in trained boxers and for straights than for hooks and uppercuts. Corner and Hykso were "viable" for punch count and type **[snippet]** ([PMC8123076](https://pmc.ncbi.nlm.nih.gov/articles/PMC8123076/)).
- Analysis: wearables can't tell landed from missed and can't see the opponent, and that is exactly where a camera adds value.

### 1.3 Phone apps without a camera
- **PunchLab:** the phone is strapped to the heavy bag and "motion-sensing tech" (the phone's own motion sensors) measures strikes. Rated 4.7 from 809 ratings; $17.99/month, $34.99/quarter, $79.99/year ([App Store](https://apps.apple.com/app/id1402134277)). More than 350k downloads in 70 countries, around 2021 **[snippet]**; €300k seed (2020) and about €840k round (end of 2021) ([LVenture](https://lventuregroup.com/en/the-home-fitness-startup-punchlab-closes-a-new-e-840k-investment-round/), [LVenture seed](https://lventuregroup.com/en/punchlab-the-app-that-turns-the-boxing-bag-into-an-interactive-device-raises-a-e300k-seed-round/)). Over 90% of customers are outside Italy, mostly in the US **[snippet]** ([Dealroom](https://app.dealroom.co/companies/punchlab)).
- **MyPunch:** pacing driven by the sound of punches, so audio-based **[snippet] [uncertain]**; the listing page returned 404 on fetch ([App Store](https://apps.apple.com/cd/app/mypunch/id6477765141)). Analysis: audio impact onsets are a cheap extra signal for spotting contact in phone video.

### 1.4 Phone-camera AI apps (closest to our product)

| App | Input | Strikes / metrics | Two-person bouts? | Price (US) | Traction |
|---|---|---|---|---|---|
| **JAB AI** (Prabhkirat Singh) | Live filming (round up to 90 s) **or** upload | Jab, cross, hook, uppercut, kicks, knees, elbows, teeps, level changes. Per-round score, graded replay, weekly leaderboards, shareable rank card, 10 martial arts | Sparring is a listed round type; two-person analysis isn't described **[uncertain]** | Weekly $4.99-6.99, monthly $12.99-19.99, yearly $34.99-79.99 | **4.7 from 503 ratings**, v1.0 on 2025-08-19, also on Google Play ([App Store](https://apps.apple.com/app/id6751054115), [Google Play](https://play.google.com/store/apps/details?id=com.limitnil.jabai&hl=en)) |
| **Punch AI** (Caleb Dickson) | Live computer vision of body and hands; upload **capped at 30 s** | Punches, head movement, pad accuracy, defense drills; boxing only | Not specified | $9.99/month, $59.99/year (the description says $6.99 / $39.99) **[uncertain]** | 4.5 from 19 ratings ([App Store](https://apps.apple.com/us/app/punch-ai-boxing-coach/id6761316809), [punchai.app](https://punchai.app/)) |
| **Boxing AI** (Usama Ali) | Records sessions | Voice coach, stance/movement/punch breakdown, punch counts, trends | No | $9.99/month, $59.99/year | 4.8 from 33 ratings ([App Store](https://apps.apple.com/us/app/boxing-ai/id6758942779)) |
| **Boxer AI** (Impact Development) | Live iPhone camera | Jab, cross, hook, uppercut; technique score | No | — | Released 2026-03-08 ([mwm.ai](https://mwm.ai/apps/boxer-ai/6759840821)) |
| **HitSmart** | **Upload only**: sparring, bag, mitts, shadowboxing, full fights | Jab, cross, hook, uppercut and body shots tallied; boxing, MMA, Muay Thai, kickboxing | Not stated | $9.99/month, $89.99/year, or credits (5 for $7.99, 15 for $19.99, 40 for $39.99) | 5.0 from 2 ratings ([App Store](https://apps.apple.com/us/app/hitsmart-ai-boxing-analysis/id6766178413)) |
| **Stryk** | Upload of bag, pads or sparring | Shot selection, combos, accuracy, head movement, footwork, conditioning, "Judge's Summary," ranks | Not stated | $9.99/month | 4.2 from 5 ratings ([App Store](https://apps.apple.com/app/id6759986003)) |
| **FormMatch** (web) | Uploaded sparring, phone recordings | 18 modules, skeletal tracking at 30 fps, combos, timing gaps; coach-review workflow | Not stated | Not public | Founder Brandon Diaz ([formmatch.ai](https://formmatch.ai/about)) |
| **Sparai** | Recorded video, pose with 33 landmarks | Technique score | No | — | **[snippet]** ([sparai.in](https://sparai.in/)) |

- **Market signal:** an iPhone AI boxing-coach app that detects punch types from the camera was listed for sale at $45k with $11,220 a year in revenue **[snippet]** ([Acquire](https://app.acquire.com/startup/17flxim54k-profitable-ai-boxing-coach-app-with-strong-early-revenue)). Analysis: solo camera coaching apps are cheap to build and earn little, so they won't defend a market by themselves.
- **Hobby and open-source examples:**
  - [MMA_Ai](https://github.com/Mhemd139/MMA_Ai): YOLO through the Roboflow API, plus a ResNet-50 landed/blocked classifier trained on only **62** labelled crops. No metrics; MIT license.
  - [ACM40960/Boxing](https://github.com/ACM40960/Boxing): real-time punch, block and stance analysis **[snippet]**.

### 1.5 Analog: Hooper (basketball)
Record with a phone, ideally on a tripod. The app tracks everyone (solo, 3v3, 5v5) and returns a full video, a clipped "interesting plays" cut, highlights and box stats per player ([Show HN](https://hn.svelte.dev/item/41062451)). Features include AI shot tracking for makes and misses, group leaderboards and AI-enhanced clips ([App Store](https://apps.apple.com/app/id6458646707)). It's built to work on an average phone and is a16z Speedrun-backed ([a16z Speedrun](https://speedrun.a16z.com/companies/hooper/mike-wu)). Funding amount unknown **[uncertain]**.

### 1.6 The gap a Hooper-style product would fill
Analysis, built on the evidence above:

| Need | Pro / B2B (Jabbr, Combat IQ, CompuBox) | Wearables | Solo camera apps | **Gap: Hooper for boxing** |
|---|---|---|---|---|
| One phone, no extra hardware | No: custom or multi-camera rigs | No: sensors | Yes | **Yes** |
| **Two fighters, stats for each** | Yes | One person only | No (single athlete, short clips) | **Yes** |
| Landed vs thrown, head vs body | Yes | No | Mostly "thrown" or pad hits | **Yes, with confidence scores** |
| Full rounds and round splits | Yes | Partly | 30-90 s clips | **Yes** |
| Auto vertical highlights for social | Planned (Jabbr) | No | Rank cards | **Yes** |
| Groups, leaderboards, badges | No | Gym leaderboards (Corner) | Some leaderboards (JAB AI) | **Yes** |
| Coach or team plan | Gyms (waitlist) | Gym mode | FormMatch coach tools | **Yes** |
| Price point | B2B / hardware | $100s plus subscription | $5-20 a month | Consumer subscription plus coach tier |

The open position is **amateur, sparring and club fighters, and their coaches, recording two-person rounds on one tripod phone**, getting per-fighter stats and clips and sharing them socially. Jabbr is closest on analytics but hardware- and B2B-led. Consumer apps are solo-training tools.

---

## 2. Technical feasibility: phone-video punch analytics

### 2.1 Public datasets

| Dataset | Content | Labels | Size | License / availability | Fit |
|---|---|---|---|---|---|
| **Olympic Boxing Punch Classification Video Dataset** (Stefański et al.) | Youth, cadet and junior league bouts, Szczyrk, Poland, 2021. **4 GoPros at 1080p 50 fps, one behind each corner** | **Licensed referees** labelled every frame with each punch's location and class: **head / body / block / miss × left / right hand** (8 classes). Faces blurred | About 3.3 GB labelled. A separate unlabelled set is about 13 GB of raw fights ([unlabelled](https://www.kaggle.com/datasets/piotrstefaskiue/olympic-boxing-video-dataset-unlabeled)) | **Non-commercial use only** ([Kaggle](https://www.kaggle.com/datasets/piotrstefaskiue/olympic-boxing-punch-classification-video-dataset)) | **The best match for landed/blocked/missed**, but it can't be used commercially without a separate licence. Analysis: ask the authors about a commercial licence. A Hugging Face derivative has 2,278 clips ([HF](https://huggingface.co/datasets/NealBeans/BoxingDataset/blob/main/README.md)) |
| **BoxingVI** (arXiv 2511.16524, Nov 2025) | 20 YouTube videos, 18 athletes. Mostly shadowboxing and bag work; sparring is mentioned. Fixed single camera | 6 punch types (jab, cross, lead/rear hook, lead/rear uppercut), start/end frames, 2D pose (AlphaPose) of the **main boxer only** | 6,915 clips (5,513 train / 1,402 val) | The repo holds YouTube links and timestamps; no license named ([arXiv](https://arxiv.org/html/2511.16524v1), [GitHub](https://github.com/Bikudebug/BoxingVI)) | Good for pre-training punch types; one person; YouTube copyright risk |
| **BoxMAC** (arXiv 2412.18204) | 15 professional boxers, 4 PTZ cameras, 25 fps | 13 classes: 6 punches plus stance, slip, block, guard, duck, clinch, none. **Multi-label for two boxers** | More than 60k frames, 2,314 clips. Best test accuracy 73.9% (ViT) | Release and license unclear **[uncertain]** ([arXiv](https://arxiv.org/html/2412.18204v1)) | Has defense and clinch classes |
| **3DCG synthetic boxing** (Watanabe & Kameda, icSPORTS 2024) | Simulated 3D-graphics bouts that annotate themselves | Punch type plus **hit judgement** from skeleton sequences | — | Paper ([SciTePress](https://scitepress.org/PublishedPapers/2024/130184)) | Synthetic data is one way to get hit labels |
| **MMA Fighter Detection** (Mendeley, Oct 2025) | 20 UFC fights, broadcast frames, standing exchanges only (clinch and ground left out) | Fighter bounding boxes (YOLOv8 format) | 5,106 images | **CC BY-NC-SA 4.0** ([Mendeley](https://data.mendeley.com/datasets/c456bnk8bm/1)) | Detector pre-training, non-commercial |
| **Roboflow Universe** | Small image sets: "Boxing Punching Detection," "Boxing-2" (CC BY 4.0), "Boxing Clean Punch Detection" (instance segmentation, CC BY 4.0), "Kick and punch object detection" | Boxes or masks | Small; one tutorial used only 239 images ([Roboflow blog](https://blog.roboflow.com/boxing-punch-detection-computer-vision/)) | Per project **[snippet]** ([brawlr](https://universe.roboflow.com/brawlr/boxing-punching-detection-up262), [Boxing-2](https://universe.roboflow.com/opencv-aj1ab/boxing-2), [clean punch](https://universe.roboflow.com/bss-6zunk/boxing-clean-punch-detection-instance-segmentation/dataset/), [kick/punch](https://universe.roboflow.com/georgebrown/kick-and-punch-object-detection/model/)) | Low value for temporal tasks |
| **Kaggle, other** | Muay Thai basic moves as MediaPipe keypoints (17 students, 1 s clips, **Apache-2.0**); boxing jab skeleton (license unknown); **smartPunch** smartwatch IMU (7,606 punches, 8 boxers, **CC BY 4.0**) | — | Small | ([Muay Thai](https://www.kaggle.com/datasets/gordonperera/muay-thai-basic-moves-mediapipe-keyoints), [jab skeleton](https://www.kaggle.com/datasets/denuwang/boxing-jab-skeleton-dataset), [smartPunch](https://www.kaggle.com/datasets/smartpunchteam/boxpunch-dataset)) | Minor |
| **Generic** | **Hi4D**: close human interaction, 20 pairs, more than 11k frames ([arXiv](https://arxiv.org/pdf/2303.15380)). **SportsMOT**: 240 sequences of basketball, volleyball and football; CC BY-NC 4.0 per a third-party catalog **[uncertain]** ([ICCV](https://openaccess.thecvf.com/content/ICCV2023/html/Cui_SportsMOT_A_Large_Multi-Object_Tracking_Dataset_in_Multiple_Sports_Scenes_ICCV_2023_paper.html), [Dataset Ninja](https://datasetninja.com/sports-mot)). **FineAction**: 103k instances ([arXiv](https://ar5iv.labs.arxiv.org/html/2105.11107)) | — | — | — | Benchmarks for the hard parts, not boxing labels |

Analysis: no dataset is all of commercial, two-fighter, landed/blocked-labelled, phone-angle and large. The data plan has to rely on (a) data collected and licensed by us (partner gyms; consent included), (b) user tagging and corrections turned into labels, as Hooper does, and (c) research data for internal benchmarking only, where the licence allows.

### 2.2 Papers on punch detection and classification

| Work | Setup | Method | Result |
|---|---|---|---|
| Stefański, Kozak & Jach, *Entropy* 2024 ([PMC](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC11353713/)) | **One static camera**, Olympic boxing | Distance between boxers flags "clashes," then a CNN classifies each frame | 95% balanced accuracy, but **F1 only 49% on punch frames** (97% on non-punch frames) |
| Stefański et al., ICCCI 2023: "Classification of Punches in Olympic Boxing Using Static RGB Cameras" (cited on [Kaggle](https://www.kaggle.com/datasets/piotrstefaskiue/olympic-boxing-punch-classification-video-dataset)) | Same data | RGB classification | Not checked **[uncertain]** |
| Multi-view elite boxing ([LIDA record](https://lida.sport-iat.de/dbv/Record/4086172?lng=en)) | **11 synchronised cameras, 60 fps, 1080p**, 21 rounds **[snippet for the camera details]** | 2D pose for both boxers, triangulated to 3D, then a temporal CNN plus LSTM gives a hit probability per frame; 2,508 impact frames labelled | **93.2% accuracy, 93.3% F1**; auto-builds a clip playlist per boxer |
| Watanabe & Kameda 2024 ([SciTePress](https://scitepress.org/PublishedPapers/2024/130184)) | Synthetic 3D graphics | Skeleton time series for type plus hit | Qualitative only. ST-GCN++ backbone **[snippet, uncertain]** |
| BoxingVI 2025 ([arXiv](https://arxiv.org/html/2511.16524v1)) | One camera | Dataset; RGB plus pose | No baselines in the HTML version |
| BoxMAC 2024 ([arXiv](https://arxiv.org/html/2412.18204v1)) | 4 PTZ cameras | Per-frame image models (VGG, ResNet, ViT) and ConvLSTM | Up to 73.9% test accuracy |
| Manoharan et al., PLOS One 2025 ([PDF](https://researchonline.ljmu.ac.uk/id/eprint/26330/1/pone.0322490.pdf)) | Upper-limb kinematics | Active learning (query by committee) | 92.33% / 94.56% accuracy **[snippet]** |
| Poon, PhD thesis, ECU 2024 ([ECU](https://ro.ecu.edu.au/theses/2860)) | Human observers, single vs multi-camera, with and without headguards | Reliability study | Inter-observer κ: single camera 0.46-0.56, multi-camera 0.23-0.43. Disagreement 15-34% (single) vs 4-15% (multi). **Occlusion level correlated strongly with how hard a punch was to assess.** Headguards lowered reliability |

**Human ground truth is noisy too:**
- **Kickboxing (WAKO 2019, 29 bouts):** total punches and kicks reach ICC 0.88-0.99, but "significant" strikes drop to 0.16-0.44 between raters ([Rohner et al. 2024](https://publikationen.sulb.uni-saarland.de/bitstream/20.500.11880/39084/1/1-s2.0-S076515972400131X-main.pdf)).
- **Amateur boxing template:** inter-observer agreement ranged from 33% to 100% across indicators ([Thomson et al. 2013](https://chesterrep.openrepository.com/handle/10034/335797)).

Analysis: treat thrown counts and punch type as the dependable layer. Present landed and "clean" as probabilistic estimates, and benchmark against several human labellers rather than one "truth."

### 2.3 Open-source building blocks
Licences come from the GitHub API on 2026-10-26 unless another link is given.

| Stage | Option | Licence | Key numbers |
|---|---|---|---|
| 2D pose, top-down | **RTMPose** (MMPose) | Apache-2.0 ([mmpose](https://github.com/open-mmlab/mmpose)) | RTMPose-m 75.8 AP on COCO at 90+ FPS on an i7 CPU; **RTMPose-s 72.2 AP at 70+ FPS on a Snapdragon 865** ([arXiv](https://arxiv.org/pdf/2303.07399)) |
| 2D pose, one-stage, crowds | **RTMO** (MMPose) | Apache-2.0 | RTMO-l 74.8 AP on COCO at 141 FPS (V100); **CrowdPose 73.2 AP** ([CVPR 2024](https://openaccess.thecvf.com/content/CVPR2024/html/Lu_RTMO_Towards_High-Performance_One-Stage_Real-Time_Multi-Person_Pose_Estimation_CVPR_2024_paper.html)) |
| 2D pose, high accuracy | **ViTPose / ViTPose++** | Apache-2.0 ([repo](https://github.com/ViTAE-Transformer/ViTPose)) | 80.9 AP on COCO test-dev; 81.1 in later README **[uncertain]** ([arXiv](https://arxiv.org/pdf/2204.12484v3)) |
| Detection and pose | **Ultralytics YOLO11-pose** | **AGPL-3.0, or a paid Enterprise licence** ([HF card](https://huggingface.co/Ultralytics/YOLO11/blob/6adfddbf6be0deb88f7add0d1e8b7be5b80c2564/README.md)) | Analysis: AGPL obligations matter for a closed SaaS; budget for the licence or use RTMDet/RTMO |
| Avoid for commercial use | AlphaPose (non-commercial research licence), Meta **Sapiens** (CC BY-NC 4.0) | ([AlphaPose](https://github.com/MVIG-SJTU/AlphaPose), [Sapiens](https://github.com/facebookresearch/sapiens)) | Note: BoxingVI's keypoints were made with AlphaPose |
| On-device helper | MediaPipe | Apache-2.0 ([repo](https://github.com/google-ai-edge/mediapipe)) | Fine for live solo-mode previews |
| Tracking | **ByteTrack** | MIT | MOT17: 80.3 MOTA / 77.3 IDF1 / 63.1 HOTA at 30 FPS ([GitHub](https://github.com/ifzhang/ByteTrack), [ECCV](https://www.ecva.net/papers/eccv_2022/papers_ECCV/html/315_ECCV_2022_paper.php)) |
| Tracking with ReID | **BoT-SORT** | MIT | Camera-motion compensation plus ReID; MOT17: 80.5 MOTA / 80.2 IDF1 / 65.0 HOTA ([arXiv](https://arxiv.org/pdf/2206.14651)) |
| Sports tracking insight | SportsMOT / MixSort | — | In sports, **association is the main challenge** because players look similar and move fast ([ICCV 2023](https://openaccess.thecvf.com/content/ICCV2023/html/Cui_SportsMOT_A_Large_Multi-Object_Tracking_Dataset_in_Multiple_Sports_Scenes_ICCV_2023_paper.html)) |
| Masks and refinement | SAM 2 | Apache-2.0 ([repo](https://github.com/facebookresearch/sam2)) | Analysis: separate fighters in a clinch; cut-outs for highlight reframing |
| Glue | roboflow/supervision | MIT ([repo](https://github.com/roboflow/supervision)) | — |
| Skeleton action recognition | **PoseC3D** (PYSKL / MMAction2) | Apache-2.0 ([PYSKL](https://github.com/kennymckormick/pyskl), [MMAction2](https://github.com/open-mmlab/mmaction2)) | Heatmap-volume input, claimed more robust to pose noise than GCNs, and handles several people at no extra cost ([CVPR 2022](https://openaccess.thecvf.com/content/CVPR2022/html/Duan_Revisiting_Skeleton-Based_Action_Recognition_CVPR_2022_paper.html)) |
| RGB video backbone | **VideoMAE V2** | MIT for the repo ([repo](https://github.com/OpenGVLab/VideoMAEv2)); **the original VideoMAE repo is CC BY-NC 4.0** ([repo](https://github.com/MCG-NJU/VideoMAE)) | Strong results on AVA detection ([arXiv](https://arxiv.org/pdf/2303.16727)). **[uncertain]** check the weight licences |
| RGB two-pathway | **SlowFast** (PySlowFast) | Apache-2.0 ([repo](https://github.com/facebookresearch/SlowFast)) | AVA 29.8 / 30.7 mAP ([arXiv](https://arxiv.org/pdf/1812.03982)) |
| Temporal action localization | **ActionFormer** | MIT ([repo](https://github.com/happyharrycn/actionformer_release)) | 71.0 mAP at 0.5 on THUMOS14 ([ECCV](https://www.ecva.net/papers/eccv_2022/papers_ECCV/html/7278_ECCV_2022_paper.php)) |
| Temporal action localization | **TriDet** | MIT ([repo](https://github.com/sssste/TriDet)) | 69.3 avg mAP on THUMOS14, with lower latency than the prior best ([arXiv](https://arxiv.org/abs/2303.07347v2)) |
| Frame-precise event spotting | **E2E-Spot** | BSD-3 ([repo](https://github.com/jhong93/spot)) | Built for precise, fine-grained sports events; trains on one GPU ([ECCV](https://www.ecva.net/papers/eccv_2022/papers_ECCV/html/3387_ECCV_2022_paper.php)). Analysis: a natural fit for "punch impact frame" spotting |
| Recent sports TAL | Fine-Badminton / decoupled spatio-temporal adapter (2026) | — | 27,597 stroke actions across 29 types ([arXiv](https://arxiv.org/pdf/2605.23355)). The closest analogue to punch-type localization |

**A Hooper-to-boxing pipeline.** Analysis; the parts are cited above.

| Hooper stage | Boxing equivalent |
|---|---|
| Transcode | Normalise to H.264/HEVC at a fixed fps; keep the original fps. Find round boundaries from bell/timer audio or user input |
| Action recognition finds shot attempts | **Strike spotting:** pose-based (PoseC3D) and RGB-based (VideoMAE V2 features with ActionFormer, TriDet or E2E-Spot) produce events with attacker, hand, technique, and start/impact/end frames |
| Clip inference (make/miss, court location) | **Outcome model:** landed / blocked-parried / missed, plus head/body target, run on crops around the target. Inputs: glove-to-target pose geometry, opponent's head snap or recoil, and optionally the **audio impact onset** |
| Ball and hoop detection | Glove and head/torso detection plus pose; ring/cage corners for ring-control metrics |
| Player clustering by appearance or jersey number | **Fighter identity:** exactly 2 fighters; drop the referee, coach and spectators. Cluster by glove, trunk and top colour; ReID through clinches |
| User tags themselves | The same. **Corrections become training labels** (the data engine) |
| Highlights | Rank by detected impact, knockdowns and flurries. **9:16 auto-reframe** on the pair's centroid |

### 2.4 Known hard problems

1. **Two fighters hiding each other (clinch, body work, inside fighting).** Jabbr says a landed punch can be hidden and scored as a miss, which is why it uses several cameras ([TNW](https://thenextweb.com/news/computer-vision-ai-can-cure-boxing-corruption)). Human observers using one camera are less consistent with themselves, and occlusion drives difficulty ([Poon 2024](https://ro.ecu.edu.au/theses/2860)). Monocular 3D pose methods "are not robust enough" under strong person-to-person occlusion ([Hi4D](https://arxiv.org/pdf/2303.15380)). BoxingVI lists frequent occlusions and interacting participants as open problems ([arXiv](https://arxiv.org/html/2511.16524v1)).
2. **Landed vs blocked vs missed.** This is the gap between single-camera and multi-camera results: 49% F1 on punch frames for one static camera ([Entropy 2024](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC11353713/)) against 93% F1 for 11 cameras ([LIDA](https://lida.sport-iat.de/dbv/Record/4086172?lng=en)). Humans disagree as well ([Rohner 2024](https://publikationen.sulb.uni-saarland.de/bitstream/20.500.11880/39084/1/1-s2.0-S076515972400131X-main.pdf)). Analysis: present "landed" with a confidence score, let users confirm highlights, and calibrate per camera angle.
3. **Motion blur and frame rate.**
   - Peak fist speed is about **7.2 m/s** for an elite lead straight ([PMC9798280](https://pmc.ncbi.nlm.nih.gov/articles/PMC9798280/)) and about **12 m/s** for an amateur lead hook ([2018 study](https://ideas.repec.org/a/taf/rpanxx/v18y2018i5p835-854.html)).
   - Glove-target contact lasts about **0.02-0.03 s** **[snippet]** ([Applied Sciences 2024](https://doaj.org/article/fad80e58159d43328d1b8fb6ef73695e)).
   - Analysis (arithmetic): the fist moves about **24-40 cm per frame at 30 fps**, 12-20 cm at 60 fps, 6-10 cm at 120 fps and 3-5 cm at 240 fps. A contact of 20-30 ms covers **at most about 1 frame at 30 fps** (33 ms per frame), 1-2 frames at 60 fps and 2-4 frames at 120 fps.
   - The iPhone 17 rear camera records 4K at 24/25/30/60 fps and 1080p slow motion at 120/240 fps ([Apple](https://www.apple.com/ie/iphone-17/specs/)).
   - Analysis: default to **1080p60 or 4K60**; offer 120 fps for pads and bag; warn about dim gyms, where slower shutter speeds increase blur.
4. **Telling the fighters apart.**
   - **Amateur/Olympic boxing requires red or blue gloves and singlets by corner** ([NBC Olympics](https://nbcolympics.com/post/10341), [Ontario rules](https://www.ontario.ca/document/amateur-combative-sport-rules-boxing/part-iv-competition-requirements)). WBC Amateur also allows blue/green vs red/gold **[snippet]** ([WBC Amateur 2026](https://wbcboxing.com/amateur/esp/wp-content/uploads/2025/10/WBC-AMATEUR-RULES-UPDATED-2026.pdf)). That makes identity in amateur bouts much easier.
   - Pro bouts and sparring have no such rule (I found none). Analysis: gym sparring often means similar gloves and clothes, so add a pre-round "tap your fighter" step, glove/trunk colour clustering, and ReID after clinches.
   - Sports tracking generally fails at **association** when players look alike ([SportsMOT](https://openaccess.thecvf.com/content/ICCV2023/html/Cui_SportsMOT_A_Large_Multi-Object_Tracking_Dataset_in_Multiple_Sports_Scenes_ICCV_2023_paper.html)).
   - The referee is a third person to filter out. Analysis: use role classification (clothing, position, no gloves).
5. **Camera angles, ropes and cage.** Pro and B2B systems use 3-4 cameras or more ([Combat IQ](https://broadcastnow.co.uk/production/combat-iq-brings-ai-based-real-time-insights-to-combat-sports/5181557.article), [TNW/Jabbr](https://thenextweb.com/news/computer-vision-ai-can-cure-boxing-corruption)). The Olympic dataset placed cameras behind each corner ([Kaggle](https://www.kaggle.com/datasets/piotrstefaskiue/olympic-boxing-punch-classification-video-dataset)). The UFC detection dataset leaves out clinch and ground scenes entirely ([Mendeley](https://data.mendeley.com/datasets/c456bnk8bm/1)). Analysis: with one phone, fighters circle, so for half the time one fighter's punches face away from the camera. Ropes and cage mesh add occlusion and confuse detectors. Mitigations: an elevated tripod at the corner, guidance in the app, per-frame "visibility" confidence, and an optional **two-phone mode** later.
6. **Headgear** lowers human scoring reliability ([Poon 2024](https://ro.ecu.edu.au/theses/2860)). Women's Olympic boxing requires it ([NBC Olympics](https://nbcolympics.com/post/10341)). Analysis: expect lower accuracy on head/body and landed calls in sparring with headgear.
7. **Training modes are a different problem.** BoxingVI is mostly shadowboxing and bag work from one fixed camera ([arXiv](https://arxiv.org/html/2511.16524v1)). Analysis: bag, shadowboxing and pads are single-actor and much easier, so launch there for stats with solid accuracy. On pads, the holder isn't an opponent; the target is the pad.

**Bottom line on feasibility (analysis):**
- **Easy to medium:** solo modes (counts, type, rate) and two-person thrown counts, rate and type per round on one camera.
- **Medium to hard:** head vs body; identity in sparring where both fighters look alike.
- **Hard:** landed vs blocked from one camera, which needs your own data and confidence-scored UI.
- **Very hard:** clinch-heavy Muay Thai and MMA ground work.

---

## 3. Discipline differences that affect the data model

### 3.1 Rules summary

| Aspect | Amateur / Olympic (World Boxing) | Pro boxing (ABC Unified) | Kickboxing (WAKO; ABC kickboxing; Glory) | Muay Thai (IFMA amateur; traditional stadium) | MMA (later) |
|---|---|---|---|---|---|
| Rounds | **3 × 3 min**, 1 min rest, men and women ([GB Boxing](https://www.gbboxing.org.uk/overview-of-boxing/), [World Boxing Champs 2025](https://www.worldboxingliverpool.com/competition-format)). Shorter for juniors and novices, e.g. 3 × 1-2 min ([Ontario](https://www.ontario.ca/document/amateur-combative-sport-rules-boxing/part-iv-competition-requirements)). One guide says women's amateur bouts are 3 × 2 min **[uncertain/conflict]** ([Boxing Insider](https://boxinginsider.com/almanac/boxing-rules-and-scoring-explained-the-complete-guide/)) | 4-12 × 3 min. Women's pro bouts are usually **10 × 2 min** ([Boxing Insider](https://boxinginsider.com/almanac/boxing-rules-and-scoring-explained-the-complete-guide/), [AP via ClickOrlando](https://www.clickorlando.com/sports/2023/11/10/katie-taylor-questions-if-womens-boxing-has-strength-and-depth-for-3-minute-rounds/)) | WAKO ring: 3 × 2 min **[snippet]** ([WAKO](https://wako.sport/kickboxing-today)). ABC pro: up to 10 × 3 min ([ABC](https://www.abcboxing.com/unified-rules-kickboxing/)). Glory: 3 × 3, or 5 for titles ([Glory 2014](https://glorykickboxing.com/news/scoring-rules-in-glory)) | IFMA 3 × 3 min with 1 min rest; traditional stadium 5 × 3 min with 2 min rest ([Evolve](https://evolve-mma.com/blog/an-updated-guide-to-the-muay-thai-scoring-systems-of-today/)) | Unified Rules ([ABC 2019](https://www.abcboxing.com/wp-content/uploads/2020/02/unified-rules-mma-2019.pdf)) |
| Scoring | 10-point must, **5 judges**, **no 10-10 rounds**, loser gets at least 7 ([Ontario](https://www.ontario.ca/document/amateur-combative-sport-rules-boxing/part-iv-competition-requirements), [NBC](https://www.nbcolympics.com/news/boxing-101-olympic-rules-regulations-and-scoring)) | 10-point must, **3 judges**, 10-10 allowed but rare ([ABC](https://www.abcboxing.com/?p=1067) **[snippet]**, [Boxing Insider](https://boxinginsider.com/almanac/boxing-rules-and-scoring-explained-the-complete-guide/)) | 10-point must. ABC order: **knockdowns, then cumulative effective impact, then clean strikes, then generalship/aggression** ([ABC](https://www.abcboxing.com/unified-rules-kickboxing/)). Glory: damage first; blocked strikes don't score (2014); "High Impact Damage" takes priority from 2025 ([Glory 2014](https://glorykickboxing.com/news/scoring-rules-in-glory), [Glory 2025](https://glorykickboxing.com/news/updates-to-glory-rules)) | IFMA: **1 point for each unblocked punch, kick, knee or elbow** thrown with force; volume decides first, then effect ([IFMA](https://muaythai.sport/scoring-101), [Evolve](https://evolve-mma.com/blog/an-updated-guide-to-the-muay-thai-scoring-systems-of-today/)). Traditional: **effect and damage**; body kicks and knees always score; **clinch dominance** and balance count; **early rounds count less** ([Evolve](https://evolve-mma.com/blog/an-updated-guide-to-the-muay-thai-scoring-systems-of-today/)) | Effective striking and grappling first, then effective aggression ("Plan B"), then fighting-area control ("Plan C"). Defense earns no direct points ([ABC 2019](https://www.abcboxing.com/wp-content/uploads/2020/02/unified-rules-mma-2019.pdf) **[snippet]**) |
| What counts as a scoring blow | "Quality blow": knuckle part of the glove, body or shoulder weight behind it, clean, **clearly visible to the judge**. Criteria: number of quality blows, technical and tactical dominance, competitiveness ([Ontario](https://www.ontario.ca/document/amateur-combative-sport-rules-boxing/part-iv-competition-requirements)) | Clean punching (power over quantity), effective aggressiveness, ring generalship, defense ([ABC](https://www.abcboxing.com/?p=1067) **[snippet]**) | Some US state rules require **at least 8 legal kicks above the belt per round**: −1 point per kick short, up to −3 per round ([Florida 61K1-3.033](https://www.law.cornell.edu/regulations/florida/Fla-Admin-Code-Ann-R-61K1-3-033)) | A caught kick scores for the kicker if it landed on the body; the catcher scores only with a counter ([IFMA](https://muaythai.sport/scoring-101)) | — |
| Allowed techniques | Punches only | Punches only | WAKO **Full Contact**: above the waist only; no knees, elbows or clinch. **Low Kick** adds thigh kicks. **K-1** adds knees and a short clinch (5 s vs 3 s **[uncertain]**) ([WAKO](https://wako.sport/kickboxing-today), [RDX](https://dev-blogs.rdxsports.com/wako-youth-european-championship-rdx-sports-sponsors-kickboxings-proving-ground-for-the-next-generation/?amp=1)). ABC: knees allowed; **elbows and sweeps are fouls**; clinch only to throw a knee, for up to 5 s ([ABC](https://www.abcboxing.com/unified-rules-kickboxing/)). Glory 2025: **one strike** from the clinch, then break ([Glory](https://glorykickboxing.com/news/updates-to-glory-rules)) | Punches, kicks, knees, elbows, teeps, **extended clinch**, sweeps ([IFMA](https://muaythai.sport/scoring-101), [Evolve](https://evolve-mma.com/blog/an-updated-guide-to-the-muay-thai-scoring-systems-of-today/)) | All of the above plus takedowns and ground work |
| Gear and identity | **Red or blue gloves and singlets by corner**. Headguard required for women and dropped for elite men before 2016 ([NBC](https://nbcolympics.com/post/10341)). World Boxing has a **proposal** to make headgear mandatory for all **[uncertain status]** ([World Boxing PDF](https://worldboxing.org/wp-content/uploads/2025/11/10.-Proposal-for-Rulebook-amendments-bundle.pdf)) | No headgear; gloves 8-10 oz ([Boxing Insider](https://boxinginsider.com/almanac/boxing-rules-and-scoring-explained-the-complete-guide/)) | Varies by organisation | IFMA judging panels of 5-9 judges in a 2003 study ([JSSM](https://jssm.org/05-CSSI1-21.p_d_f)) | — |
| Stats convention | — | **CompuBox: only "jab" vs "power" × landed/missed** ([SI Vault](https://vault.si.com/vault/2003/10/06/what-is-compubox-every-punch-counts) **[snippet]**) | "Significant strikes" are unreliable between raters (ICC 0.16-0.44) ([Rohner 2024](https://publikationen.sulb.uni-saarland.de/bitstream/20.500.11880/39084/1/1-s2.0-S076515972400131X-main.pdf)) | — | — |

### 3.2 What this means for the data model
Analysis and recommendations, derived from the table above.

1. **`Ruleset` must be its own entity**, not a hard-coded enum. A `Session` references a `RulesetVersion` that specifies:
   - discipline, organisation and version, e.g. `world_boxing_2025`, `abc_pro_boxing`, `wako_k1`, `glory_2025`, `ifma`, `thai_stadium`, `custom_sparring`;
   - round count, round length and rest;
   - `allow_10_10`, `min_loser_score`, and the judge count to simulate;
   - allowed techniques and target zones;
   - clinch policy (none, knee only with a limit in seconds, single strike, unlimited);
   - the scoring-criteria priority list;
   - optional constraints such as `min_kicks_per_round`;
   - flags for standing counts and knockdown rules;
   - round weighting (traditional Muay Thai).

   Rules change, Glory's in 2025 for example ([Glory](https://glorykickboxing.com/news/updates-to-glory-rules)), so version them.
2. **`StrikeEvent` should be general across disciplines:**
   - `attacker_id`, `t_start`, `t_impact`, `t_end`, `fps_source`;
   - `limb`: lead/rear hand, lead/rear leg, lead/rear knee, lead/rear elbow; store lead/rear plus left/right, because the Olympic dataset labels left/right ([Kaggle](https://www.kaggle.com/datasets/piotrstefaskiue/olympic-boxing-punch-classification-video-dataset)) while BoxingVI labels lead/rear ([arXiv](https://arxiv.org/html/2511.16524v1)). Needs `stance` per fighter per time window, since fighters switch stance;
   - `technique` as a hierarchical taxonomy: punch → jab, cross, hook, uppercut, overhand, body-jab and so on; kick → roundhouse, teep/front, side, spinning, axe; knee; elbow. Each node maps up to coarse buckets (CompuBox **jab vs power**, [SI Vault](https://vault.si.com/vault/2003/10/06/what-is-compubox-every-punch-counts));
   - `target`: head, body, leg, plus optional side;
   - `outcome`: landed_clean, landed_partial, blocked, parried, missed, caught (kick), checked (leg kick). Make it **nullable by session type**: shadowboxing has no outcome; bag/pad becomes "contact";
   - `impact_level` (none, light, high-impact), because Glory and the ABC rank damage/effect above volume ([ABC](https://www.abcboxing.com/unified-rules-kickboxing/), [Glory](https://glorykickboxing.com/news/updates-to-glory-rules));
   - `in_clinch: bool`, `combo_id`, `visibility` / `occlusion_score`;
   - **per-field confidence** and a `source` field (model, user_corrected, coach_verified).
3. **`DefenseEvent`:** slip, roll, duck, block, parry, catch, check, clinch-tie-up. Linked to the `StrikeEvent` it answers, plus counter linkage. BoxMAC already labels slip, block, guard, duck and clinch ([arXiv](https://arxiv.org/html/2412.18204v1)).
4. **`ClinchSegment`:** start, end, who controls it, strikes inside it, sweep/dump outcome. Needed for Muay Thai and for K-1/Glory clinch-limit checks, and also for "time in clinch" stats like Combat IQ's ([Broadcast Now](https://broadcastnow.co.uk/production/combat-iq-brings-ai-based-real-time-insights-to-combat-sports/5181557.article)).
5. **Round-level entities:**
   - `Knockdown` / `StandingCount`; `Foul` / `Deduction`;
   - `RoundScorePrediction` per simulated judge, with `ruleset_id`, model version and explanation features, as Jabbr does with predicted judges' scores ([jabbr.ai/deepstrike](https://jabbr.ai/deepstrike), [SSAC](https://www.sloansportsconference.com/event/interpretable-prediction-and-large-scale-analysis-of-judging-in-professional-boxing));
   - kick-quota compliance where the ruleset requires it.
6. **`Participant` per session:**
   - `role` (fighter A/B, referee, coach/pad-holder, bystander);
   - `corner_color`, with amateur red/blue as a strong prior ([NBC](https://nbcolympics.com/post/10341));
   - appearance features (glove, trunk and top colour), `headgear: bool` (affects confidence, [Poon](https://ro.ecu.edu.au/theses/2860)), and `user_id` once tagged after processing, as in Hooper.
7. **`Session.type`:** bout, sparring, bag, shadowboxing, pads, drills. Each type sets which stats are valid: no "landed" for shadowboxing; on pads, the pad-holder isn't an opponent.
8. **Stats layer:** computed views per ruleset, e.g. "quality blows" for amateur, "clean/power" for pro, "kicks per round" for kickboxing, "strikes by limb" for Muay Thai. Keep the raw events independent of the ruleset so the same footage can be re-scored under a different ruleset.
9. **Leaderboards** need normalisation: per minute of round time, by session type, weight class and level. Show confidence or "verified" flags so that unreliable "landed" numbers don't drive the rankings (Analysis; [Rohner 2024](https://publikationen.sulb.uni-saarland.de/bitstream/20.500.11880/39084/1/1-s2.0-S076515972400131X-main.pdf)).

---

## 4. Open questions and uncertain items
- Whether Jabbr has, or plans, a phone-only consumer upload path; whether it publishes pricing; current gym rollout numbers.
- The Combat IQ-UFC relationship (only a non-independent source); Combat IQ funding.
- Whether a commercial licence is available for the Stefański Olympic dataset; release status and licence of BoxMAC.
- Licences of VideoMAE V2 **weights** (the repo is MIT, but the original VideoMAE is non-commercial).
- Women's amateur round length (sources conflict: 3 × 3 vs 3 × 2); status of World Boxing's headgear-for-all proposal.
- The K-1 clinch time limit under WAKO (5 s vs 3 s).
- Hooper's funding (not public).
