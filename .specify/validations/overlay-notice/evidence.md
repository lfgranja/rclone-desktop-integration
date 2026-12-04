# Evidence — overlay-notice

- **Slug**: `overlay-notice`
- **Data**: 2026-12-04
- **Âncora**: base `dev @ 9bf5c47`; head do PR registrado após push.
- **Ambiente**: rustc 1.100.0, cargo-nextest 0.9.149, Node v22.23.1, Chromium Playwright.

| Passo | Comando / ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `cargo nextest run --workspace --locked` | `167 tests run: 167 passed` (4 novos de `OverlaySupport`) | PASS |
| 1 | `cargo clippy --workspace --all-targets --locked -- -D warnings` | `No issues found` | PASS |
| 1 | `cargo fmt --all -- --check` | sem diff | PASS |
| 2 | `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked` | `18 passed (8 suites)` (5 novos do `overlay_support`) | PASS |
| 2 | clippy/fmt do crate Tauri | limpos | PASS |
| 3 | `npm run check` | `246 FILES 0 ERRORS 0 WARNINGS` | PASS |
| 3 | `npm run test:unit` | `13 files / 48 tests passed` | PASS |
| 4 | `npx playwright test` (Vite 4173) | `21 passed` (5 spec files, inclui `overlay_notice.spec.ts`) | PASS |
| 5 | Chromium `?mock=1`, suporte indisponível | aviso `role="status"` com “Emblemas do sistema” e a limitação; `status-panel` e `remotes-panel` visíveis | PASS |
| 5 | Chromium `?mock=1`, `setSupport({available:true,...})` | aviso removido sem reload | PASS |
| 6 | captura do painel | `docs/design-system/overlay-notice-unavailable.png` (aviso) e `docs/design-system/overlay-notice-available.png` (sem aviso), versionadas em `9627192` | PASS |
| 7 | gates SDD (4) + secrets | ver bloco de verificação do PR | PASS |

## Comportamento

- Registro compilado de adaptadores vazio (`COMPILED_OVERLAY_ADAPTERS = &[]`) ⇒ `OverlaySupport::available() == false` ⇒ o painel exibe o aviso.
- Quando um adaptador real for compilado, a agregação passa a `available=true` e o aviso desaparece sem mudar o contrato.
- O aviso é informativo (`role="status"`), não bloqueia painel, paths ou remotes.

## `[NV]`

- Adaptadores reais de overlay (Explorer/Finder/Nemo/Nautilus/Dolphin) — nenhum existe neste ciclo.
- Janela Tauri real (captura via `?mock=1`), R4/R7, release e deploy.
- As capturas estão versionadas em `docs/design-system/` e embutidas no corpo do PR por URL fixa no commit.
