# Evidence: 018 remote-form

**Head de código**: `f8adc91` (branch `feature/018-remote-form`; commits de evidência são docs-only). **Data**: 2026-12-21 · **PR**: a abrir.

## Roteiro executado

### 1–2. Domínio e infra

```bash
cargo nextest run --workspace --locked   # Summary 373 tests run: 373 passed, 8 skipped
```

Inclui os testes novos do 018: mapeamento de tipo, montagem do payload, proptest (só anunciados, sem vazios, trim) e os contratos HTTP de `config/providers` (path fixado, opção sem nome descartada, provedor ausente = indisponível).

### 3. Ao vivo (sonda do fork)

`config/providers` com `{"provider":"s3"}` devolve 69 provedores; s3 anuncia 78 opções com `Name`, `Type`, `Required`, `Advanced`, `Sensitive`, `DefaultStr`, `Help` e `Examples` (Value+Help) `[EV 2026-12-21]`. `FieldName` é vazio no schema de config - a chave é `Name`.

### 4. Ponte Tauri

`cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked` → 13 suítes ok; `cargo clippy --all-targets -- -D warnings` sem issues.

### 5. Frontend

- `npm run check` → 0 erros.
- `npm run test:unit` → **272 passed** (inclui validador, store do formulário e os testes existentes).
- `npm run test:e2e -- tests/e2e/remotes.spec.ts` → 17 passed com o servidor aquecido, incluindo o formulário tipado enviando os parâmetros.

### 6. Gate completo

`bash verify.sh`: fmt, clippy, nextest (373), deny, audit, suíte Python, docs gates, npm ci, svelte-check e vitest verdes; o estágio Playwright estourou o timeout de 60 s do `webServer` no cold start (flake documentado no `AGENTS.md`; o CI remoto é o gate autoritativo). Gates do crate Tauri executados à parte: verdes.

### Captura real da janela (mídia)

App Tauri real em desenvolvimento sob Xvfb `:99`, fork pinado autenticado em loopback. Recorte do painel de remotes em `docs/media/018-remote-form/assets/01-provider-form.png`. O PNG do explicador não foi renderizado (falha de seccomp do Chrome headless no ambiente); o HTML fica versionado e o PR usa o recorte real como banner.
