# Test Roadmap — remote-lifecycle-mounts

- **Slug**: `remote-lifecycle-mounts`
- **Data**: 2026-12-04
- **Alvo**: FR-010/FR-018 — o painel deve mostrar o estado de conexão por remote, derivado dos mounts reais do rclone, em vez de um badge estático ou de um único mount do painel.
- **Superfície**: `RemoteManager` (UI) + comando Tauri read-only `remote_lifecycles` + `RcClient::list_mounts`.
- **Pré-condições**: `dev @ 4fe0b29`; rclone 1.75.2 local para a sonda real de `/mount/listmounts`.

## Passos

1. Domínio: `cargo nextest run -p rclone-domain --locked` — projeção `Connected`/`Disconnected`/`Invalid`, ordem preservada, nome vazio.
2. Infra: `cargo nextest run -p rclone-infra --locked` — `list_mounts` decodifica `{"mountPoints":[{"Fs":"remote:path","MountPoint":"/mnt/..."}]}`, lista vazia e payload inválido.
3. Tauri: `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked` — comando retorna DTO `{name,lifecycle}`, erros fixos, sem segredo.
4. Frontend: `npm run check`; `npm run test:unit` — API valida payload, store popula/erro, `RemoteManager` renderiza `conectado`/`desconectado`/`inválido` com `data-testid="remote-lifecycle"`.
5. E2E: `npx playwright test tests/e2e/remotes.spec.ts` — `?mock=1`, troca de lifecycle reflete nos badges sem reload.
6. Sonda real: `rclone rcd` + `POST /mount/listmounts` → `{"mountPoints":[]}` (shape vazio). Mount não vazio é `[NV]` neste host (FUSE negado), coberto por fake com o shape documentado.
7. Gates SDD/secrets e CI no PR.

## Critério de aceite

- Remote montado ⇒ `Connected`; configurado sem mount ⇒ `Disconnected`; nome vazio ⇒ `Invalid`; um entry por remote na ordem de `listremotes`.
- Nenhuma mutação RC, shell-out, credencial em IPC/log ou estado operacional persistido.
- Texto e tom por estado (não só cor); erro da consulta mantém a lista anterior limpa como hoje.
- Rollback: revert do merge; o badge volta a ser estático.
