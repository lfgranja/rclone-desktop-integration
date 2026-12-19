# Evidence — janela Tauri real contra o fork real

- **Data**: 2026-12-19
- **Venue**: host local; app em sandbox `bwrap` com Xvfb próprio (`:99`), D-Bus privado, `HOME`/`XDG_RUNTIME_DIR`/`/dev/shm` privados, sem acesso ao display ou à sessão do operador. Rede compartilhada apenas para o RC em loopback (`127.0.0.1:5599`).
- **Fonte do daemon**: fork pinado de `libs/infra/src/rc/provision.rs` (`v1.76.0-beta.10544.45a804510.001-vfs-file-status`, SHA-256 conferido) com mount FUSE real de um remote local.
- **Como**: `rcd` do fork com auth, remote local criado por RC, `mount/mount` real, app Tauri debug + `dist/` servido no devUrl com redirect para `/?paths=<mount>/panel.txt`, `RCLONE_CREDENTIAL_ROOT` e `RCLONE_DESKTOP_MOUNT_ROOT` apontando para o mount. Captura com ImageMagick no root do Xvfb.

## Resultado `[EV]`

- A janela abre o **painel principal** ("Arquivos monitorados") contra o daemon real do fork.
- O path do mount é consultado e mapeado: **`REMOTEONLY`** com a legenda "O arquivo existe apenas no remote." — o `local: not_held` do fork vira `RemoteOnly` pelo contrato canônico, sem mock.
- Contadores: 1 monitorado, 0 em voo, 0 falhas, 0 obsoletos; geração reportada pelo painel.
- Captura: `docs/media/tauri-fork-window/assets/tauri-fork-window.png` (1024×768, janela Tauri default).

## Limites

- Display virtual (Xvfb) e GL por software: interação real de mouse/teclado não é exercitada.
- Backend local montado por FUSE; remotes de nuvem seguem `[NV]`.
- A rede do sandbox é a do host (necessária ao loopback do RC); o isolamento provado aqui é de display, bus, home e runtime dir.
