# Idea Intake: nova varredura de funcionalidades para o rcloneDI

- **Slug**: feature-scan-20261223
- **Created**: 2026-12-23
- **Source**: pedido do operador na sessão (ciclo de desenvolvimento)
- **Type**: exploration
- **Desvios**: rota curta declarada — a pesquisa roda em eixos paralelos por subagentes (fontes citadas, sem credenciais, sem escrita no repo) mais um eixo local de capacidade RC conduzido pelo orquestrador; a síntese e o veredito são do orquestrador.

## Idea (as captured)

> "Orquestre tantos background subagents […] para fazer uma pesquisa longa, completa,
> profunda, ampla e detalhada na internet […] em todas as línguas que você tem acesso […]
> explore a internet, propondo funcionalidades úteis que o rcloneDI possa adotar."

## Restated

Depois da onda 013–023, qual é a próxima camada de funcionalidades úteis do rcloneDI?
Levantar do rclone real, de pares/concorrentes e de dores de usuários o que ainda falta,
filtrar pelo que o produto pode fazer sem virar motor de sync, e decidir o que construir.

## Origin & Context

- **Raised by**: SWE, 2026-12-23.
- **Herda** `.specify/assessments/feature-scan-20261220/` (research em 2026-12-20): sua fila
  de 10 candidatos foi consumida pelas specs 013–023 (VFS health, unmount seguro, opções de
  mount, histórico de transferências, persistência de mounts, formulário de remote,
  navegador/operações, ferramentas de arquivo, descoberta de capacidades, bwlimit). Esta
  varredura pergunta o que vem depois, sem repetir o que já foi entregue.
- **Baseline do repo**: `dev = 0620fc7`, release corrente `v0.0.18-alpha`.
- **Anti-metas a respeitar** (`OBJETIVO.md` §7): não é motor de sync, não duplica estado
  operacional, não tem backend/login/telemetria, não faz pin/evict falso, não tem tray/daemon
  com o app fechado.
