# Sources — eixo: opções de montagem no diálogo

- **Pergunta decisória**: que evidência separa `go` de `defer/kill` para expor opções de mount (`vfsOpt`/`mountOpt`) no diálogo com perfil persistido?
- **Executado por**: subagente de pesquisa (evidência apenas; síntese no research.md), 2026-12-20.
- **Selos**: `[EV]` = doc/código/sonda local citados; `[NV]` = não confirmado ao vivo.

## Veredito por decisão

| Decisão | Veredito | Evidência decisiva |
|---|---|---|
| Passar opções tipadas em `vfsOpt`/`mountOpt` | **GO** | Superfície documentada/tipada no RC [1] e provada ao vivo (v1.76.1): mount com `vfsOpt`/`mountOpt` retorna `mountPoint` e opera [4]. |
| Formulário gerado de `options/info blocks=vfs,mount` | **GO** | `options/info` devolve `Name`, `FieldName`, `Type`, `Default`, `Examples`, `Required`, `Advanced` por opção [1][4]; o conjunto varia por versão/fork. |
| Validar no cliente | **GO (obrigatório)** | rclone valida tipo, mas **ignora chaves desconhecidas dentro de `vfsOpt`/`mountOpt`** (só flat desconhecido é rejeitado: `unknown parameters: bogus`) [4]. |
| Expor `allow-other`, `read-only`, `cache-mode` | **GO com guarda-corpo** | `allow-other` falha sem `user_allow_other` em `/etc/fuse.conf` [4]; cache grava em disco [2]; read-only faz escrita falhar [2][4]. |
| Perfil persistido em `Preference` | **DEFER (fatia própria)** | `FileStateStore` não é fiado no app; ADR 0008 exige ciclo próprio [6]. |
| Passthrough cru (`option`/`fuse_flag`), `daemon*`, `debug_fuse` | **KILL** | `option` = `-o` cru ao FUSE; `daemon*` é caminho de CLI [2][4]. |
| Ler/editar opções do mount vivo | **KILL** | `mount/listmounts` devolve só `Fs`, `MountPoint`, `MountedOn` [1][4] → sem read-back. |

## 1. Superfície do `mount/mount` `[EV]`

Parâmetros: `fs`, `mountPoint` (obrigatórios), `mountType` (`mount|cmount|mount2`), `_config`/`_filter`; opções em `vfsOpt`/`mountOpt` aninhados ou flat (aninhado tem precedência) [1].

**Regra provada ao vivo (crítica):** no bloco **aninhado** (`vfsOpt`/`mountOpt`) valem os **FieldName Go** (`CacheMode`, `AllowOther`); no formulário **flat** valem os **Name** de CLI (`vfs_cache_mode`). Usar o Name no aninhado é **silenciosamente ignorado** (`vfsOpt:{"vfs_cache_mode":"writes"}` não aplica; `{"CacheMode":"writes"}` aplica com `diskCache` aparecendo). Reciprocamente, flat `CacheMode` é rejeitado como parâmetro desconhecido [4].

`mountOpt` (v1.76.1, 22 opções): `allow_idmap`, `allow_non_empty`, `allow_other`, `allow_root`, `async_read`, `attr_timeout`, `daemon`, `daemon_timeout`, `daemon_wait`, `debug_fuse`, `default_permissions`, `devname`, `direct_io`, `fuse_flag`, `max_read_ahead`, `mount_case_insensitive`, `network_mode`, `noappledouble`, `noapplexattr`, `option`, `volname`.

`vfsOpt` (33 opções): `no_modtime`, `no_checksum`, `no_seek`, `dir_cache_time`, `vfs_refresh`, `poll_interval`, `read_only`, `vfs_links`, `vfs_cache_mode` (off|minimal|writes|full), `vfs_cache_poll_interval`, `vfs_cache_max_age`, `vfs_cache_max_size` (-1 = off), `vfs_cache_min_free_space`, `vfs_read_chunk_size`, `vfs_read_chunk_size_limit`, `vfs_read_chunk_streams`, `dir_perms`, `file_perms`, `link_perms`, `vfs_case_insensitive`, `vfs_block_norm_dupes`, `vfs_write_wait`, `vfs_read_wait`, `vfs_write_back`, `vfs_read_ahead`, `vfs_used_is_size`, `vfs_fast_fingerprint`, `vfs_disk_space_total_size`, `umask`, `uid`, `gid`, `vfs_handle_caching`, `vfs_metadata_extension`.

