# Bilderkennung-Bausteine fuer BoxingGPT: Landschaftsueberblick

Datum: 2026-10-30

Ziel: vortrainierte CV- und Audio-Bausteine fuer ein Boxing-Videoanalyse-System. Inferenz in Rust ueber ONNX Runtime (CoreML auf Apple Silicon, CUDA spaeter), Training in PyTorch. Kommerzielle Nutzung ist Pflicht, deshalb zaehlt die Lizenz der **Gewichte**, nicht nur die des Codes.

Methodik und Grenzen:
- Limit eingehalten: 14 Websuchen, 18 Seitenaufrufe.
- Jede Quelle ist als "geoeffnet" (Fetch) oder "nur Suchtreffer" (Search-Snippet, nicht geprueft) markiert.
- Aussagen ohne Quelle in dieser Sitzung sind als "unverifiziert (Erfahrungswert)" gekennzeichnet und muessen vor einer Entscheidung geprueft werden.
- Keine Geschwindigkeits- oder Latenzmessungen durchgefuehrt. "Speed class" ist nur grob und nicht gemessen.
- Dies ist keine Rechtsberatung. Lizenzen von Modellgewichten muessen vor Produktauslieferung juristisch geprueft werden.

---

## 1. Personendetektion (COCO person)

| Kandidat | Code-Lizenz | Gewichte-Lizenz | ONNX | Geschwindigkeit | Quelle |
|---|---|---|---|---|---|
| **RF-DETR** (Roboflow, `rfdetr`) | Apache-2.0 (Paket inkl. Export-Code) | Gemischt: Nano, Small, Medium, Large Detection und alle Seg-Varianten Apache-2.0. **Atto, Femto, Pico, XL, 2XL Detection sind PML-1.0** (in `rfdetr[plus]`). Kommerzielle Selbsthosting-Nutzung der PML-Modelle braucht Enterprise-Add-on. | Im Repo nicht erwaehnt. Export ist im Paket, genaues ONNX-Format nicht geprueft. | nicht gemessen | Geoeffnet: https://github.com/roboflow/rf-detr |
| **D-FINE** (Peterande) | Apache-2.0 (Repo-Badge) | COCO-Checkpoints: Lizenz im Repo nicht ausdruecklich genannt. **Objects365-Checkpoints (`*_obj365`, `*_obj2coco`) koennen Objects365-Datensatz-Bedingungen unterliegen; Repo sagt, sie seien nicht als unter D-FINE-Lizenz kommerziell freigegeben anzunehmen.** Roboflow-Seite nennt D-FINE-Code und Gewichte Apache-2.0 (Sekundaerquelle). | Ja: `tools/deployment/export_onnx.py`, ONNX-Inferenz-Skript | nicht gemessen | Geoeffnet: https://github.com/Peterande/D-FINE |
| **DEIM / DEIMv2** (Intellindust-AI-Lab) | Apache-2.0 (Badge; Volltext nicht gezeigt) | Model-Zoo-Checkpoints auf Google Drive, **keine Lizenz angegeben**. DEIMv2 S/M/L/X nutzen **DINOv3-Features**; die DINOv3-Lizenz ist eine eigene Meta-Lizenz (unverifiziert, bitte pruefen). | Ja: `export_onnx.py`, `onnx_inf.py`, TensorRT | DEIM-D-FINE N: 43.0 AP (COCO); X: 56.5 AP. DEIMv2 Atto: 23.8 AP bei 320x320 | Geoeffnet: https://github.com/Intellindust-AI-Lab/DEIM |
| **RT-DETRv2** | unverifiziert (Erfahrungswert: Apache-2.0) | unverifiziert | unverifiziert | unverifiziert | nicht geoeffnet |
| **YOLOX** | unverifiziert (Erfahrungswert: Apache-2.0) | unverifiziert (Gewichte-Lizenz bei OpenMMLab-Mirror nicht geprueft) | Ja (Export ueblich) | unverifiziert | nicht geoeffnet |
| **Ultralytics YOLO (v8/11 etc.)** | **AGPL-3.0** (Default fuer Code und trainierte Modelle) | AGPL-3.0; kommerziell nur mit **Enterprise-Lizenz** | Ja | - | Suchtreffer: https://ultralytics.com/license |

Einschaetzung: Fuer kommerzielle Nutzung klar nutzbar sind **RF-DETR Nano/Small/Medium/Large** und **D-FINE COCO-only**. Ultralytics YOLO meiden (AGPL). DEIM ist technisch stark, aber Gewichte-Lizenz unklar.

---

