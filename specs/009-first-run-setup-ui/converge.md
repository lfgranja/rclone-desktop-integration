# Converge: first-run-setup-ui (009)

**Data**: 2026-12-15 · append-only

## Convergência FR → evidência

- FR-001…FR-010 implementados em T001–T005 (classificador infra, sondas+DTO+comando, startup de dois modos, frontend gateado, docs); validação determinística em T006 (`evidence.md` passos 1–7 PASS no head da worktree; passo 8 = ACR no PR, T007).
- Issues R6 abertas: `009-first-run-setup-ui-T001`…`T008` → #588–#595 (URLs no corpo do PR).
- Correções encontradas pela evidência e já absorvidas: `fmt` da raiz (commit 49d8017), classe `frame--setup` (captura real do passo 4 expôs painel espremido na coluna do rail), porta 0 inválida no probe (adapter rejeita), headings do painel para axe (h1 página, h2 blocos).

## Residuais declarados (não bloqueiam validate)

- NC-1 (volume de demanda) segue `[NV]` estrutural — não-portante para esta fatia (decision rodada 2); plano de observação humana registrado como condição do go e item do roteiro futuro, não como métrica desta entrega.
- Render real em WebKitGTK segue `[NV]` (smokes provam só o comportamento de processo sob Xvfb; UI provada no browser headless em mock).
- Sem comando de restart próprio em v1 (clarify Q2): após o conserto, o usuário fecha e reabre — fricção conhecida e nomeada.
- Família de distro desconhecida mostra os dois comandos rotulados (sem adivinhação).

## O que NÃO entrou (fronteira)

Nenhum spawn/supervisão do daemon, escrita de credencial, elevação/instalação executável, leitura de `rclone.conf`, catálogo OAuth, wizard bloqueante, persistência nova ou bump de versão. Itens 4/7/11 da matriz seguem DEFER com gatilhos nomeados no `decision.md` do assess.
