# 0001b. ML Werkbank

## Summary

Die ML Werkbank ist die Umgebung im Repository `boxinggpt-ml`, in der Modelle trainiert, gemessen, versioniert und exportiert werden. Python mit uv, PyTorch auf der GPU deines Mac, MLflow für Läufe und Modellversionen, DVC für die Datenversionen. Jedes Modell verlässt die Werkbank als ONNX Datei plus Beschreibungsdatei (`model.json`) und wird im Rust Backend ohne Python geladen und gegen gespeicherte Referenzergebnisse geprüft.

## Requirements

**User stories**:
- Als Entwickler will ich ein Training mit einem Befehl starten und später genau nachvollziehen können, mit welchen Daten, welchem Code und welchen Einstellungen ein Modell entstanden ist.
- Als Backend will ich eine festgelegte Modellversion laden und sicher sein, dass sie dasselbe rechnet wie beim Export.

**Acceptance criteria**:
- **AC-1**: Auf einem frischen Klon richtet `uv sync --locked` die Umgebung exakt nach `uv.lock` ein und schlägt fehl, wenn die Sperrdatei nicht passt; die Python Version steht in `.python-version` (3.12).
- **AC-2**: Ein Trainingslauf, mit einem Befehl gestartet, schreibt in den lokalen MLflow Server: Parameter, Messwerte je Epoche, Git Commit, `git_dirty` (ob ungesicherte Änderungen vorlagen), DVC Datenversion, verwendetes Gerät und das trainierte Modell als Artefakt.
- **AC-3**: Trainingsdaten (Markierungen, Posedaten, Datensatzlisten) sind mit DVC versioniert; `dvc pull` stellt exakt die Version her, die ein Lauf benutzt hat. Der Speicherort steht in `.dvc/config.local` (nicht eingecheckt) und zeigt jetzt auf `ML_DATA_ROOT/dvc-store`; ein Wechsel zu R2 ändert nur diese Datei.
- **AC-4**: Der Export erzeugt `model.onnx`, `model.json` (Vertrag `ModelManifest`) und `golden.npz`. Er bricht ab, wenn PyTorch und ONNX Runtime (CPU) auf drei Referenzbeispielen stärker als die Toleranz voneinander abweichen.
- **AC-5**: Der Rust Worker lädt beim Start jede in `backend/config/models.toml` eingetragene Modellversion aus `MODEL_DIR`, prüft die Prüfsumme und startet nicht, wenn ein Modell fehlt oder abweicht. Ein automatischer Test reproduziert `golden.npz` auf der CPU innerhalb von `tolerance`, auf CoreML innerhalb von `tolerance_coreml`.
- **AC-6**: Eine veröffentlichte Modellversion wird nie überschrieben; die Version kommt aus dem MLflow Modellregister, und `publish_model.py` verweigert das Veröffentlichen, wenn der Zielordner schon existiert.
- **AC-7**: Die Python Typen für `ModelManifest` werden aus dem Backend Schema erzeugt und eingecheckt; `uv run contracts-check` schlägt fehl, wenn der Stand vom Backend abweicht, und der Export prüft jede `model.json` gegen das Schema.
- **AC-8**: Training läuft auf dem M5 Pro über die Apple GPU (MPS) mit CPU als Rückfall; der Export läuft immer auf der CPU; das Gerät steht im Lauf.

## Decision

**Chosen option**: uv, PyTorch, MLflow lokal mit Modellregister, DVC mit SSD Speicher, ONNX als einziges Austauschformat, Referenzwerte aus ONNX Runtime auf der CPU.

**Implementation skills**: `uv` (`astral-sh/claude-code-plugins`, `~/.claude/skills/uv/`) · `pytorch-patterns` (`affaan-m/ecc`, `~/.claude/skills/pytorch-patterns/`) · `mlflow-onboarding` (`mlflow/skills`, `~/.claude/skills/mlflow-onboarding/`) · `mlflow-docs` (`mlflow/skills`, `~/.claude/skills/mlflow-docs/`) · `computer-vision-opencv` (`mindrally/skills`, `~/.claude/skills/computer-vision-opencv/`)

## Feature design

**Repository `boxinggpt-ml` (Aufbau)**

