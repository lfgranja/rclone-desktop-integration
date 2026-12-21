# Evidence: 016 transfer-history

**Head de código**: `5faf10b` (branch `feature/016-transfer-history`; este commit de evidência é docs-only). **Data**: 2026-12-21 · **PR**: a abrir.

## Roteiro executado

### 1–2. Domínio e infra

```bash
cargo nextest run -p rclone-domain -p rclone-infra --locked   # 359 tests run: 359 passed, 8 skipped
```

Inclui os proptests novos (`libs/domain/tests/transfer_history_proptest.rs`) e os contratos HTTP de `core/transferred`, `core/stats-reset` e `mount/unmountall` (`libs/infra/tests/http_transfer_history.rs`).

### 3. Ao vivo (sonda do fork)

`core/transferred` devolve itens reais após uma cópia (`[EV]`): `{"error":"","name":"data.bin","size":5000,"bytes":5000,"checked":false,"what":"transferring","started_at":…,"completed_at":…,"group":"job/2","srcFs":…,"dstFs":…}`. `core/stats-reset` e `mount/unmountall` respondem 200.

### 4. Ponte Tauri

`cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked` → suítes ok (gate 2).

### 5. Frontend

`check` 0 erros · `test:unit` do store de transferências 11 passed · `test:e2e -- tests/e2e/transfers.spec.ts` 2 passed (histórico aparece, reset em dois passos, erro visível).

### 6. Gate completo

`bash verify.sh` local: estágios Rust e Python verdes; docs gate vermelho só pelo `converge.md` não baselined (registrado no baseline como no 013/014/015, revalidado PASS). O CI remoto do PR é o gate autoritativo.

### Captura real da janela (mídia)

App Tauri real em desenvolvimento sob Xvfb `:99`, fork pinado autenticado em loopback, mount local e uma cópia concluída no daemon: o painel mostra `Histórico do daemon` com `history.bin · 4096 B · ok` e as ações. Recorte em `docs/media/016-transfer-history/assets/01-history.png`.
