# Evidence — fork real + daemon real: contrato de status do produto

- **Data**: 2026-12-19
- **Venue**: host local (sem display; daemon headless + mount FUSE real)
- **Objetivo**: fechar o `[NV]` "fork-contract paths against a real daemon" no nível do cliente/parser do produto, usando o binário do fork pinado em `provision.rs`.

## Proveniência do binário

- URL pinada: `https://github.com/lfgranja/rclone/releases/download/v1.76.0-beta.10544.45a804510.001-vfs-file-status/rclone-v1.76.0-beta.10544.45a804510.001-vfs-file-status-linux-amd64.zip`
- SHA-256 conferido contra `PINNED_SHA256` (`7248173a…58c9`): `echo "7248173a06fc5bd455168f003f884f0fc64ae6e318c984069d8ae19c612358c9  fork.zip" | sha256sum -c -` → **SUCESSO** `[EV]`.
- `rclone version` → `rclone v1.76.0-beta.10544.45a804510.001-vfs-file-status` (linux/amd64) `[EV]`.
- Nota de ambiente: `/tmp` estava 100% cheio por artefatos de outras sessões (não tocados); o download e os testes rodaram com `TMPDIR=/var/tmp`.

## Suíte de integração do produto contra o fork

```bash
TMPDIR=/var/tmp RCLONE_BIN=/var/tmp/fork/rclone-v1.76.0-beta.10544.45a804510.001-vfs-file-status-linux-amd64/rclone \
  cargo test -p rclone-infra --locked --test real_rcd_integration -- --ignored --test-threads=1
```

`[EV]` `test result: ok. 6 passed; 0 failed` — inclui `real_rcd_completed_copy_appears_as_finished`, `real_rcd_transfer_snapshot_tracks_only_real_transfers`, `real_rcd_config_crud_roundtrip`, `real_rcd_disconnect_degrades_then_reconnect_recovers`, `real_rcd_failed_copy_appears_as_failed`, `real_rcd_wrong_password_is_unauthorized`.

(Primeira tentativa sem `TMPDIR` falhou com `StorageFull` em 4 testes; repetida com espaço disponível, 6/6.)

## `/vfs/file-status` contra mount FUSE real

Setup: `rcd` do fork com auth em loopback, remote local criado por RC, `mount/mount` real, depois consulta com o corpo que o app envia (`{"paths":[...]}`).

```bash
curl -sS -u u:p -H 'Content-Type: application/json' \
  -X POST http://127.0.0.1:5599/vfs/file-status -d '{"paths":["<path>"]}'
curl -sS -u u:p -H 'Content-Type: application/json' -X POST http://127.0.0.1:5599/mount/listmounts -d '{}'
```

- Status de arquivo `[EV]`:
  ```json
  {"statuses":[{"bytes":{"total_held":0,"total_size":6,"unbroken_run":0},"local":"not_held","path":"/var/tmp/fork/probe/mnt/probe.txt","upload":"not_tracked"}]}
  ```
  Formato exatamente o do contrato fork (`statuses[]` com `path`/`local`/`upload`/`bytes`), aceito por `parse_contract`.
- Dois paths sem `fs` `[EV]`: `{"error":{"code":"ambiguous_mount","message":"multiple paths provided but no fs parameter"}}`.
- `mount/listmounts` `[EV]`: devolve o mount point real com `Fs`, `MountPoint`, `MountedOn`.
- Path fora de qualquer mount `[EV]`: `outside_any_mount` (fail-closed).

## Limites

- A **janela do app Tauri** contra o fork não foi exercitada (o `[NV]` de interação real de janela permanece); o que se prova aqui é o cliente RC + parser do produto contra o daemon real do fork.
- Binário do fork em `/var/tmp` (efêmero); não foi instalado no sistema.
- Status por arquivo no Android não é afetado por esta sessão.
