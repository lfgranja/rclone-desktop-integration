# Validate: zero-terminal-setup (010) — tranches 1+2

**Veredito**: aprovado para as tranches 1+2 · **Data**: 2026-12-15 · **Aprovado por**: orquestrador do ciclo 196 (autor) — revisão independente via ACR no PR (par autor→revisor registrado no ledger/PR)

## Critérios

| Critério | Resultado | Evidência |
|---|---|---|
| SC-001 first-run sem terminal (fixture limpa) | PASS-mock + spike real (parcial) | `evidence.md` passos 1/6: fluxo GUI-only por botões no mock determinístico; daemon real autenticado no spike T001; download ponta-a-ponta e WebKitGTK seguem `[NV]` |
| SC-002 falhas nomeadas cobertas por teste | PASS | `evidence.md` passos 3/4/5: checksum divergente rejeita, no-clobber preserva bytes, precondições do daemon testadas, codes fechados na API/store; sessão-hook de parada testado por unidade (flag) + stop limpo no spike |
| SC-003 zero segredo em payload/UI/log/argv/env | PASS | `evidence.md` passo 8 (greps): segredo só em arquivos `0600`; DTOs `{ok, code}`; erros de domínio sem payload |
| SC-004 sem regressão + axe | PASS | `evidence.md` passos 2–7: domínio/infra/crate Tauri/front verdes; caminho pronto com env presente inalterado; axe 0 violações na superfície nova |
| SC-005 wizard OAuth sem terminal nem colar segredo | PASS-mock/fake + spike real até a borda do browser | `evidence.md` linhas tranche 2: spike contra `rcd` real (estados medidos, `oauthstop` libera 53682), fake-server 4/4 no infra, e2e mock GUI-only; login real com provedor segue `[NV]` |

## Residuais `[NV]` aceitos

- Parada ao fechar cobre apenas o daemon subido **nesta sessão** (unit iniciada com `start`, nunca habilitada); daemon adotado/manual continua regido pelo dono externo — limitação registrada na spec (emenda ACR PR #621 B1).
- Adoção de daemon manual por porta aceitando; credencial divergente emerge como 401 no caminho pronto.
- Download ponta-a-ponta e render WebKitGTK reais: `[NV]` (rede/CI e registro de longa data do repo); spike + testes puros cobrem o mecanismo.
- CI remoto do PR ainda não observado neste artefato (verde local ≠ verde remoto — a tríade do merge exige o check remoto no head exato, T008).
