# Problem Definition: Agir sobre o mount a partir do gerenciador e do painel exige sair da superfície — e parte do vocabulário familiar não tem primitiva honesta no backend

- **Slug**: max-parity-experience-rclone
- **Created**: 2026-12-12
- **Inputs used**: intake.md | research.md | user input (disparo do ciclo completo)

## Problem Statement

Usuários Linux que montam arquivos via rclone enxergam o estado no gerenciador e no painel, mas para agir sobre o mount — baixar uma cópia para um lugar escolhido, acompanhar transferências em curso, ver a cota do remote, mexer em lixeira/versões — precisam sair para a CLI, a GUI web ou o site do provedor, e executam hoje workarounds manuais arriscados sobre o cache; ao mesmo tempo, parte do vocabulário familiar de OneDrive/Google Drive (fixar neste dispositivo, liberar espaço, compartilhar com pessoas, pausar a sincronização) não tem primitiva correspondente no rclone, de modo que qualquer paridade honesta nesses itens é impossível sem simular. O problema observável é duplo: **fricção de troca de contexto onde a primitiva existe** e **ausência de primitiva onde o vocabulário promete mais do que o backend sustenta**.

## Affected Users & Stakeholders

- **Usuários**: operadores de mount rclone no desktop Linux que executam hoje wipe manual de cache, flags extremas de retenção e montagens compostas para aproximar comportamentos que clientes nativos expõem em um clique (`[EV]` demanda D-01/D-02, alternativas A-01..A-03).
- **Stakeholders**: o operador do satélite, que declarou a paridade máxima como objetivo (voz `operador` do intake — premissa `[TRANS]`, não evidência de demanda); o SWE, que decide promoção e publicação; usuários futuros nas demais plataformas, cuja demanda é hoje `[NV]`.

## Goals

- Agir sobre o mount a partir do gerenciador/painel em tudo que o backend sustenta com primitiva real, nomeada e provada — sem trocar de ferramenta e sem rótulo que exceda a semântica do backend.
- Eliminar os workarounds nomeados (wipe manual de cache, flags artesanais de retenção, login web para lixeira) onde existir primitiva segura, substituindo-os por ação gated e auditável na superfície.
- Manter a fronteira do produto: nenhuma ação nova simula retenção, evicção, permissão ou pausa que o backend não honre; nenhuma superfície fala com o RC direto.
- Tornar cada plataforma nova (Explorer, Finder, SAF) um assess próprio com venue real, em vez de promessa multiplataforma sem prova.

## Non-Goals

- Tornar-se o motor de sincronização (sync contínuo, seleção de pastas como produto, resolução de conflitos como experiência própria): isso é o rclone/`bisync` fora desta GUI.
- Serviços de conta de nuvem: login/identidade, busca indexada em nuvem, colaboração, web/mobile apps, notificações como serviço.
- Simular pin "sempre neste dispositivo", liberar-espaço por arquivo, share por pessoa/senha/expiração garantida ou pausa/retomada de transfer.
- Daemon/tray para manter ações vivas com o app fechado.
- Qualquer backend/DB local novo para sustentar estado operacional (histórico, cota contábil, índices).

## Success Metrics

- Cada item de paridade entregue com primitiva citada (endpoint/comando + fonte primária), lab por manager com inspeção visual e contador de rede zero na construção do menu (baseline: metodologia do spec 005 entregue).
- Zero rótulos simulados em superfície (grep textual por expiração/pin/pausa em artefactos entregue = 0, como SC-003 do spec 005).
- Menu ≤ ~100 ms só de cache app-side e ≤1 consulta/50 entradas (orçamento vigente da constituição) medido em lab.
- CI-heavy verde no head exato de cada incremento, com a evidência por plataforma declarando `[NV]` onde a venue não alcança (baseline atual: 0% Win/mac/Android; Linux provado).
- Sinal pós-release de demanda Linux nomeado sem telemetria (baseline: 0 autores externos no repo varrido — medição `[NV]` herdada de NC-2).

## Cost of Inaction

Sem expansão, permanecem: wipe manual de `vfs/`/`vfsMeta/` com restart para liberar espaço (com risco nomeado de dessincronizar a visão em memória e de perder upload pendente se o cache for purgado no caminho errado), retenção aproximada por flags ~9999h ou mounts emendados com `union`, login web periódico para esvaziar lixeira onde ela conta em cota, e troca de contexto FM→CLI/web para baixar cópia, ver transferências e cota. Magnitude em tempo/dinheiro: `[NV]` (nenhuma fonte mede). O custo é fricção + risco operacional sobre o cache, não perda de dados demonstrada no recorte atual.

## Open Questions

- `[NEEDS CLARIFICATION: NC-2 (residual)` — frequência e representatividade da dor, e demanda Linux de usuário final além dos builders observados: sem denominador e sem telemetria por desenho, segue `[NV]` para o specify validar pós-release por sinais de issue/fórum/lab.
- Matriz por backend de features (About/CleanUp/expire/trash/revisões) além do Drive examinado — `[NV]` item a item.
- Viabilidade do chooser de download por shell (Dolphin/Nautilus) — `[NV]` até spike.
- Venue e custo de distribuição Windows/macOS/Android (transporte, assinatura, lojas) — `[NV]`.

## Constraints

- Constituição VII/anti-metas: estado operacional só no rclone; apresentação nunca consulta RC direto; sem sync-ownership, conta, backend, DB local ou daemon (`[EV]` restricoes R-01/R-02/R-16).
- Segurança: RC loopback-only no adapter, segredo nunca em plugin/log/DTO, broker verbo+paths com contenção por raiz (`[EV]` R-03).
- Orçamento de consultas e frescor (p95 ≤5s; lotes) em qualquer superfície nova (`[EV]` R-04).
- Contrato de status duplo (fork/upstream) nunca congelado: superfície nova nasce sobre os dois parsers (`[EV]` R-06).
- Gates: TDD com EXPECT RED, três registros por comando Tauri, `verify.sh`/CI-heavy sem relaxar pin/baseline (`[EV]` R-05).
- Venue: host Linux sem toolchain Win/mac/Android; cada plataforma nova exige venue real + Tier A registrado na ADR 0007 (`[EV]` R-09/R-10/R-13).
