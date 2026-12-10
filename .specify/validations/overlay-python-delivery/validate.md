# Validação de Entrega — overlay-python-delivery (payload embutido)

- **Slug**: `overlay-python-delivery`
- **Data**: 2026-12-10
- **Status**: em execução; **R4 não emitido**
- **Resultado R4**: **PENDENTE** — nenhuma aprovação é inferida de testes locais; o merge em `dev` não emite R4.

## Cobertura observada

| Área | Evidência | Status |
|---|---|---|
| FR-001/002/003 (embutido, instalação, sem payload dir) | crate Tauri 24 + integração 6/3/2/6 no head `c47f4f8`; gate completo PASS | `[EV]` parcial; binário deb real `[NV]` |
| FR-004 (erros fixos, sem segredo) | testes do override inválido e dos comandos existentes | `[EV]` |
| FR-005/008 (remoção, estado, reparo) | testes de infra (30 passed) + crate | `[EV]` |
| FR-006 (precedência env > embutido > XDG) | teste `explicit_override_wins_over_the_embedded_payload` + decisão registrada na spec | `[EV]` para env/embutido; XDG legado `[NV]` (inação por desenho) |
| FR-007 (build sem assets falha) | mutação executada: diretório movido e `cargo check` → `EXIT=101`, `couldn't read .../rclone-unavailable.svg` | `[EV]` |
| SC-001/SC-002 | install embutido em HOME temporário `[EV]`; Nemo 10k `[EV]` (tempo), emblemas `[NV]`; Nautilus provider roda mas emblema não desenhado neste ambiente `[NV]`; deb real `[NV]` | parcial |
| SC-003 | remoção idempotente nos testes | `[EV]` parcial |
| SC-004 | `bash verify.sh` em `c47f4f8` + crate Tauri | `[EV]` `EXIT=0`, 54 e2e, secrets 734/0; crate test=0 |
| SC-005 | mutação de build sem assets | `[EV]` `EXIT=101` |

## Bloqueios para R4

1. Provar o payload embutido num **deb real** (a CI constrói o deb; abrir/instalar e ativar a família) — `[NV]`.
2. ~~Mutação “build sem assets”~~ — executada (`[EV]`).
3. Caja/Nautilus reais e loader do host — `[NV]` de ambiente.
4. R4 exige aprovação humana; este arquivo é registro de evidência, não atestado.

**Encerramento:** a promoção `dev → main` continua decisão humana.
