# Evidence — status de remote de nuvem pelo produto

- **Data**: 2026-12-20
- **Venue**: host local; daemon do fork pinado com `rcd` em loopback (usa o `rclone.conf` do operador implicitamente: o agente nunca lê o config), mount **read-only** de `onedrive:` em `/var/tmp/fork/cloud-mnt` (`mountOpt: {"ReadOnly": true}`), e o app Tauri em sandbox `bwrap` com Xvfb/D-Bus/HOME privados; rede do host apenas para o RC em loopback. Nenhuma janela na tela do operador.

## Comandos e saídas `[EV]`

```text
$ rclone listremotes        # no host, nomes apenas
onedrive:
memprobe:

$ curl -u u:p -H 'Content-Type: application/json' -X POST 127.0.0.1:5599/mount/mount \
    -d '{"fs":"onedrive:","mountPoint":"/var/tmp/fork/cloud-mnt","mountOpt":{"ReadOnly":true}}'
{"mountPoint": "/var/tmp/fork/cloud-mnt"}

$ curl -u u:p ... /vfs/file-status -d '{"paths":["<arquivo real do mount>"]}'
# filtrado: só os campos de estado, sem o path
[{"bytes":{"total_held":0,"total_size":4397849,"unbroken_run":0},"local":"not_held","upload":"not_tracked"}]
```

## Resultado observado `[EV]`

- O daemon do fork respondeu status para um arquivo real do OneDrive (4.397.849 bytes): `local: not_held`, `upload: not_tracked`.
- O app mapeou para **`REMOTEONLY`** ("O arquivo existe apenas no remote.") no painel, com geração 0 e 1 monitorado, 0 em voo, 0 falhas.
- Raiz do mount listou 142 entradas (contagem apenas; nenhum nome foi impresso ou versionado).
- Captura em `docs/media/cloud-remote-product-status/assets/window-redacted.png` com o caminho do arquivo **redigido** na imagem.

## Limites

- Um backend de nuvem (OneDrive), mount read-only, um arquivo consultado; % e upload em nuvem não foram exercitados.
- Display virtual com GL por software; a captura é da webview real.
- O caminho foi omitido de toda saída e redigido na imagem (PII).