```
ml/
├── pyproject.toml, uv.lock, .python-version   Python 3.12, Abhängigkeiten
├── CONTRACTS_COMMIT                           Backend Commit der erzeugten Typen
├── src/boxinggpt_ml/
│   ├── contracts/                             erzeugt aus backend/contracts/schemas (nie von Hand ändern)
│   ├── data/                                  Laden, Datensatzlisten, Augmentierung
│   ├── models/                                Modelldefinitionen
│   ├── train/                                 Trainingsschleifen und Einstiegspunkte
│   ├── export/                                ONNX Export, model.json, golden.npz, Paritätsprüfung
│   └── eval/                                  Messstand (Spec 0006c)
├── configs/                                   Trainingseinstellungen je Experiment (YAML)
├── dvc.yaml, .dvc/config                      Datenpipeline; Speicherort in .dvc/config.local
└── scripts/                                   mlflow_server.sh, publish_model.py
```

**Lokale Dienste**
- MLflow Server: `mlflow server --backend-store-uri sqlite:///$ML_DATA_ROOT/mlflow/mlflow.db --artifacts-destination $ML_DATA_ROOT/mlflow/artifacts --host 127.0.0.1 --port 5000`.
- Videos werden nie in DVC kopiert; Datensätze verweisen über Medienkennungen auf den Medienspeicher.

**Export (festgelegt)**
- Modell auf der CPU, `torch.onnx.export(..., dynamo=True)` mit explizitem `opset_version=17`; abweichender Exporter nur je Modell mit Begründung in `configs/`.
- Toleranz: größte absolute Abweichung je Ausgabetensor. `tolerance` Standard `1e-3` (ONNX Runtime CPU), `tolerance_coreml` Standard `1e-2` (CoreML rechnet teils in halber Genauigkeit).
- Ablauf: PyTorch gegen ONNX Runtime (CPU) auf drei Beispielen ist die Exportprüfung; die Referenzausgaben in `golden.npz` stammen aus ONNX Runtime (CPU), nicht aus PyTorch.
- Die Python ONNX Runtime ist auf dieselbe Version festgelegt, die `ort` mitbringt; sie steht als `onnxruntime_version` in `model.json`.

**Vertrag `ModelManifest`** (`model.json`, definiert im Backend Crate `contracts`, Schema `schemas/model-manifest.json`)

| Feld | Typ | Bedeutung |
|---|---|---|
| `schema_version` | int | Version dieses Formats, jetzt 1 |
| `name` | text | Modellname, zum Beispiel `strike-spotter` |
| `version` | int | Version aus dem MLflow Modellregister |
| `mlflow_run_id`, `git_commit`, `git_dirty`, `data_version` | text, text, bool, text | Herkunft |
| `opset` | int | 17 |
| `onnxruntime_version` | text | Version der Paritätsprüfung |
| `inputs`, `outputs` | Liste von `{name, shape, dtype}` | `shape` mit benannten dynamischen Achsen, etwa `["batch", 3, 224, 224]`; `dtype` etwa `float32` |
| `preprocessing` | Objekt | `image_size: [h, w]`, `mean: [..]`, `std: [..]`, `color_order: "rgb" \| "bgr"`, `window_s` (Zeitfenster, falls zeitlich) |
| `sha256` | text | Prüfsumme von `model.onnx` |
| `tolerance`, `tolerance_coreml` | float | Paritätsgrenzen |
| `created_at` | text | Zeitpunkt des Exports (ISO 8601) |
| `format` | text | `onnx` (Standard) oder `logistic_json` (ergänzt am 30.10.2026, Spec 0005); bei `logistic_json` heißt die Modelldatei `model.logistic.json` und `opset` entfällt |
| `train_until`, `calibrated_until` | text, optional | Ende der Trainings und der Kalibrierdaten (ISO 8601) für zeitliche Rückblicktests (Spec 0005e) |
| `calibration` | Objekt, optional | Temperatur je Ausgang oder isotonische Tabelle (`{kind, values}`), angewandt nach dem Modell |

`golden.npz`: Arrays `input_<name>_<i>` und `output_<name>_<i>` für `i` = 0 bis 2.

**Ablage**: `MODEL_DIR/<name>/<version>/{model.onnx, model.json, golden.npz}`. Welche Version läuft, legt `backend/config/models.toml` fest (eingecheckt, Name auf Version). Für die Backend Tests liegt ein winziges Testmodell (wenige KB) unter `backend/crates/vision/testdata/tiny/` im Repository.

**Value sourcing**

