# BoxingGPT

Videoanalyse für Boxkämpfe: Aus einem Kampfvideo erkennt die Kette Runden, Schläge (Technik, Ziel, Treffer) und Ereignisse im Ring wie Clinch und Unterbrechungen. Darauf bauen später Statistiken, Kämpferprofile und Prognosen auf.

Stand: Phase 1, die Bilderkennung. Web, Konten und Prognose folgen danach.

## Aufbau

| Ordner | Inhalt |
|---|---|
| [`docs/`](docs/) | Planung: Konzept, Scope, Specs und Gestaltung |
| [`backend/`](backend/) | Analysekette in Rust: Video rein, Ereignisse und Kontrollvideo raus |
| [`ml/`](ml/) | Training der Modelle in Python, Ausgabe als ONNX für das Backend |

`backend/` und `ml/` werden als eigene Repositorys entwickelt (Zweige [`backend`](https://github.com/amo613/BoxingGPT/tree/backend) und [`ml`](https://github.com/amo613/BoxingGPT/tree/ml)); `main` enthält ihren aktuellen Stand.

## Einstieg

- Was gebaut wird: [`docs/concept/`](docs/concept/) und [`docs/scope/`](docs/scope/)
- Wie es gebaut wird: [`docs/specs/`](docs/specs/)
- Regeln und Befehle für die Arbeit am Code: [`AGENTS.md`](AGENTS.md)
