# Evidence: 020 remote-browser

**Head de código**: `d8f57fd` (branch `feature/020-remote-browser`; commits de evidência são docs-only). **Data**: 2026-12-21 · **PR**: a abrir.

## Roteiro executado

### 1–2. Domínio e infra

- Domínio: 156 testes (`cargo nextest run -p rclone-domain`), incluindo guard de caminho (normalização idempotente, `..`/absoluto rejeitados) e proptest de não-escape.
- Infra: 6 contratos novos em `libs/infra/tests/http_operations.rs` (list decodifica e omite malformados; stat lê `item`; mkdir/movefile/delete com paths fixados; `sync/copy` com `_async:true`).

### 3. Ao vivo (sonda do fork)

`operations/list` → `{"list":[...]}` com itens `{IsDir,MimeType,ModTime,Name,Path,Size}`; `operations/stat` → `{"item":...}`; `operations/mkdir|movefile|delete` → 200; `sync/copy` com `_async` → 200 `[EV 2026-12-21]`. O fork foi re-provisionado com o SHA-256 pinado (`7248173a…`) nesta sessão.

### 4. Ponte Tauri

`cargo check`/`clippy` no crate `apps/desktop/src-tauri` verdes (5 comandos registrados nos três lugares).

### 5. Frontend

`check` 0 erros · store de remotes 48 testes (navegar, confirmação em dois passos, erro honesto) · `test:e2e -- tests/e2e/remotes.spec.ts` 19 passed.

### 6. Gate completo

`bash verify.sh` + gates Tauri: resultado no log do PR. O CI remoto é o gate autoritativo.

### Captura real da janela (mídia)

O navegador do remote sob Xvfb: captura do app real em desenvolvimento com o fork pinado. O recorte final acompanha `docs/media/020-remote-browser/assets/01-browser.png`.
