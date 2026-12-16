# Validate: readme-rewrite (008)

**Veredito**: aprovado · **Data**: 2026-12-14 · **Aprovado por**: orquestrador do ciclo 179 (autor) — revisão independente via ACR no PR (par autor→revisor registrado no ledger/PR)

## Critérios

| Critério | Resultado | Evidência |
|---|---|---|
| SC-001 checklist D1–D11 zerado | PASS | `evidence.md` passo 4 |
| SC-002 cadeia de subida completa | PASS | `evidence.md` passo 3 (`main.rs:33-56`) |
| SC-003 padrões proibidos ausentes como instrução/claim | PASS | `evidence.md` passos 1/1b (única ocorrência de `--rc`/`--rc-no-auth` em negação explícita, L38) |
| SC-004 zero promoção `[NV]` | PASS | `evidence.md` passo 5 (menções só em limitações) |
| SC-005 links + docs gate | PASS | `evidence.md` passos 2/7; gate reexecutado verde pós-T003 |

## Residuais `[NV]` aceitos

- NC-1 idioma/audiência: default EN-primary (clarify Q1) — reabrir shape só por decisão do operador.
- NC-2 dano observado: `[NV]`, não-carregante (clarify Q2).
- Fresh-reader walk: não executado `[NV]` (ver converge); substituir por leitura de revisor no ACR quando possível.
- CI remoto do PR ainda não observado neste artefato (verde local ≠ verde remoto — a tríade do merge exige o check remoto no head exato, passo T005).
