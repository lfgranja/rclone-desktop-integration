# Source: rc-endpoints

- Sonda ao vivo do fork pinado (`v1.76.0-beta.10544.45a804510`), `rclone rcd --rc-no-auth`, 2026-12-21: `core/transferred` → `{"transferred": []}`; `core/stats-reset` → 200; `mount/unmountall` → 200; `job/list` → `{"executeId", "finishedIds", "jobids", "runningIds"}`.
- `AGENTS.md` (ALVO): o snapshot de transferências lê só `core/stats`; nunca pollar `/job/list` (teste fixa zero requisições).
- `feature-scan-20261220/research.md` (fila #4): dor #7 alta, concorrente #10 alto, esforço baixo.