## 2. 2D-Human-Pose

| Kandidat | Code-Lizenz | Gewichte-Lizenz | ONNX | Geschwindigkeit | Quelle |
|---|---|---|---|---|---|
| **MMPose** (Framework, RTMPose, RTMO, RTMW, DWPose, ViTPose-Eintraege) | Apache-2.0 | **Im README nicht genannt**. Kein Hinweis auf Gewichte-Lizenz oder kommerzielle Nutzung. Sekundaerquelle (Tau-J-HF-Mirror) behauptet Apache-2.0 fuer die DWPose-ONNX; nicht primaer bestaetigt. | ja, im Model Zoo (ONNX als .zip oder .onnx) | nicht gemessen | Geoeffnet: https://github.com/open-mmlab/mmpose (Zoo-Details nicht im Fetch) |
| **rtmlib** (Tau-J) | Apache-2.0 | Nicht angegeben; verweist auf OpenMMLab-Mirror `huggingface.co/Tau-J/RTMPose` ohne Lizenz | **Ja**. Unterstuetzt RTMPose (17/21/26/133 Keypoints), RTMO, RTMW (133, RTMW3D), DWPose (133), ViTPose (17/25/133, Animal). ONNX-Inferenz ohne mmcv/mmpose. | nicht gemessen | Geoeffnet: https://github.com/Tau-J/rtmlib |
| **RTMW / RTMO / RTMPose** | siehe MMPose | siehe MMPose: **Lizenz der Gewichte vor Nutzung pruefen** (Trainingsdaten: cocktail14-Mischung, Trainingsdaten-Lizenzen unbekannt) | ja (ONNX im Zoo) | nicht gemessen | siehe oben |
| **ViTPose / ViTPose+ / ViTPose++** (ViTAE-Transformer) | Apache-2.0 (Repo) | **Gewichte: keine Aussage im Repo.** Gewichte via OneDrive; MAE-Backbones aus MAE-Repo. Ein Aggregator (Mai 2026) nennt Apache-2.0, aelterer Summary "unspecified" (Suchtreffer, nicht geprueft). | nicht im Repo erwaehnt (ONNX via rtmlib/Mirror moeglich) | nicht gemessen | Geoeffnet: https://github.com/ViTAE-Transformer/ViTPose |
| **DWPose** | Apache-2.0 (laut rtmlib-Doku: Teil der RTMPose-Familie) | nicht geprueft | ja (DWPose-ONNX via rtmlib-Mirror) | nicht gemessen | Suchtreffer: https://huggingface.co/SceneWorks/dwpose-onnx |
| **Meta Sapiens (v1)** | Suchtreffer: teils "unspecified", teils Apache-2.0 fuer abgeleitete Teile | unklar | nicht geprueft | nicht gemessen | nur Suchtreffer |
| **Meta Sapiens2** (Pose: 0.4B, 0.8B, 1B, 5B) | Code-Lizenz im Model Card nicht genannt | **`sapiens2-license` (Eigenlizenz, "other")**. Kommerzielle Nutzung nur nach Lesen des Volltexts: https://github.com/facebookresearch/sapiens2/blob/main/LICENSE.md | nicht erwaehnt | nicht gemessen | Geoeffnet: https://huggingface.co/facebook/sapiens2/blob/main/README.md |

Einschaetzung: Der praktikabelste Weg in Rust ist **rtmlib-Modelle (RTMPose/RTMW/RTMO, ONNX)**, aber die **Gewichte-Lizenz ist nicht primaer belegt**. Vor kommerzieller Nutzung eigenes Lizenz-Check-Dokument mit Originalquellen (OpenMMLab-Model-Zoo-Seiten) erstellen. Sapiens2 ist wegen Eigenlizenz riskant.

---

## 3. Multi-Object-Tracking

| Kandidat | Lizenz | Status | Quelle |
|---|---|---|---|
| **ByteTrack** | unverifiziert (Erfahrungswert: MIT) | Referenzimplementierung, nicht per Fetch geprueft | nicht geoeffnet |
| **OC-SORT, BoT-SORT, Deep OC-SORT, SORT** | unverifiziert (Erfahrungswert: MIT) | nicht geprueft | nicht geoeffnet |
| **trackforge** (Rust, crates.io) | **MIT** | "Under active development", APIs koennen sich aendern. Implementiert ByteTrack, DeepSORT, OC-SORT, Deep OC-SORT, BoT-SORT, TrackTrack, SORT. **MSRV Rust 1.89** (README; Suchtreffer nannte 1.88 fuer aeltere Version). Neueste Version nicht bestaetigt (Install-Beispiel "0.4.0", Suchtreffer 0.3.0). | Geoeffnet: https://github.com/onuralpszr/trackforge |
| **edgefirst-tracker** (Rust, crates.io) | nicht geprueft | Version 0.13.2 laut Suchtreffer; ByteTrack fuer Edge-Video | nur Suchtreffer: https://docs.rs/crate/edgefirst-tracker/latest/source/README.md |

