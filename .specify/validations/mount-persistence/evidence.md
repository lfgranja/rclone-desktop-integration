# Evidence: 017 mount-persistence

**Head de código**: `48ab2c7` + consertos da ACR r2 (branch `feature/017-mount-persistence`; commits de evidência são docs-only). **Data**: 2026-12-21 · **PR**: #749.

## Roteiro executado

### 1–2. Domínio e infra

```bash
cargo nextest run -p rclone-domain -p rclone-infra --locked   # 368 tests run: 368 passed, 8 skipped
```

Inclui o plano de reconciliação puro (4 testes) e o store de arquivo do perfil (3 testes: arquivo ausente = perfil vazio, round-trip com modo `0600` e intenção mais nova vencendo, documento inválido rejeitado inteiro).

### 3. Ao vivo (sonda do fork)

`mount/listmounts` e `mount/mount` respondem `[EV 2026-12-21]`; a captura real do app mostra a seção "Perfil de mounts" com `smoke · manter montado`.

### 4. Ponte Tauri

`cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked` no gate 3.

### 5. Frontend

`check` 0 erros · `test:unit` 270 passed (inclui o validador novo e os testes de store do perfil) · `test:e2e -- tests/e2e/remotes.spec.ts` 17 passed (inclui o cenário de perfil × reconciliação).

### 6. Gate completo

`bash verify.sh` + gates do crate Tauri: resultado no gate 3 (log do PR). O CI remoto do PR é o gate autoritativo.

### Captura real da janela (mídia)

App Tauri real em desenvolvimento sob Xvfb `:99`, fork pinado autenticado em loopback, perfil pré-semeado em `XDG_DATA_HOME` isolado (nunca o perfil real do usuário): a seção mostra a intenção salva. Recorte em `docs/media/017-mount-persistence/assets/01-profile.png`.
