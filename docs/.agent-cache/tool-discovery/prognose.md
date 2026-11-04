# Prognose skill discovery, 2026-10-30

Read-only discovery of Agent Skills for sports prediction modelling. Nothing installed. Fetched content treated as data. 0 of 4 web searches used (npx skills find covered all terms).

Verification key: "verified" = present in the repo listing from `npx -y skills add <repo> --list` (existence only, content not reviewed). "find only" = returned by `npx -y skills find`, repo not listed.

## Already installed (not offered)

Relevant to this topic, nothing on the list above is already installed (installed set: no ML, stats or sports skills).

## LightGBM / gradient boosting / XGBoost

- tondevrel/scientific-agent-skills@xgboost-lightgbm: training and tuning for both libraries. verified (~478 installs)
- databricks/databricks-agent-skills@databricks-ml-training: ML training, Databricks-oriented. find only
- alirezarezvani/claude-skills@senior-data-scientist: general data science, mentions XGBoost. find only

## Probability calibration

- sports-data-hq/hockey-skills@probability-calibration: sports-specific calibration of model probabilities. verified
- puckapi/claude-sports-analytics@probability-calibration: same topic, very low installs. find only

## Survival / hazard models

- k-dense-ai/scientific-agent-skills@scikit-survival: Cox, random survival forests, etc. verified
- tondevrel/scientific-agent-skills@lifelines: Kaplan-Meier, Cox, parametric survival. verified (listed as "lifelines" in repo)
- davila7/claude-code-templates@scikit-survival: same library, more installs. find only

## SHAP explanations

- k-dense-ai/scientific-agent-skills@shap: SHAP values for tree and linear models. verified
- davila7/claude-code-templates@shap: find only (~368 installs)
- tondevrel/scientific-agent-skills@sklearn-explainability: sklearn-side explainability, adjacent. verified

## Rating systems (Elo / Glicko)

- sports-data-hq/hockey-skills@elo-engineering: Elo for hockey, adaptable to boxing. verified
- puckapi/claude-sports-analytics@elo-engineering: same name, low installs. find only
- Glicko: nothing found.

## Sports betting model / odds / backtesting

- sports-data-hq/hockey-skills@model-building: model training workflow for game prediction. verified
- sports-data-hq/hockey-skills@odds-analysis: implied probability, de-vig, market comparison. verified
- sports-data-hq/hockey-skills@backtesting: walk-forward historical testing of betting strategies, refuses in-sample testing. verified
- sports-data-hq/hockey-skills@walk-forward-validation: walk-forward validation. verified
- wshobson/agents@backtesting-frameworks: general backtesting frameworks, not sports-specific. find only (~17K installs)

## Polars / Parquet

- k-dense-ai/scientific-agent-skills@polars: Polars usage. verified (~2.1K installs)
- tondevrel/scientific-agent-skills@polars: Polars usage. verified
- k-dense-ai/scientific-agent-skills@polars-bio: bioinformatics-oriented, low fit. verified

## Notes

- sports-data-hq/hockey-skills is the only sports-specific repo that covers most of the list (calibration, Elo, backtesting, odds, model building). It is hockey-focused, so its content would need adapting to boxing.
- Several listed skills (e.g. the tondevrel and k-dense scientific bundles) are broad multi-library packs. Their skill files had YAML parse warnings during listing, which were skipped by the CLI; these are not blockers for the skills named above but are worth knowing.
- Nothing found for: Glicko rating, Parquet-specific handling beyond Polars.
