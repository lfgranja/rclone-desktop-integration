# Sources — eixo 1: capacidades do rclone não expostas

- **Pergunta decisória**: que métodos/recursos o rclone já oferece e o rcloneDI ainda não expõe, com que impacto e esforço?
- **Selos**: `[EV]` = confirmado na doc primária (rclone.org/rc, docs); `[NV]` = visto só em snippet de busca, não aberto.
- **Executado por**: subagente de pesquisa (evidência apenas; síntese no research.md do orquestrador), 2026-12-20.

## Fontes (todas acessadas em 2026-12-20)

| ID | Título | URL |
|----|--------|-----|
| S1 | Remote Control / API — rclone docs | https://rclone.org/rc/ |
| S2 | rc.md (fonte das docs, master) — rclone/rclone | https://raw.githubusercontent.com/rclone/rclone/master/docs/content/rc.md |
| S3 | rclone mount — rclone docs | https://rclone.org/commands/rclone_mount/ |
| S4 | Overview of cloud storage systems (Optional Features) | https://rclone.org/overview/ |
| S5 | Global flags — rclone docs | https://rclone.org/docs/ |
| S6 | Issue #5816 — "Query rclone mount VFS stats via rclone remote control API" `[NV]` | https://github.com/rclone/rclone/issues/5816 |
| S7 | Fórum rclone — "Rclone rc vfs/stats - show file path" `[NV]` | https://forum.rclone.org/t/rclone-rc-vfs-stats-show-file-path/31138 |
| S8 | Fórum rclone — "Mount vfs cache to get details" `[NV]` | https://forum.rclone.org/t/mount-vfs-cache-to-get-details/45175 |
| S9 | Fórum rclone — "[SOLVED] File operation backlog size during mount" `[NV]` | https://forum.rclone.org/t/solved-file-operation-backlog-size-during-mount/41186 |
| S10 | Fórum rclone — "Show the actual upload progress in Windows Explorer?" `[NV]` | https://forum.rclone.org/t/show-the-actual-upload-progress-in-windows-explorer/53697/3 |

S1 e S2 são o mesmo corpo de docs em dois pontos de publicação; onde só há essas duas, trate como uma fonte oficial primária.

## Já expostos hoje

`config/create|update|delete|listremotes|oauthstatus|oauthstop`, `core/stats`, `job/status`, `job/stop`, `mount/mount|unmount|listmounts`, `operations/about|copyfile|fsinfo|publiclink`, `vfs/refresh` (e o `vfs/file-status` do fork).

## A. Operações de arquivos em remotos

| # | Recurso | Método/flag exato | O que permitiria no app | Fontes | Impacto | Esforço |
|---|---------|-------------------|--------------------------|--------|---------|---------|
| 1 | Navegador de arquivos remoto | `operations/list`, `operations/stat` | Navegar pastas/arquivos de qualquer remote (tamanho, mtime, mime, hash) sem montar | S1, S2 | **alto** — hoje o painel só conhece caminhos montados | **alto** — árvore, paginação, estados vazio/erro e validação de payload |
| 2 | CRUD de diretórios/arquivos remotos | `operations/mkdir`, `rmdir`, `rmdirs`, `deletefile`, `delete`, `purge` | Criar/apagar pastas e arquivos direto no remote, com confirmação | S1, S2 | **alto** | **médio** — exige UX de confirmação destrutiva |
| 3 | Cópia/movimento/sync como jobs | `sync/copy`, `sync/move`, `sync/sync` com `_async: true` + `job/status`, `job/stop` | Disparar transferências (server-side quando o backend suporta) e acompanhar/cancelar | S1, S2 | **alto** | **médio** — `job/status`/`job/stop` já existem |
| 4 | Upload pelo app | `operations/uploadfile` (multipart) | Enviar arquivos locais a qualquer remote sem montar | S1, S2 | **médio** | **médio** |
| 5 | Copiar URL para o remote | `operations/copyurl` (`url`, `autoFilename`) | Baixar uma URL direto para o remote | S1 | **médio** | **baixo** |
| 6 | Verificação de integridade | `operations/check` (`_async`, `size-only`, `download`) | Comparar dois caminhos, listar faltantes/diferentes | S1, S2 | **médio** | **baixo** |
| 7 | Hash de arquivo/diretório | `operations/hashsum`, `hashsumfile` | Exibir/checar MD5, SHA1 etc. por arquivo ou pasta | S1, S4 | **médio** | **baixo** |
| 8 | Tamanho de diretório | `operations/size` | Contar arquivos/bytes de uma pasta antes de copiar | S1, S2 | **médio** | **baixo** |
| 9 | Esvaziar lixeira do backend | `operations/cleanup` | Esvaziar trash de remotes que suportam `CleanUp` (gate por `operations/fsinfo`) | S1, S4 | **médio** | **baixo** |
| 10 | Comandos específicos do backend | `backend/command` (via `CommandHelp`) | Expor ações nativas (link, trash/restore, versionamento…) | S1, S4 | **alto** | **alto** — UI dinâmica |
| 11 | Revogar link público | `operations/publiclink` com `unlink: true` (o `expire` já é enviado pelo app quando há prova gravada: `libs/infra/src/rc/http_client.rs:346`; o broker não o usa) | Revogar link criado; expiração continua dependendo de prova do backend | S1, S4 | **médio** | **baixo** |
| 12 | Mover/renomear arquivo no remote | `operations/movefile` | Renomear/mover server-side | S1, S4 | **médio** | **baixo** |

