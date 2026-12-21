# Evidence: 015 safe-unmount

**Head de código**: `b0d7f8f` (branch `feature/015-safe-unmount`; este arquivo e a mídia são docs-only). **Data**: 2026-12-21 · **Venue**: máquina local (Xvfb para a captura) · **PR**: a abrir.

## Roteiro executado

### 1–2. Domínio e infra

```bash
cargo nextest run --workspace --locked   # Summary 348 tests run: 348 passed, 8 skipped
```

Inclui os testes novos do 015: decisão de aviso, máquina de dreno com relógio injetado, 4 proptests (`libs/domain/tests/...`), e os 4 contratos HTTP de `vfs/queue`/`vfs/queue-set-expiry` (`libs/infra/tests/http_vfs_queue.rs`).

### 3. Ao vivo (sonda do fork)

Com o fork pinado (`v1.76.0-beta.10544.45a804510`) e um mount local em `CacheMode=writes`:

- `vfs/queue` → `{"queue":[{"id":1,"name":"upload.txt","size":6,"tries":0,"uploading":false,"expiry":…,"delay":5}]}` `[EV 2026-12-21]`.
- `vfs/stats` → responde com `opt`/`diskCache` `[EV]`.
- `vfs/queue-set-expiry` → existe e exige `id` por item `[EV]`.
- `vfs/queue-remove` e `vfs/queue-expiry` → 404 "couldn't find method" `[EV]` (não usados).

### 4. Ponte Tauri

`cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked` → todas as suítes ok (inclui os testes existentes da ponte).

### 5. Frontend

- `npm run check` → 0 erros, 0 warnings.
- `npm run test:unit` → **251 passed** (inclui 5 testes novos do store e 4 do diálogo).
- `npm run test:e2e -- tests/e2e/remotes.spec.ts` → passou, incluindo o fluxo novo: aviso aparece, "Aguardar" drena e desmonta, `expiryCalls()` = `[1]`.

### 6. Gate completo

- `bash verify.sh` local: rodado no head de código; resultado no log `/tmp/opencode/015-verify-final.log` (ver abaixo no PR).
- O CI remoto do PR é o gate autoritativo.

### Captura real da janela (mídia)

App Tauri real em desenvolvimento sob Xvfb `:99`, fork pinado autenticado em loopback, remote `smoke` montado com `CacheMode=writes` e `WriteBack=10m`, um arquivo escrito pelo mount; clique em "Desconectar" abre o diálogo com **1 item · 15 bytes** reais da fila. Recorte em `docs/media/015-safe-unmount/assets/01-dialog.png`.
