# Problem Definition: Integração desktop multiplataforma para rclone com overlays e painel de status

- **Slug**: rclone-desktop-integration
- **Created**: 2026-11-28
- **Inputs used**: intake.md (sim) | research.md (sim) | user input (ideia capturada na wave 1)
- **Status**: Draft

## Problem Statement / Declaração do Problema

Usuários de rclone em Linux, macOS, Windows e Android não dispõem de uma experiência integrada que mostre, no próprio gerenciador de arquivos, o estado de cache/upload dos arquivos e, em um painel único, o progresso detalhado das operações: hoje dependem da CLI, de RC bruto ou de extensões legadas em Python/GTK fragmentadas por plataforma, sem suporte real no Android. Isso importa agora porque a stack MDMV foi formalizada (Rust + Tauri v2 + Svelte 5 Runes + portas/adaptadores) e existe um spike autorizado que prova o consumidor de status, mas o contrato do endpoint upstream permanece sem decisão final — `[EV]`/`[NV]`.

O problema está no espaço do problema: **falta sinalização confiável e multiplataforma do estado dos arquivos gerenciados pelo rclone**, não falta uma biblioteca de UI específica.

## Evidências Observadas

- `[EV]` Spike `rclone-desktop-integration-egui` (commit `bcef041`) implementa `StatusSource`, adaptador HTTP para `POST /vfs/file-status` e janela eframe; README registra que o contrato final depende do mantenedor e que a chamada HTTP na thread da UI é limitação conhecida.
- `[EV]` `STACK_TECNOLOGICA_MDMV.md` §§3,8 e constituição v1.2.0 exigem Rust no domínio, Tauri v2 + Svelte 5 Runes na GUI principal e adaptadores para todo serviço (princípio VI); gate R1 exige `decision.md` com `go`.
- `[EV]` Assess local `vfs-file-status-pr26-review/exit-condition.md` (2026-11-25): PR #26 sem review, sem checks e sem atividade há 37 dias; condição de saída disparada.
- `[NV]` Issue https://github.com/rclone/rclone/issues/8779 e comentário do @ncw propõem `vfs/file-status`, `vfs/dir-status`, `status`/`percentage`; decisão final pendente.
- `[NV]` Projeto anterior https://github.com/lfgranja/rclone-desktop-integration (Python/GTK, extensões Nemo/Dolphin/Nautilus) demonstra tentativa prévia fora da stack atual.
- `[NV]` https://rclone.org/rc/#security: RC equivale a shell; loopback/autenticação obrigatórios.
- `[INF]` Nenhuma métrica de adoção, ticket ou contagem de usuários foi localizada; a dor é declarada por fontes históricas, não medida neste projeto.

## Affected Users & Stakeholders / Usuários e Stakeholders Afetados

