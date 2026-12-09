# Evidência — consolidação do R4-1 (ciclo 080)

- **Roteiro**: [test-roadmap.md](test-roadmap.md)
- **Data**: 2026-12-09 · **Base**: `origin/dev @ a59fe0f`
- **Taxonomia**: `ATENDIDO` = critério literal coberto; `PARCIAL` = parte demonstrada; `[NV]` = não verificado. Esta tabela prevalece sobre a matriz ciclo 048 apenas para P1/P3 desktop Linux.

| # | Comando/run (com saída observada) | Data | Resultado |
|---|-----------------------------------|------|-----------|
| 1 | `cargo nextest run --workspace --locked` — `194 tests run: 194 passed, 3 skipped`, incl. `both_contracts_converge_on_twenty_canonical_statuses` PASS | 2026-12-09 | SC-004 ATENDIDO |
| 2 | `cargo test -p rclone-infra --test real_rcd_integration` — 3 testes, incl. `real_rcd_wrong_password_is_unauthorized` (senha never em `Debug`/erro); `bash scripts/ci/check_secrets.sh` — contagem exata não capturada nesta consolidação | 2026-12-09 | SC-006 ATENDIDO na matriz; contagem `[NV]` |
| 3 | `workflow_dispatch` em `regression.yml` — run [48318582175](https://github.com/lfgranja/rclone-desktop-integration/actions/runs/48318582175), job `verify.sh x3 (SC-008)` SUCCESS em 3m20s, head `ad58592` | 2026-12-09 | SC-008 ATENDIDO em `ad58592`; no head R4-1 `a59fe0f`: `[NV]` |
| 4 | `.specify/validations/latency-probe/evidence.md:6,10` — reexecução local head `6951e3f`: 2,21/1,97/2,01 s; CI head `faae46f`: 2,61/2,00/1,98 s (máx 2,61 < 5 s) | 2026-12-05 | SC-001 PARCIAL (n=3; p95 `[NV]`) |
| 5 | `cargo nextest run --workspace --locked` — `wire_batching_ten_thousand_paths_is_four_requests` PASS (dos 194 passed) | 2026-12-09 | SC-007 PARCIAL (consultas; p95 `[NV]`) |
| 6 | matriz ciclo 048 em `validate.md`: Ubuntu 24.04, 8 instalações (136/47/56/51/95/57/68/47 s), mediana 56,5 s, 8/8 sem intervenção | 2026-12-05 | SC-005 PARCIAL (perna Ubuntu) |
| 7 | gates 077/078: `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml` 73/73; `npm --prefix apps/desktop run test:unit` 110/110; `test:e2e` 52 passed + 1 flake `overlay_setup` (isolado 3/3 em `.specify/validations/agents-md-refresh/evidence.md`) | 2026-12-09 | P1/P3 PASS |
| 8 | `.specify/validations/contrast-audit/evidence.md` — `contrast.spec.ts` 10/10 nos dois temas; token `text-muted` 4,39 → 4,63:1 | 2026-12-09 | contraste PASS (tokens); axe `[NV]` |
| 9 | `scripts/ci/dolphin_overlay_validate.sh --gui` — `DOLPHIN_VALIDATE: PASS`; controle 0 px vs expiração 487,6 px | 2026-12-09 | spike PASS — **fora do R4-1**, não promove SC-002/003 |

## Fora do R4-1 (declarado, não inferido)

SC-002 (4 plataformas/3 gerenciadores), SC-003 (p95 overlay), P4 Android, contrato upstream
real (rclone#8779 aberta), axe/leitor de tela, FUSE real, release/deploy.

## Veredito

**Proposto ao SWE**: aprovar o R4-1 no escopo acima. Nenhuma aprovação é registrada por agente.

## ACR (independente, contexto limpo)

- Rodada 1: `correct-with-findings`, dois HIGH e três MEDIUM corrigidos:
  - **H1** taxonomia: linhas parciais rotuladas `PARCIAL` com cláusula explícita de precedência sobre a matriz ciclo 048 e os bloqueios `:112-113`, apenas para P1/P3 desktop Linux.
  - **H2** gate: a mudança inclui `.specify/memory/STATE.md` (`is_shared()`) ⇒ classificação `full`, não `docs-only`; `verify_heavy` é obrigatório (confirmado executando o classificador nos quatro paths).
  - **M1/M2/M3**: números 728 e "43 Playwright" retirados por falta de captura; latência passou a citar `latency-probe/evidence.md:6,10` com run IDs; SC-008 passou a declarar o head `ad58592` e o `[NV]` no head R4-1; cada linha da tabela ganhou comando/run e data.
  - Low: nome da suíte `real_rcd_integration` explicitado; spike Dolphin movido para fora da tabela principal; decisão do SWE rotulada como tal, não como `[EV]` de comando.
