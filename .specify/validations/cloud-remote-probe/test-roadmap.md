# Roteiro de Testes — cloud-remote-probe (005/006)

- **Escopo**: provar o cenário contra um remote de nuvem real configurado (`onedrive:`), sem escrever nada, e verificar se o caminho de status do produto funciona contra ele.
- **Item de backlog**: `[NV]` "cenários contra remote de nuvem real" (`OBJETIVO.md` §9/P3, `ROADMAP.md` §4/M3, `AGENTS.md`).
- **Pré-condições**: remote de nuvem configurado no rclone do usuário; FUSE; rclone stock do host e rclone 1.76.1 pinado (SHA-256 de `libs/infra/src/rc/provision.rs`); porta RC em loopback com auth.
- **Superfície**: CLI/HTTP (rclone RC). **Automatizável**: sim.

## Passos

| # | Ação | Resultado esperado | Automatizável |
|---|---|---|---|
| 1 | `rclone lsd onedrive:` e `rclone about onedrive:` | remote acessível; cota legível | sim |
| 2 | `rclone mount onedrive: <dir> --read-only --rc --rc-addr ... --rc-user/--rc-pass` | monta e lista o root | sim |
| 3 | `rclone rc rc/list` e filtrar `vfs/*` | inventário dos métodos VFS |
| 4 | `curl /vfs/file-status` com um path real do mount | status canônico do arquivo | sim |
| 5 | repetir 3–4 com o binário 1.76.1 pinado | mesmo inventário/comportamento | sim |
| 6 | `fusermount -u <dir>` | desmonta limpo | sim |

## Rollback

`fusermount -u`; nada é escrito em nenhum passo (mount `--read-only`, sem comandos de escrita).

## Evidência

`evidence.md` neste diretório.