- **Usuários desktop (Linux, macOS, Windows)** — quem usa `rclone mount` com cache e precisa saber se um arquivo está local, sujo, em upload ou com erro sem sair do file manager (`[EV]` spike + `[NV]` issue #8779).
- **Usuários Android** — precisam de integração de documentos via SAF `DocumentsProvider`; overlays de desktop não se aplicam (`[NV]` documentação Android). `[NEEDS CLARIFICATION: volume de usuários móveis]`.
- **Operadores/administradores** — diagnosticam upload e cache; hoje sem painel unificado (`[INF]`).
- **Stakeholders**: mantenedores MDMV (conformidade com stack e constituição), mantenedor do rclone/@ncw (dono do contrato upstream), equipe da GUI (evita substituir Tauri por egui), responsável por segurança (RC como shell).

## Goals / Metas

- Tornar o estado de cache/upload observável de forma consistente em múltiplas plataformas, via portas de domínio com adaptadores por sistema operacional `[EV]` constituição VI.
- Oferecer painel de status que consuma o estado sem expor o RC e sem acoplar a GUI a um contrato upstream instável `[EV]` spike.
- Preservar a GUI principal em Tauri v2 + Svelte 5 Runes, mantendo egui restrito ao painel autorizado `[EV]` stack §8.
- Cobrir Android com integração real de documentos, não com um overlay de desktop adaptado à força `[NV]` SAF.
- Manter o domínio trocável: um adaptador para o contrato atual do fork e outro para a proposta upstream, sem reescrever a UI `[EV]` spike.

## Non-Goals / Fora do Escopo

- Substituir a GUI principal por eframe/egui (exceção é somente o painel de status).
- Reimplementar o rclone, seu motor de cache/upload ou sua API RC no produto.
- Expor o RC fora de loopback ou persistir credenciais em texto claro no repositório.
- Garantir merge upstream do PR #26 ou contrato final do @ncw dentro desta wave (risco carregado).
- Implementar event streaming upstream (#9036) ou resolver o problema de DoS em diretórios grandes nesta wave.
- Buscar aparência "native looking" no painel egui (`[NV]` non-goal explícito do egui).
- Serviços pagos, lock-in proprietário ou dependências fora da stack FOSS normativa.

## Success Metrics / Métricas de Sucesso

- Latência ponta a ponta da atualização de status após mudança no VFS: p95 ≤ 5 s em cenário de teste com carga representativa (baseline: desconhecido — `[NEEDS CLARIFICATION: medir no spike antes do specify]`).
- Cobertura de plataforma: 4 adaptadores de integração (Windows shell, macOS Finder Sync, Nemo/Nautilus/Dolphin no Linux, Android SAF `DocumentsProvider`) com testes de contrato por plataforma (baseline: 0 no produto; 1 spike desktop `[EV]`).
- Isolamento de contrato: 100% do acesso a status passa pela porta de domínio, com pelo menos 2 adaptadores intercambiáveis testados (contrato do fork e contrato proposto) (baseline: 1 adaptador no spike `[EV]`).
- Segurança: 100% das conexões RC em testes usam loopback/autenticação; zero segredos em logs e repositório nos gates (baseline: spike não armazena credenciais `[EV]`).
- UI: 0 regressões de build/lint na GUI principal (Tauri + Svelte) e painel egui executando fora do caminho crítico da GUI (baseline: spike com HTTP síncrono na thread da UI `[EV]`).
- Adoção/valor percebido: `[NEEDS CLARIFICATION: métrica de usuários ativos ou pesquisa qualitativa — não há baseline]`.

## Cost of Inaction / Custo da Inação

Sem o produto, usuários continuam sem sinal visual de cache/upload no file manager (especialmente no Linux e Android), o esforço anterior em Python/GTK permanece órfão e fora da stack unificada `[NV]`/`[EV]`, o spike autorizado não evolui para algo verificável, e cada integração futura corre o risco de chamar o RC diretamente — violando o princípio VI da constituição `[EV]`. Além disso, a janela para influenciar o contrato upstream se fecha: o PR #26 já acumulou 37 dias sem revisão `[EV]`, e adiar a especificação adiciona retrabalho quando o contrato final do @ncw chegar `[INF]`. O custo em usuários/horas não foi quantificado `[NEEDS CLARIFICATION]`.

## Causas e Restrições Conhecidas

- **Causas prováveis**: ausência histórica de uma API de status estável no rclone (`[NV]` #8779); fragmentação das APIs de overlay por SO (`[INF]`); projeto legado em Python/GTK fora da stack MDMV (`[NV]`).
- **Restrições**: RC equivale a shell — loopback/autenticação obrigatórios (`[NV]`); GUI principal fixa em Tauri v2 + Svelte 5 Runes (`[EV]`); domínio via portas/adaptadores (`[EV]`); PRs empilhados cross-fork não suportados (`[NV]`); contrato final pendente do mantenedor (`[NV]`).
- **Dependências**: decisão de contrato do endpoint (risco, não bloqueio), spike `rclone-desktop-integration-egui`, feature `specs/001-rclone-desktop-integration` prevista em `.specify/feature.json` `[EV]`.

## Critérios para Considerar o Problema Bem Definido

- [x] PD001 O problema está descrito de forma específica e observável
- [x] PD002 O impacto e os afetados estão claros
- [x] PD003 As evidências locais relevantes foram registradas
- [x] PD004 O escopo dentro/fora está explícito
- [x] PD005 As restrições e dependências críticas estão documentadas

## Open Questions / Questões em Aberto

- [NEEDS CLARIFICATION: Qual é a resposta final do @ncw sobre `status`/`percentage` e `vfs/dir-status`? (carregado como risco; não bloqueia R1)]
- [NEEDS CLARIFICATION: Há demanda quantificada e baseline de latência/adoção?]
- [NEEDS CLARIFICATION: Quais versões do rclone e quais distribuições Linux (Nemo/Nautilus/Dolphin) entram no primeiro release?]
- [NEEDS CLARIFICATION: Android integra na primeira entrega ou em wave posterior?]
- [NEEDS CLARIFICATION: Como medir "estado correto" no file manager em cada plataforma sem acesso a telemetria do usuário?]
