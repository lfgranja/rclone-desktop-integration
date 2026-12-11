# Roteiro — superfícies do Nautilus: lista e Yaru (ciclo 097)

| # | Passo | Esperado | Automatizável |
|---|---|---|---|
| 1 | `bash scripts/ci/nautilus_overlay_validate.sh` (3 estágios: grid Adwaita, lista via toggle, grid Yaru via `settings.ini`) | PASS nos 3; emblemas ≥20 px/cor; capturas inspecionadas visualmente (lista é lista, Yaru é Yaru) | sim (lab) |
| 2 | `bash verify.sh` | PASS (script entra no scan) | sim |
