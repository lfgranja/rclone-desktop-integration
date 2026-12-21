# Evidence: 019 capability-discovery

**Head de código**: `a230177` (branch `feature/019-capability-discovery`; commits de evidência são docs-only). **Data**: 2026-12-21 · **PR**: a abrir.

## Roteiro executado

### 1–2. Domínio e infra

```bash
cargo nextest run --workspace --locked   # Summary 382 tests run: 382 passed, 8 skipped
```

Inclui os proptests do mapa (vazio nunca esconde; conhecido esconde só o ausente; features desconhecidas nunca escondem) e os 4 contratos HTTP de `rc/list` e `operations/fsinfo` com paths fixados.

### 3. Ao vivo (sonda do fork)

`rc/list` → `{"commands":[{"Path","Title","NoAuth","Help"}]}` e `operations/fsinfo` → `Features` (objeto de flags) + `Hashes` (lista), no fork pinado e no stock 1.76.1 `[EV 2026-12-21]`.

### 4. Ponte Tauri

Gate 3: `cargo check`, `fmt --check`, `clippy -D warnings` e `cargo test` no workspace `apps/desktop/src-tauri` exit 0.

### 5. Frontend

`check` 0 erros · `test:unit` 276 passed (inclui o store de capacidades: fail-open, mapa conhecido e falha mantendo desconhecido) · e2e do gate não adicionado (registrado no `converge.md`; o recorte é coberto por store e SSR).

### 6. Gate completo

`bash verify.sh` + gates Tauri: **PASS** no head `a230177` (log `/var/tmp/019-gate3.log`). O CI remoto do PR é o gate autoritativo.

### Captura real da janela (mídia)

Recorte do painel de transferências da janela real do app em desenvolvimento sob Xvfb (fork pinado, captura da spec 016+), consumidor do mapa. Asset em `docs/media/019-capability-discovery/assets/01-transfers.png`; explicador 1400×900 renderizado em Chromium headless.
