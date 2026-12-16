# Evidência — cloud-remote-probe (005/006)

- **Data**: 2026-12-16
- **Base**: `origin/dev = 1230f27` (head do PR: `11c3dcc`)
- **Ambiente**: Fedora 44; rclone do host `v1.75.2`; rclone pinado `v1.76.1` (zip oficial com SHA-256 `76e009a1d5d9325eeec3f9e0f6140c48f7b06a8cc66cec4d8ce8f1024ffa6c31`, idêntico ao `PINNED_SHA256` de `libs/infra/src/rc/provision.rs` em `origin/dev`); remote `onedrive:` no config do usuário; mount read-only em `/tmp/opencode/od-mount`.

## Passos observados

| # | Comando | Saída observada | Veredito |
|---|---|---|---|
| 1 | `rclone lsd onedrive:` | listagem de diretórios (nomes redigidos), exit 0 | PASS |
| 1 | `rclone about onedrive:` | `Total: 1.005 TiB`, `Used: 102.900 GiB`, `Free: 926.100 GiB` | PASS |
| 2 | `rclone mount onedrive: /tmp/opencode/od-mount --read-only --rc --rc-addr 127.0.0.1:5574 [--rc-user/--rc-pass <auth>]` | `mountpoint -q` = montado; `ls` do root lista os diretórios do remote | PASS |
| 2b | mesmo mount com o binário 1.76.1 (porta 5575) | root listado pelo `ls`; RC respondeu | PASS |
| 3 | `rclone rc rc/list` (1.75.2) | `vfs/forget list poll-interval queue queue-set-expiry refresh stats` — **sem** `vfs/file-status` nem `vfs/dir-status` | PASS (inventário) |
| 4 | `curl /vfs/file-status` (1.75.2) | `404 {"error":"couldn't find method \"vfs/file-status\""}` | **FAIL** |
| 5 | `rclone rc rc/list` (1.76.1) | mesma lista de 7 métodos VFS, **sem** `vfs/file-status` | PASS (inventário) |
| 6 | `fusermount -u` | desmontado | PASS |

## Conclusão

- **`[EV]`**: o remote de nuvem real está acessível e montável **read-only** neste host, com o rclone stock e com a versão pinada do produto (checksum conferido). Nada foi escrito.
- **BLOCKED**: o caminho de status do produto (`/vfs/file-status`) é **específico do fork** do rclone; nem o stock 1.75.2 nem o 1.76.1 expõem qualquer método VFS de status. O binário do fork não está disponível neste host, então a consulta do produto contra a nuvem real não pode ser provada aqui.
- **Próxima ação (SWE)**: fornecer o binário do fork (ou um ambiente onde ele exista) para fechar o cenário; caso contrário, o item permanece `[NV]` parcial com a parte read-only provada.

## Limites

- Só o root do mount foi listado; nenhuma operação de escrita foi executada (mount `--read-only`).
- A prova cobre um provedor (`onedrive:`) e uma sessão.
