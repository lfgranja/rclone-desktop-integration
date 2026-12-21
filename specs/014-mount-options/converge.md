# Converge: 014 mount-options

Registro append-only do que a implementação convergiu além do plano original.

- 2026-12-20: o schema real anunciado pelo daemon difere do que o assessment supôs: `vfs_cache_mode` tem `Type: "CacheMode"` com `Examples` strings (`off/minimal/writes/full`), não `int`. Convergência: o domínio ganhou `MountOptionType::Enum` com exemplos anunciados, validando o valor contra eles; o envio no `vfsOpt` usa a string do exemplo (provado ao vivo: `{"CacheMode":"writes"}` aplica, `vfs/stats` reporta `CacheMode=2`).
- 2026-12-20: a UI do diálogo convergiu para um painel inline por remote no `RemoteManager` (botão "Opções"), sem rota nem modal novo; o schema é lido por abertura do painel.
- 2026-12-20: `core/du`/`options/info` não existem no rclone v1.60.1 (apt do CI); o teste ao vivo é capability-aware por versão e declara o skip.
