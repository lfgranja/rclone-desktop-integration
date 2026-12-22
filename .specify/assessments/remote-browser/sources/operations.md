# Source: operations

- Sonda ao vivo do fork pinado (`v1.76.0-beta.10544.45a804510`), `rclone rcd --rc-no-auth`, 2026-12-21, fs local `/tmp/.../data`: `operations/list` → `{"list":[...]}`; `operations/stat`, `operations/mkdir`, `operations/movefile`, `operations/delete` → 200; `sync/copy` com `_async:true` → 200 (devolve job).
- `operations/fsinfo` (spec 019) anuncia features por fs - é o gate natural para desabilitar o que o backend não suporta.
- `AGENTS.md` (ALVO): o app aciona o rclone via RC e mostra o resultado; nunca vira motor de sync; operações destrutivas exigem confirmação.
- `feature-scan-20261220/research.md` (fila #7): concorrente #11 alto, dor #5/#14, esforço médio-alto.
