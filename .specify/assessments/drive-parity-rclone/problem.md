# Problem Definition: Ações de gerenciador sobre mounts rclone no Linux

- **Slug**: drive-parity-rclone
- **Created**: 2026-12-11
- **Inputs used**: intake.md | research.md | user input

## Problem Statement

Quem usa um mount rclone no Dolphin ou no Nautilus enxerga o estado dos arquivos (emblemas), mas, para agir sobre um arquivo remoto — atualizar a listagem, obter um link compartilhável, baixar uma cópia — precisa sair do gerenciador para o painel, a CLI ou a GUI web do rclone; e algumas ações familiares de OneDrive/Google Drive (fixar offline, liberar espaço por arquivo) não têm correspondência no backend, embora prometam semântica de presença local que hoje não existe.

## Affected Users & Stakeholders

- **Users**: quem monta remotos rclone e vive no gerenciador de arquivos Linux — hoje só enxerga status; qualquer ação exige troca de ferramenta. O subconjunto com demanda externa observada pede **status** (já atendido); para **ações**, a evidência externa é fina (CL-05/CL-06 do research).
- **Stakeholders**: operador/SWE do ALVO — decide escopo de produto (observatório read-only × motor de sync), tags e R4; maintainer rclone upstream — dono das primitivas RC/VFS (ausentes para pin/share-pessoa); KDE/GNOME — donos das APIs de shell (menus viáveis, emblemas add-only).

## Goals

- O usuário executa, a partir do Dolphin/Nautilus, as operações que um mount rclone realmente suporta (ex.: atualizar listagem, copiar link público quando o backend suporta), sem CLI.
- Nenhuma ação promete semântica que o backend não tem: onde a primitiva não existe (pin retido, liberar disco por arquivo, permissão por pessoa), a ausência é explícita, nunca simulada.
- O estado exibido após uma ação converge com o painel (nada de projeção stale vendida como atual).
- Credenciais e autoridade RC não são expostas a plugin in-process nem a qualquer chamador local além do desenho atual.

## Non-Goals

- Ser cliente de conta OneDrive/Google (login, cota, web/mobile, ACLs por pessoa, atividade/versões do serviço).
- Virar motor de sincronização contínuo (seletivo, pausa, conflitos, bisync permanente) ou dono da réplica (CFAPI/placeholders/VFS próprio) — natureza já rejeitada em `overlay-integrations`.
- Windows/macOS/Android nesta rodada: Linux (Dolphin, Nautilus) primeiro.
- Percentual dentro do emblema do gerenciador (o painel já o exibe; APIs de emblema são nomes de ícone).

## Success Metrics

- Ações suportadas executáveis do gerenciador nas duas superfícies, provadas em sandbox por manager (baseline hoje: 0 ações; só emblemas) — sinal mensurável futuro, a especificar.
- Zero promessas falsas: matriz ação×backend derivada de `operations/fsinfo` (baseline: nenhuma ação exposta).
- Zero segredos em argv/logs/plugin (baseline: plugins atuais nunca chamam RC — regra herdada a preservar).
- Demanda: ao menos evidência observada externa de uso das ações além do operador (baseline hoje: não demonstrada — NC-2 `[NV]`).

## Cost of Inaction

Baixo e conhecido: o observatório atual (painel + emblemas provados em sandbox nos managers) segue honesto; quem precisa agir usa painel, CLI ou rclone GUI. A dor é conveniência de troca de contexto, não perda de dados nem bloqueio — e a demanda externa provada (status) já está atendida.

## Open Questions

- [NEEDS CLARIFICATION: NC-2 herdada do research — demanda observada por ações de gerenciador além do operador/#7923? É a pergunta que falta para valorar qualquer escopo novo.] _(resolvida na iteração 2 — ver delta ao fim)_
- NC-1 herdada como escolha de escopo ao decide: subconjunto lite (só operações com primitiva real) × nenhuma ação nova.
- [NEEDS CLARIFICATION: NC-4 (broker, herdada do research) — canal mínimo seguro menu→RC sem credencial em plugin/processo do FM e sem daemon permanente; destino: spike em shape antes de qualquer specify.]
- Restrições nomeadas: constituição/AGENTS do ALVO (somente leitura; segredos fora de Debug/DTO/erro; RC loopback autenticado); decisão registrada em `overlay-integrations` (sem sync-ownership); superfícies de shell com plugin in-process (não bloquear o FM).

## "Pronto parece" (comportamento observável)

No gerenciador, sobre um arquivo de mount suportado, o usuário encontra as ações que o backend realmente suporta, executa uma delas sem sair do FM, vê o estado convergir com o painel, e não encontra — em lugar nenhum — promessa de fixar/liberação/permissão que o sistema não possa cumprir.

## Iteração 2 — delta de evidência (ciclo 101)

- **Demanda**: varredura sistemática (fórum+GitHub) encontra demanda externa observada pelo job de controlar presença/cache em outras superfícies (13 usuários; builders Win/macOS) e comportamentos adjacentes no Linux (extensão própria de status, pergunta de offline seletivo no Dolphin, pedido de refresh como outcome) — mas **zero** pedidos explícitos de menu de ação em Dolphin/Nautilus nos retornos inspecionados (CL-09/CL-10). A métrica de demanda do problema passa a ser lida assim: job demonstrado, superfície Linux extrapolada com `[INF]` declarado — não fato silencioso.
- **Broker**: padrão shipped resolve a credencial fora do plugin (CL-11); sem daemon, o menu existe enquanto o app abre — pré-condição já aceita pelos emblemas (TTL da projeção). Nada muda nos goals/non-goals; muda a leitura de risco no decide.
