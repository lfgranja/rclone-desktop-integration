# Evidence — observed-at-panel

- **Slug**: `observed-at-panel`
- **Data**: 2026-12-04
- **Âncora**: base `dev @ d3ba1ae`; head do PR registrado após push.
- **Ambiente**: rustc 1.100.0, cargo-nextest 0.9.149, Node v22.23.1, Chromium Playwright.

| Passo | Comando / ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `cargo nextest run --workspace --locked` | `167 tests run: 167 passed` | PASS |
| 1 | `cargo clippy --workspace --all-targets --locked -- -D warnings` | `No issues found` | PASS |
| 1 | `cargo fmt --all -- --check` | sem diff | PASS |
| 2 | `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked` | `18 passed (8 suites)` (DTO com `observed_at`; unmanaged sintético > 0) | PASS |
| 2 | clippy/fmt do crate Tauri | limpos | PASS |
| 3 | `npm run check` | `246 FILES 0 ERRORS 0 WARNINGS` | PASS |
| 3 | `npm run test:unit` | `13 files / 53 tests passed` (5 novos de timestamp) | PASS |
| 4 | `npx playwright test` (Vite 4175, `--workers=1`) | `23 passed` (subconjunto dos 4 arquivos 21/21 + remotes 2/2; a primeira execução concorrente com compilação Rust teve flakes de timeout) | PASS |
| 5 | Chromium `?mock=1`, `observedAt=2026-12-04T12:34:56Z` | dois tiles com `<time data-testid="status-observed" datetime="2026-12-04T12:34:56.000Z">08:34:56</time>` (hora local) | PASS |
| 6 | captura do painel | `/tmp/status-observed-at.png` (fora do git nesta fase) | PASS |
| 7 | gates SDD (4) + secrets | ver bloco de verificação do PR | PASS |

## Comportamento

- O campo é aditivo: payloads antigos sem `observed_at` continuam válidos e simplesmente não mostram o horário.
- O `datetime` é ISO (UTC, legível por máquina); o texto é a hora local `HH:MM:SS`.
- `isPresentable` rejeita `observedAt` não inteiro/negativo, então um valor inválido nunca chega ao tile.

## `[NV]`

- Janela Tauri real (captura via `?mock=1`), R4/R7, release e deploy.
- A execução completa do Playwright concorrente com compilação Rust produziu timeouts; a repetição serial sem carga passou 21/21 no subconjunto e 2/2 em remotes. Registrado como contenção de recurso, não RED do produto.
