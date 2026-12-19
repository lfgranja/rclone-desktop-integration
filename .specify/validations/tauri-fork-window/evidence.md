# Evidence — janela Tauri real contra o fork real

- **Data**: 2026-12-19
- **Venue**: host local; app em sandbox `bwrap` com Xvfb próprio (`:99`), D-Bus privado, `HOME`/`XDG_RUNTIME_DIR`/`/dev/shm` privados, sem acesso ao display ou à sessão do operador. Rede compartilhada apenas para o RC em loopback (`127.0.0.1:5599`).
- **App**: binário debug do Tauri + `dist/`, construídos do commits `a8ec929` (merge `0b3fbc7`, ancestral de `dev`).
- **Fonte do daemon**: fork pinado de `libs/infra/src/rc/provision.rs` com mount FUSE real de um remote local.

## Comandos e saídas `[EV]`

```text
# proveniência do fork (release pinada, /var/tmp/fork)
$ echo "7248173a…58c9  fork.zip" | sha256sum -c -
fork.zip: SUCESSO

$ rclone version | head -1
rclone v1.76.0-beta.10544.45a804510.001-vfs-file-status

# daemon + mount real (remote local criado por RC)
$ curl -u u:p -H 'Content-Type: application/json' -X POST 127.0.0.1:5599/mount/mount \
    -d '{"fs":"probe:/var/tmp/fork/app-probe/data","mountPoint":"/var/tmp/fork/app-probe/mnt"}'
{"mountPoint": "/var/tmp/fork/app-probe/mnt"}

# app no sandbox (bwrap --unshare-all --share-net, Xvfb :99, dbus-run-session)
$ RCLONE_RC_ENDPOINT=http://127.0.0.1:5599 RCLONE_CREDENTIAL_ROOT=/tmp/cred \
  RCLONE_DESKTOP_MOUNT_ROOT=/var/tmp/fork/app-probe /opt/app/rclone-desktop
# captura após 16 s:
$ import -window root window.png && convert window.png -crop 1024x768+0+0 window-crop.png
```

## Resultado observado `[EV]`

- A janela abre o **painel principal** ("Arquivos monitorados") contra o daemon real do fork, sem chrome de navegador na captura.
- O path do mount é consultado e mapeado: **`REMOTEONLY`** ("O arquivo existe apenas no remote.") — o `local: not_held` do fork (mapeado em `libs/infra/src/rc/contract/fork.rs`) vira `RemoteOnly` no painel.
- Contadores: 1 monitorado, 0 em voo, 0 falhas, 0 obsoletos; geração 0.
- Captura: `docs/media/tauri-fork-window/assets/tauri-fork-window.png` (1024×768, janela Tauri default).

## Limites

- Display virtual (Xvfb) e GL por software: interação real de mouse/teclado não é exercitada.
- Backend local montado por FUSE; remotes de nuvem seguem `[NV]`.
- A rede do sandbox é a do host (necessária ao loopback do RC); o isolamento provado aqui é de display, bus, home e runtime dir.
- A UI não tem marcador de mock por desenho: os indícios de execução real são a geração 0 e o path `/var/tmp/...` (fora dos fixtures e2e, que usam `/mnt/...` e geração ≥ 1) somados ao daemon real do fork com mount; isso é corroboração, não prova pelo artefato isolado.