A lista é a fotografia do daemon local (v1.76.1); o fork do app não foi sondado `[NV]`.

## 2. Seguras × exigem cuidado

- **Seguras**: `volname`, `attr_timeout`, `async_read`, `max_read_ahead`, `vfs_read_chunk_*`, `vfs_read_wait`, `vfs_write_wait`, `vfs_handle_caching`, `dir_cache_time`, `no_modtime`, `no_checksum`, `no_seek`, `vfs_fast_fingerprint`.
- **Cuidado**: `allow_other`/`allow_root`/`default_permissions`/`uid`/`gid`/`umask`/perms (quem enxerga/escreve; allow-other sem fuse.conf falha o mount), `read_only` (protege mas escrita falha), `vfs_cache_mode=writes|full` (usa disco; max-size default ilimitado), `vfs_cache_max_*`, `direct_io`, `allow_non_empty`, flags de plataforma.
- **Nunca no diálogo comum**: `option`, `fuse_flag`, `daemon*`, `debug_fuse`.

## 3. Validação `[EV]`

`options/info blocks=vfs,mount` como schema em runtime (cache por sessão; fallback allow-list `[NV]`); validadores por tipo no domínio (bool estrito; uint32 rejeita string/negativo; Duration string Go ou ns; SizeSuffix **string com sufixo** - inteiro no RC = bytes, na CLI = KiB; CacheMode enum; FileMode octal/decimal; Tristate; stringArray). Rejeitar nomes desconhecidos no cliente; enviar só uma forma (aninhada OU flat); mapear erro do rclone para mensagem sanitizada (hoje colapsa em `"unable to mount rclone remote"`, `remotes.rs`); pré-checagens (mount point livre, allow-other só com fuse.conf, cache dir gravável); pós-condição em `mount/listmounts`.

## 4. Persistência do perfil

Perfil = intenção (mapa remote → opções tipadas) cabe em `Preference` (`model.rs` L305-317), **não** estado operacional (que fica no rclone). DEFER porque o store não é fiado (ADR 0008 item 4). Se fiar: estender `Preference`, atualizar os conversores e testes; o store rejeita chaves estranhas → sem compatibilidade para trás; reconciliar contra `/config/listremotes`; nunca usar o perfil para responder "está montado?". KILL: gravar no config do rclone ou em `localStorage` sem ADR.

## 5. Riscos e limites `[EV]`

Sem read-back; chaves desconhecidas silenciosas; timeout de 5 s do `HttpRcClient` vs `mount/mount` lento (falso negativo com mount criado); allow-other amplia acesso local; cache em disco ilimitado pode esgotar; passthrough cru anula validação; drift de versão/fork (`options/info` é a única fonte confiável); migração do `Preference` sem versão quebra downgrade.
`[NV]`: superfície do fork, `daemon*` via RC, comportamento em Windows/macOS, unmount com arquivos abertos.

## 6. Fontes (acesso 2026-12-20)

1. RC docs — https://rclone.org/rc/ (`mount/mount`, `mount/listmounts`, `mount/unmount`, `mount/types`, `options/info`, `options/get`, Data types).
2. rclone mount docs — https://rclone.org/commands/rclone_mount/.
3. rclone docs (global) — https://rclone.org/docs/ ("Size options").
4. Sonda ao vivo `rclone v1.76.1` local: `options/info blocks=vfs,mount`; mounts reais em `/tmp` com `vfsOpt`/`mountOpt`; valores inválidos; `allow_other` sem fuse.conf; read-only. Executada 2026-12-20.
5. Código do repo em `468da80`: `libs/infra/src/rc/http_client.rs` (L28, L780-812, L886-919), `apps/desktop/src-tauri/src/commands/remotes.rs` (L327-401), `libs/domain/src/ports.rs` (L136-152), `libs/domain/src/model.rs` (Preference ~L305-317; MountEntry L523).
6. ADR 0008 — `docs/adr/0008-preference-nao-fiado.md`.
7. AGENTS.md do repo.
