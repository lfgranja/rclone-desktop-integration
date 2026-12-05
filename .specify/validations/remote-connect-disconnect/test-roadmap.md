# Roteiro de testes — remote-connect-disconnect (ciclo 042)

## Objetivo
Fechar FR-010 parcial: conectar/desconectar remote configurado pela GUI (mount/unmount via rclone RC), herdado como trabalho sujo não commitado no checkout compartilhado.

## Escopo
- `RcClient` ganha `mount_remote(name, mount_point)` e `unmount_remote(mount_point)`.
- `HttpRcClient` chama `/mount/mount` (`fs`, `mountPoint`) e `/mount/unmount` (`mountPoint`).
- `InMemoryRcClient` registra/remove mounts em memória.
- Tauri: comandos `mount_remote`/`unmount_remote` (trim, rejeição de nome vazio/`.`/`..`/separador, validação RC antes de I/O, derivação do mount point a partir de `RCLONE_DESKTOP_MOUNT_ROOT`, erro fixo sem vazamento).
- Frontend: `connectRemote`/`disconnectRemote` (invoke), store `connect`/`disconnect` com `mounting`/`mountError`, botão conectar/desconectar por remote no `RemoteManager`.

## Casos
1. Mount: nome com espaços é trimado; mount point derivado de `<root>/<name>`; `create_dir_all` executado; bridge recebe (name, mount_point); 1 chamada.
2. Unmount: nome trimado; mount point derivado; bridge recebe mount point; 1 chamada.
3. Nome vazio/branco rejeitado antes de RC (`remote name is required`).
4. Nome inválido (`.`, `..`, `../x`, `a/b`, `a\b`) rejeitado antes de RC (`remote name is invalid`).
5. Sem mount root configurado: rejeita após validação RC, antes da chamada de mount (`mount root is not configured`).
6. Endpoint RC inválido rejeitado antes da chamada de mount (`RC endpoint configuration is invalid`).
7. Falhas do bridge retornam erro fixo sem vazar token/password/secret/endpoint (`unable to mount rclone remote` / `unable to unmount rclone remote`).
8. Store: connect/disconnect refresca lifecycle, expõe mountError, ignora reentrada durante mounting, rejeita nome vazio.
9. E2E (mock): conectar muda lifecycle para conectado; desconectar muda para desconectado; falha mostra erro fixo.

## Fora de escopo
- Criação/edição/remoção de remote (já entregue).
- `rclone mount` real em FUSE (depende de ambiente; coberto por contrato RC e testes determinísticos).
- Deploy/promoção.
