# Roteiro — lab FUSE real (venue R$0)

**Escopo:** decisão da entrevista SWE de 2026-12-13, Item 3 — prover venue R$0 já, começando pelo FUSE real (hoje `[NV]` nos `validate.md` por "sem permissão `fusermount3`" neste host). Venue: host local (`/dev/fuse` + `fusermount3`), mount daemon do rclone sobre diretório local temporário; nenhum dado do usuário envolvido.
**Executor:** `scripts/ci/fuse_real_lab.sh` (opt-in, fora do `verify.sh`, como os demais probes).

| Passo | Ação | Resultado esperado | Automatizável? |
|---|---|---|---|
| 1 | Pré-condições: `rclone`, `fusermount3`, `/dev/fuse` presentes | Versões impressas | Sim |
| 2 | `rclone mount <src> <mnt> --daemon --vfs-cache-mode full` + poll de prontidão | `hello.txt` visível no mount | Sim |
| 3 | Ler arquivo através do mount | Conteúdo igual ao semeado | Sim |
| 4 | Escrever arquivo novo através do mount; poll ≤20s no source (write-back assíncrono, default 5s) | Arquivo e conteúdo idênticos no source | Sim |
| 5 | `fusermount3 -u` + cleanup do diretório temporário | Não é mais mountpoint; nenhum resíduo | Sim |

**Rollback:** reverter o PR; o lab não deixa estado (trap de cleanup desmonta e remove o temporário).
