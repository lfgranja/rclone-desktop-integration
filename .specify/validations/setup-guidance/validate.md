# Validate: setup-guidance (spec 011)

- **Data**: 2026-12-18 · **Head**: `9e0a593` · **Status**: PENDENTE DE APROVAÇÃO (R4: nenhum agente aprova a própria saída)
- **Âncora R1**: `.specify/assessments/setup-guidance/decision.md` (`Verdict: go`, `Go scope: conditional`)
- **Roteiro/evidência**: `.specify/validations/setup-guidance/{test-roadmap.md,evidence.md}`

## Success Criteria

| SC | Resultado | Evidência |
|---|---|---|
| SC-001 (sem falha repetida quando systemd indisponível) | PASS | e2e `systemd_unavailable_setup.spec.ts` — ação não ofertada |
| SC-002 (stop nunca `ok:true` sem evidência) | PASS | teste Rust `stop_supervised_with` (porta aceitando + systemd inacessível ⇒ `systemd_unavailable`) |
| SC-003 (todo código exibido tem orientação) | PASS | `guidance.spec.ts` + `oauth_guidance.spec.ts`, mapas exaustivos via `satisfies` |
| SC-004 (fechar/timeout OAuth limpa sessão e parcial) | PASS (fake) | `wizard_failed_flow_stops_the_oauth_server_and_removes_the_partial_remote`; fechamento de janela real `[NV]` |
| SC-005 (pergunta só com posse; manter sobrevive; default parar) | PASS parcial | e2e do modal (mock) + teste Rust do ramo manter; gating no handler real `[NV]` |
| SC-006 (nenhuma chave nova; suítes; axe) | PASS parcial | `Preference` continua 6, nenhum `localStorage` novo; axe não executado nesta rodada `[NV]` |

## Itens [NV] carregados

- Janela Tauri real: round-trip do evento/modal, clipboard, UI com systemd real.
- `systemd --user` real e login OAuth real (ambiente do operador).
- T020/T022 parciais: gating ponta-a-ponta e adoção na abertura seguinte sem teste de handler.

## Aprovação

Pendente: operador/SWE ou ACR independente sobre o head exato. Este artefato registra o estado; ele não se declara aprovado.