Einschaetzung: **trackforge** ist der Rust-Kandidat mit den meisten Algorithmen unter MIT. Vor Nutzung API-Stabilitaet bewerten (sich entwickelnd).

---

## 4. Shot Boundary Detection

| Kandidat | Lizenz Code/Gewichte | ONNX | Quelle |
|---|---|---|---|
| **TransNetV2** (soCzech) | **MIT** (Code und Gewichte, laut Repo-Metadaten) | Original: PyTorch-Inferenz-Ordner. | Geoeffnet: https://github.com/soCzech/TransNetV2 |
| **TransNetV2 ONNX** (Mirror von elya5/transnetv2) | **MIT** (laut HF-Model-Card) | **Ja**: `transnetv2.onnx`. Input float32 `[1, 100, 27, 48, 3]` (100 RGB-Frames, 48x27, Werte 0-255, Division durch 255 intern). Output: zwei float32 `[1, 100, 1]` (sigmoid bereits angewendet): Cut-Wahrscheinlichkeit pro Frame und Many-Hot-Uebergang (Dissolve, Fade). | Geoeffnet: https://huggingface.co/edgetools/transnetv2 |
| **AutoShot** | nicht geprueft | nicht geprueft | nicht gesucht |
| **PySceneDetect** | unverifiziert (Erfahrungswert: BSD-3-Clause) | kein ONNX noetig (klassische Heuristik, Histogramm/Inhalt) | nicht geoeffnet |

Einschaetzung: **TransNetV2 (MIT, ONNX vorhanden)** ist der klare Kandidat. Die ONNX-Datei stammt aus einem Community-Export; Herkunft ist per Mirror belegt, nicht per Originalquelle.

---

## 5. Audio-Ereignisse (Glocke/Gong)

