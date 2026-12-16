# Brief: declaração de escopo verificado + escalonamento consolidado (ciclo 194)

**Data**: 2026-12-15 · **Tipo**: encerramento de escopo (Anexo F) + escalonamento ao SWE (§7) · **Âncora**: `dev = 255213c`, `main = dfb36d7`

## Declaração

O escopo **Linux desktop** executável autonomamente está **concluído no nível verificado**: painel P1 completo (pipeline RC ponta a ponta exercitado nas specs 001/005/006), overlays Linux completos (specs 003–005), remotes CRUD/lifecycle/mount (specs 005/006, paridade 12/12), instaladores `.deb`+`.rpm` por formato (spec 007), diagnóstico de primeira execução (spec 009), design system migrado nos nove painéis operacionais com prova pixel-a-pixel (177/182–186/189–191) e `cn()` ligado (192). Nenhum item do backlog enumerado (ROADMAP §5, OBJETIVO §§9–10, STATE topo) permanece executável sem decisão humana, gatilho externo ou venue inexistente neste host. **Não abrir ciclo novo sem um dos gatilhos da tabela abaixo** — abrir ciclo porque o prompt manda não é trabalho (Anexo F).

## Inventário do restante (cada item com dono e próximo passo)

| # | Item | Bloqueio | Dono / próximo passo concreto |
|---|---|---|---|
| 1 | Promoção `dev→main` + release (bump nos 3 sítios + CHANGELOG) | Autorização Tier-4 (política do ALVO: decisão do SWE a cada promoção) | SWE: `dev` está 120 commits / 38 merges à frente de `main` (`dfb36d7`, última promoção #557/v0.0.9-alpha; 36 merges de PR + 2 de sincronização); conteúdo releasável inclui ciclos 186–194. Passo: abrir PR `dev→main` com bump+CHANGELOG quando decidir promover |
| 2 | R4 formal specs 002/004/005/006/007 + R4 completo da 001 | Autorização (assinatura é do SWE; evidência já existe nos `validate.md`) | SWE: assinar/revisar os `validate.md` em `.specify/validations/{design-system,nautilus-emblem-rendering,drive-parity-rclone,max-parity-experience-rclone,platform-installers,rclone-desktop-integration}/` (003 já aprovado com ressalvas em 2026-12-10; R4-1 da 001 aprovado com ressalva em 2026-12-09) |
| 3 | Deleção da branch local `pr181` (@4070352) | Decisão humana (§2: nunca deletar não mergeada sem decisão) | SWE/operador: confirmar a auditoria do ciclo 193 (`.specify/validations/pr181-supersession/brief.md`, ACR PASS) e executar `git branch -D pr181` |
| 4 | Bootstrap daemon/credencial pelo app; OAuth guiado por provedor; download de binário em runtime | Gatilhos do assess `first-run-setup-ui` não atingidos (decisão rodada 2 em `.specify/assessments/first-run-setup-ui/decision.md`) | Reabrir só com: sinal de demanda externa observável (item 7) + ADR de ownership de daemon; spike `[EV]` de `authorize` via RC + decisão `client_id` Google; manifesto assinado para download |
| 5 | Componentes shadcn-svelte em `lib/components/ui/` | Gatilho ADR 0007/dívida 4: primeira necessidade concreta de componente copiado (nenhuma hoje) | Quem primeiro precisar do componente abre o ciclo com a necessidade nomeada |
| 6 | Windows (Explorer) / macOS (Finder Sync) / Android P4 (DocumentsProvider) | Fatia própria não aprovada + venue: probes em runners gratuitos feitos (ciclos 150–151); sem device físico Android nem janela GUI real neste host | Spec própria por plataforma quando o SWE aprovar a fatia (escopo §4 do ROADMAP M2/M4) |
| 7 | Runtime `[NV]`: carga do `.so` do Dolphin em janela real variada, remotes de nuvem E2E, contrato fork contra daemon real no app, **demanda de first-run (NC-1)** | Capacidade/observação externa (sem população/funil: 17 downloads cumulativos em 2026-12-15, zero instâncias externas em todos os canais acessados — assess rodada 2) | Qualquer sinal externo novo (issue do fórum/GitHub, release com downloads) reabre a NC-1 com fonte; labs de runtime seguem opt-in |
| 8 | Untracked `-.en.vtt` no checkout principal | Origem desconhecida (preservar sem evidência de posse) | Dono do arquivo decide destino; fora do escopo de qualquer ciclo |
| 9 | Fiação do `FileStateStore` no app (persistência além de tema/dismiss) | Gatilho ADR 0008: feature que precise persistir além do tema — nenhuma hoje (frontend persiste só tema + dispensa ADR 0006) | Ciclo futuro quando tal feature-proposta existir |
| 10 | Leitor de tela real (validação a11y além do axe do ciclo 147, zero violações) | Capacidade/venue: exige ambiente/usuário com leitor de tela, não o harness atual | Lab humano ou rodada com tecnologia assistiva disponível |
| 11 | R7 formal por spec (só a 003 tem R7 completo; demais têm `release.md` de escopo, não R7 formal) | Decisão SWE a cada promoção (ROADMAP M6) | SWE: formalizar R7 por spec na próxima promoção/release |

## Evidência desta declaração

- Abertura §3 reexecutada em 2026-12-15T22:19Z: `dev = origin/dev`, `main` ancestral, 0 PRs abertos (drenagem vazia), nenhuma posse ativa recente no ledger, só o untracked preservado.
- ROADMAP §§2–5 e OBJETIVO §§9–10 relidos no head: todo gap nomeado cai nas linhas 1–11 acima (R4, plataformas deferidas, `[NV]` de runtime, gatilhos).
- Issues abertas: 103 (tasks `T###` de bookkeeping das specs 001/002 — código entregue por specs próprias, ver ROADMAP §6 — e backlog antigo do owner; nenhuma fatia executável nova com consumidor nomeado além dos itens acima).
- Últimos seis ciclos com incremento mergeado em `dev` (188 feature, 189–191 painéis, 192 `cn()`, 193 auditoria `pr181`) — o ciclo 194 é o fechamento/escalonamento, não um ciclo-nota solto.

## Ação ao receber

SWE/operador: itens 1–3 são decisões suas com passo concreto acima; itens 4–7 destravam automaticamente quando o gatilho acontecer (sinal externo, necessidade concreta ou fatia aprovada). Nenhum ciclo autônomo novo é necessário até lá.
