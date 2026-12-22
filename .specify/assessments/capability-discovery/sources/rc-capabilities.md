# Source: rc-capabilities

- `rc/list` no fork pinado e no stock 1.76.1 (`rclone rcd --rc-no-auth`, 2026-12-21): `{"commands":[{"Path":"backend/command","Title":...,"NoAuth":false,"Help":...}, ...]}` - a lista de métodos RC que o daemon serve `[EV]`.
- `operations/fsinfo` com `{"fs":"/"}`: `{"Features":…,"Hashes":…,"MetadataInfo":…,"Name":…,"Precision":…,"Root":…,"String":…}` `[EV]`.
- `AGENTS.md` (ALVO): o snapshot de transferências nunca polla `/job/list`; features degradam honestamente quando o endpoint não existe.
- `feature-scan-20261220/research.md` (fila #9): habilitante, pré-requisito do #7 (navegador/operações).