**AudioSet-Klassen (Ontologie, geoeffnet: https://raw.githubusercontent.com/audioset/ontology/master/ontology.json):**

| Klasse | MID |
|---|---|
| Bell | /m/0395lw |
| Church bell | /m/03w41f |
| Gong | /m/0mbct |
| Tubular bells | /m/016622 |
| Chime | /m/0f8s22 |

Ding-dong und Sleigh bell wurden nicht im gelesenen Teil gefunden (Fetch-Abschnitt unvollstaendig).

| Kandidat | Lizenz | Gewichte | Quelle |
|---|---|---|---|
| **PANNs** (qiuqiangkong/audioset_tagging_cnn) | Code **MIT** (geoeffnet) | Checkpoints von Zenodo (Record 3987831), **keine Lizenz im Repo angegeben**. Cnn14 mAP 0.431; Cnn14_16k 0.438; Wavegram-Logmel-CNN 0.439 (AudioSet). Kein ONNX-Hinweis. | Geoeffnet: https://github.com/qiuqiangkong/audioset_tagging_cnn |
| **YAMNet** (TF Hub / tensorflow/models) | unverifiziert (Erfahrungswert: Apache-2.0) | unverifiziert | nicht geoeffnet |
| **AST, BEATs** | unverifiziert | unverifiziert | nicht geoeffnet |

**Lizenz-Falle AudioSet:** Ontologie laut README **CC BY-SA 4.0** (geoeffnet). Ein HF-Mirror des Datensatzes nennt CC BY 4.0, eine DCASE-2022-Teilmenge CC BY-SA 4.0 (Suchtreffer). Vor Training auf AudioSet-Labels Lizenz pruefen; Share-Alike koennte fuer abgeleitete Labels/Gewichte gelten (juristisch pruefen).

---

## 6. Temporal Action Spotting

| Kandidat | Code-Lizenz | Gewichte | Quelle |
|---|---|---|---|
| **T-DEED** (arturxe2) | **GPL-3.0** laut Repo-Seite (Fetch). Copyleft: fuer proprietaere Produkte problematisch. Volltext nicht gelesen. | Google-Drive-Download, Lizenz nicht angegeben | Geoeffnet: https://github.com/arturxe2/T-DEED |
| **E2E-Spot** | Im selben Repo: zusaetzliche Datei "LICENSE E2E-Spot", Inhalt nicht gezeigt. Repo-Lizenz GPL-3.0 (wie oben). | nicht geprueft | Geoeffnet im selben Fetch |
| **ActionFormer, TriDet** | unverifiziert | unverifiziert | nicht gesucht (Suchbudget erschoepft) |

Einschaetzung: Alle geprueften Spotting-Repos sind **GPL-3.0** oder unklar. Fuer ein kommerzielles Produkt wuerde das eine Eigenimplementierung oder Neutraining auf eigenen Daten mit Lizenzprueftung erfordern.

---

## 7. Boxing-spezifische Forschung und Datensaetze

**BoxingVI (arXiv:2511.16524, Nov 2025)** - geoeffnet: https://arxiv.org/abs/2511.16524
- 6.915 Punch-Clips, 20 oeffentliche YouTube-Sparring-Sessions, 18 Athleten.
- Sechs Punch-Klassen (laut Suchtreffer-Zusammenfassung: Cross, Jab, Lead Hook, Lead Uppercut, Rear Hook, Rear Uppercut).
- Split 5.513 Train / 1.402 Val (Suchtreffer, nicht im Abstract geprueft). Pose-Keypoints mit AlphaPose.
- **Datensatz-Lizenz nicht angegeben** (nur arXiv-Lizenz fuer das Paper). Vor kommerzieller Nutzung klaeren; YouTube-Quellmaterial ist eine Rechtsfrage.
- **Keine Baseline-Genauigkeit im Abstract.** Zahlen stehen ggf. im PDF (nicht geoeffnet).

**Stefanski, Kozak, Jach: "Boxing Punch Detection with Single Static Camera" (Entropy, Jul 2024, DOI 10.3390/e26080617)** - nur Suchtreffer (MDPI-Fetch lieferte HTTP 403):
- Balanced Accuracy 95 %, F1 fuer Punch-Frames 49 %, Accuracy fuer Nicht-Punch-Frames 97 % (laut Suchtreffer-Zusammenfassung).
- Niedriger F1 bei hoher Balanced Accuracy: Modell erkennt Punch-Frames schlecht.
- Titel "single static camera" widerspricht laut Suchtreffer einer Abbildung mit vier Kameras; im Volltext pruefen.
- Zugehoerige ECU-Thesis (Wayne Poon, 2024): Inter-Rater-Kappa Mehrkamera 0.71-0.92 vs. Einzelkamera 0.46-0.68 (Beobachterstudie, kein direkter Vergleich).

**Kommerzielle Produkte (Jabbr / DeepStrike):**
- Gruender-Angabe (Suchtreffer, The Next Web Juni 2024): Punch-Erkennung 98-99 %, Klassifikation 95-99 %, abhaengig von Videoqualitaet.
- Keine unabhaengige Validierung gefunden. Forum-Material ist firmeneigen.
- DeepStrike misst laut Anbieter 50 Parameter pro Boxer. Zahl bezieht sich nur auf Erkennung/Klassifikation.
- PunchStat: nicht gesucht.

---

## 8. Replay- / Zeitlupen-Erkennung in Broadcasts

Nur Literatur-Suche, keine Volltexte geoeffnet:
- **Logo-Uebergangs-Erkennung**: Replays liegen oft zwischen zwei Logo-Sequenzen. Pan et al. (fruehe Arbeit), Zhao et al., ICASSP 2012 "Matching logos for slow motion replay detection in broadcast sports video" (automatisch erzeugte Logo-Templates).
- **Zeitlupen-/Bewegungsstatistik**: Erkennung ueber Bewegungsmerkmale; laut Patent-Hinweis versagt die Pan-et-al.-Methode bei Replays mit normaler Bildrate.
- **Hybrid**: Kombination aus Logo- und Zeitlupen-Erkennung; HMM zur Grenzlokalisierung (Suchtreffer).
- Hinweis: Methoden sind broadcaster-abhaengig. Ein moderner Deep-Learning-Ansatz wurde nicht gefunden (Suchbudget).

---

## 9. Rust-Crate `ort` (ONNX Runtime)

- Lizenz: **Apache-2.0 OR MIT** (geoeffnet: https://github.com/pykeio/ort).
- Gebuendelte ONNX Runtime Version laut README-Badge: **1.31.0**.
- Neueste Version: nicht eindeutig bestaetigt. Im Repo-Fetch kein Release-Tag sichtbar; API-Doku verweist auf **2.0.0-rc.15**. Aggregator (Suchtreffer, Datum Oct 2026, unverifiziert) nennt rc.14 als letzte Version mit ORT 1.31.0.
- **CoreML-EP**: Im README nicht als Feature-Flag genannt. Docs.rs-Quellcode (`src/ep/coreml.rs`, Suchtreffer) zeigt eine CoreML-Execution-Provider-Implementierung mit Model-Format- und Compute-Unit-Optionen. Feature-Flag-Name im Cargo.toml der aktuellen Version pruefen.
- CUDA: im README unbenannt, ueber "Execution Providers" verlinkt. Pruefen.

---

## Lizenzfallen (Zusammenfassung)

1. **Ultralytics YOLO**: AGPL-3.0 fuer Code und Modelle. Kommerziell nur Enterprise-Lizenz.
2. **RF-DETR**: Nur Nano/Small/Medium/Large detection und Seg sind Apache-2.0. Atto/Femto/Pico/XL/2XL sind PML-1.0 (Plattform-Lizenz, kommerziell nur mit Roboflow-Plan/Enterprise).
3. **D-FINE / DEIM Objects365-Checkpoints**: Objects365-Datensatz-Bedingungen moeglich. COCO-only verwenden.
4. **DEIMv2 S/M/L/X**: DINOv3-Backbone, eigene Lizenz (unverifiziert).
5. **RTMPose / RTMW / RTMO / ViTPose**: Code Apache-2.0, **Gewichte-Lizenz nicht belegt**.
6. **Sapiens2**: Eigenlizenz `sapiens2-license`.
7. **T-DEED / E2E-Spot**: GPL-3.0 (copyleft).
8. **PANNs**: Code MIT, Gewichte ohne ausdrueckliche Lizenz (Zenodo).
9. **AudioSet**: Ontologie CC BY-SA 4.0; Datensatz-Lizenz je nach Mirror CC BY oder CC BY-SA. Share-Alike kann auf abgeleitete Modelle wirken.
10. **BoxingVI**: Datensatz-Lizenz nicht angegeben; YouTube-Quellmaterial.
11. **Jabbr / DeepStrike**: Genauigkeitsangaben nur firmenintern.

---

## Was nicht verifiziert werden konnte

- Lizenzen von RT-DETRv2, YOLOX, ByteTrack, OC-SORT, BoT-SORT, Deep OC-SORT, PySceneDetect, YAMNet, AST, BEATs, ActionFormer, TriDet, AutoShot: nicht geprueft (nur Erfahrungswerte, markiert).
- Geschwindigkeit/Latenz aller Kandidaten (nicht gemessen).
- Volltext der Entropy-2024-Arbeit (MDPI 403).
- BoxingVI-Baselines und -Splits im PDF (nur Suchtreffer fuer Split).
- Ding-dong und Sleigh bell in der AudioSet-Ontologie (Fetch unvollstaendig).
- Aktuelle `ort`-Version (rc.14 vs. rc.15) und CoreML-Feature-Flag.
- Neueste trackforge-Version (0.3.0 vs. 0.4.0).
- Gewichte-Lizenzen aller Pose-Modelle (keine primaere Aussage gefunden).
- Ob ONNX-Exporte der Pose- und Detection-Modelle offiziell existieren (nur ueber Repo-Doku teilweise belegt).
- Abschnitte fuer PunchStat und AutoShot (nicht gesucht).

## Quellen (geoeffnet)

- https://github.com/roboflow/rf-detr
- https://github.com/Intellindust-AI-Lab/DEIM
- https://github.com/Peterande/D-FINE
- https://github.com/Tau-J/rtmlib
- https://github.com/open-mmlab/mmpose
- https://github.com/ViTAE-Transformer/ViTPose
- https://huggingface.co/facebook/sapiens2/blob/main/README.md
- https://github.com/soCzech/TransNetV2
- https://huggingface.co/edgetools/transnetv2
- https://github.com/audioset/ontology
- https://raw.githubusercontent.com/audioset/ontology/master/ontology.json
- https://github.com/qiuqiangkong/audioset_tagging_cnn
- https://github.com/onuralpszr/trackforge
- https://github.com/pykeio/ort
- https://arxiv.org/abs/2511.16524
- https://github.com/arturxe2/T-DEED
- Nur Suchtreffer (nicht geoeffnet): https://ultralytics.com/license, https://huggingface.co/SceneWorks/dwpose-onnx, https://docs.rs/crate/edgefirst-tracker/latest/source/README.md, https://www.mdpi.com/1099-4300/26/8/617 (403), https://thenextweb.com/news/computer-vision-ai-can-cure-boxing-corruption, https://roboflow.com/model-licenses/rf-detr