| Aktion | Wert | Quelle |
|---|---|---|
| Trainingslauf | Git Commit, `git_dirty` | `git rev-parse HEAD`, `git status --porcelain` im ML Repository |
| Trainingslauf | Datenversion | DVC Prüfsumme der verwendeten Datensatzliste |
| Trainingslauf | Gerät | `torch.backends.mps.is_available()`, sonst `cpu` |
| Export | Version | MLflow Modellregister (`register_model`) |
| Export | Referenzausgaben | ONNX Runtime CPU in Python |
| Export | Toleranzen | `configs/<modell>.yaml`, sonst die Standardwerte |
| Backend lädt Modell | Version | `backend/config/models.toml` |
| Backend lädt Modell | Prüfsumme, Vorverarbeitung | `model.json` |

**Key invariants**
- Ein Modell ohne gültige `model.json` oder mit falscher Prüfsumme wird nie geladen; der Worker startet dann nicht.
- Vorverarbeitung steht nur in `model.json`; Backend und Training lesen sie von dort.
- Erzeugte Vertragstypen werden nie von Hand geändert.

**Security model**: Nur lokal; MLflow bindet an `127.0.0.1`. Keine Geheimnisse im ML Repository.

**Configuration required**:
- `ML_DATA_ROOT`: Pfad für `mlflow/` und `dvc-store/`.
- `MLFLOW_TRACKING_URI`: lokaler MLflow Server.
- `MODEL_DIR`: Ziel von `publish_model.py`, gleicher Ordner wie im Backend.

**Critical test scenarios**:
- Happy path: Mini Modell trainieren, in MLflow sehen, registrieren, exportieren, veröffentlichen, im Rust Worker laden und `golden.npz` reproduzieren, verifies **AC-2**, **AC-4**, **AC-5**, **AC-6**.
- Failure case: veränderte `model.onnx` lässt den Worker wegen falscher Prüfsumme nicht starten, verifies **AC-5**.
- Failure case: Export mit absichtlich abweichender Nachbearbeitung scheitert an der Paritätsprüfung, verifies **AC-4**.
- Failure case: Veröffentlichen einer vorhandenen Version wird abgelehnt, verifies **AC-6**.
- Failure case: veraltete Vertragstypen lassen `contracts-check` scheitern, verifies **AC-7**.

## Build plan

Durchstich zuerst: ein winziges Modell geht einmal den ganzen Weg, bevor echte Modelle (Spec D) entstehen.

1. ML Repository mit uv, Python 3.12, PyTorch (MPS), Sperrdatei und Gerätewahl, satisfies **AC-1**, **AC-8**
2. Lokales MLflow Startskript und eine Logging Hilfe (Parameter, Messwerte, Commit, `git_dirty`, Datenversion, Gerät), satisfies **AC-2**
3. DVC mit Speicherort in `.dvc/config.local`, eine kleine Beispieldatenliste versionieren, satisfies **AC-3**
4. `ModelManifest` Typen aus dem Backend Schema erzeugen, `contracts-check`, satisfies **AC-7**
5. Durchstich: Mini Modell trainieren, registrieren, exportieren (`model.onnx`, `model.json`, `golden.npz`), Paritätsprüfung, satisfies **AC-2**, **AC-4**
6. `publish_model.py` mit Schutz vor Überschreiben, satisfies **AC-6**
7. Im Backend: Modelllader im Crate `vision` (Prüfsumme, `models.toml`, Startabbruch), ONNX Runtime Sitzung (CoreML auf macOS, sonst CPU), Testmodell unter `testdata/tiny/` mit Referenztest, satisfies **AC-5**

## Consequences

**Positive**: Jedes Modell ist bis zu Daten und Code rückverfolgbar; das Backend bleibt frei von Python; Backend Tests brauchen keine SSD.
**Negative / tradeoffs**: Die Apple GPU rechnet nicht immer deterministisch, Läufe sind nur ungefähr reproduzierbar; CoreML Ergebnisse weichen leicht ab und brauchen eine eigene Toleranz; DVC ist ein weiteres Werkzeug.
**Neutral**: Für ONNX Runtime, `ort` und DVC gibt es keine passenden Agent Skills; hier gilt die offizielle Dokumentation.

## Follow-up

- [ ] Cloud GPU Anbieter wählen, sobald ein Training lokal zu lange dauert.
- [ ] Modelle nach R2 veröffentlichen und Worker beim Start nach `MODEL_DIR` laden lassen, sobald ein zweiter Worker außerhalb des Mac läuft.