## B. VFS e mount

| # | Recurso | Método/flag exato | O que permitiria no app | Fontes | Impacto | Esforço |
|---|---------|-------------------|--------------------------|--------|---------|---------|
| 13 | Painel de saúde do cache VFS | `vfs/stats` | Uso do cache, arquivos com erro, uploads pendentes e opções efetivas por mount | S1, S6, S7, S8 | **alto** | **baixo** |
| 14 | Fila de uploads do VFS | `vfs/queue`, `vfs/queue-set-expiry` | Listar pendências de write-back e adiantar/atrasar upload | S1, S9, S10 | **médio** | **baixo** |
| 15 | Invalidar cache de diretório | `vfs/forget` (tudo, `file=`, `dir=`) | Forçar releitura após mudança externa | S1, S3 | **médio** | **baixo** |
| 16 | VFS ativos e poll-interval | `vfs/list`, `vfs/poll-interval` | Ver quais VFS existem e ajustar/desligar o polling | S1, S3 | **baixo** | **baixo** |
| 17 | Opções de cache no diálogo de montagem | `mount/mount` com `vfsOpt`/`mountOpt`: `vfs-cache-mode`, `-max-size`, `-max-age`, `-min-free-space`, `-poll-interval`, `-write-back`, `-read-ahead`, `-read-chunk-size`, `-read-chunk-streams`, `allow-other`, `read-only`, `volname` | Montar com cache explícito e salvar perfil por remote | S1, S3 | **alto** | **médio** |
| 18 | Tipos de mount e desmontar tudo | `mount/types`, `mount/unmountall` | Escolher fuse3/mount2 disponível e "desmontar tudo" seguro | S1, S3 | **médio** | **baixo** |
| 19 | Espaço em disco do cache | `core/du` (`dir`) + `vfs/stats.diskCache` | Livre/total do disco do cache e alerta antes de encher | S1, S3 | **médio** | **baixo** |

## C. Core, jobs e configuração

| # | Recurso | Método/flag exato | O que permitiria no app | Fontes | Impacto | Esforço |
|---|---------|-------------------|--------------------------|--------|---------|---------|
| 20 | Limitador de banda em runtime | `core/bwlimit` (`rate=off`/`1M`/`1M:100k`) | Aplicar/consultar limite durante mounts e transferências | S1, S5 | **médio** | **baixo** |
| 21 | Histórico de transferências e reset | `core/transferred`, `core/stats-reset` | Ver o que terminou (e erros) depois da lista ativa; zerar contadores | S1, S2 | **médio** | **baixo** |
| 22 | Painel de jobs | `job/list`, `job/stopgroup` (consulta pontual; nunca polling contínuo) | Ver jobs em execução/recentes com `executeId` e cancelar por grupo | S1, S2 | **médio** | **baixo** |
| 23 | Diagnóstico do daemon | `core/version`, `core/memstats`, `core/pid`, `config/paths` | Tela "sobre": versão do rclone/Go/OS, memória, PID, caminhos | S1, S2 | **médio** | **baixo** |
| 24 | Formulário dinâmico de remoto | `config/providers` (+ `options/info`) | Seletor de backend com campos tipados, defaults e avançados, no lugar de texto livre | S1, S2 | **alto** | **médio** |
| 25 | Descoberta dinâmica de métodos RC | `rc/list` | Enumerar em runtime o que o fork expõe e esconder o ausente | S1, S2 | **médio** | **baixo** |

## Ressalvas

- O app fala com um fork (`RCLONE_RC_CONTRACT=Fork`); a disponibilidade de cada método no fork é `[NV]` até teste ao vivo.
- A RC API equivale a acesso de shell ao usuário do rclone (S1, Security): `operations/purge|delete`, `backend/command` e `core/command` exigem confirmação explícita e gate por `operations/fsinfo`.
- Issues/fóruns marcados `[NV]` foram vistos só em snippet de busca.
