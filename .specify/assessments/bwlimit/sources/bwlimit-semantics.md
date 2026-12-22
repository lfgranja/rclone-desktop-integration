# Source: bwlimit-semantics

## Upstream (docs primárias)

https://rclone.org/docs/#bwlimit-bwtimetable (acesso 2026-12-22, doc atualizada 2026-11-23):

- Rate em **bytes/s** (não bits/s); sufixos binários (`K` = KiB); número nu = KiB/s; `0` = sem limite.
- `10M` limita ambos; `10M:100k` = `UP:DOWN`; `off` remove um lado (`10M:off`).
- Tabela de horários aceita na flag, **não** no RC (`core/bwlimit` aceita só uma banda) - https://rclone.org/rc/ (2026-12-09).
- Vale para o processo inteiro (global do daemon), não por job/remote; `SIGUSR2` alterna; com RC, `core/bwlimit rate=1M` muda ao vivo.
- `--bwlimit-file` é um limite separado por arquivo.

## Repositório (read-only)

- Nenhum controle, porta, comando Tauri ou UI de bwlimit existe (`grep bwlimit|bandwidth` em `libs/*.rs` fora de testes, `apps/desktop/src-tauri`, `apps/desktop/src`).
- Uso só em testes (`real_rcd_integration.rs:253,361` com `--bwlimit 1M` ignorado) e comentários.
- Sonda anterior do fork registra `core/bwlimit` entre 98 métodos (`.specify/validations/fork-method-probe/`).
