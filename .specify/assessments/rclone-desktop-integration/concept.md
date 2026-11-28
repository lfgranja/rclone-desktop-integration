# Concept: Integração desktop multiplataforma para rclone com overlays e painel de status

- **Slug**: rclone-desktop-integration
- **Created**: 2026-11-28
- **Recommended option**: Option A — GUI principal Tauri v2 + Svelte 5 Runes; painel de status em eframe/egui como exceção; overlays por adaptadores de SO
- **Status**: Draft

## Objetivo da Solução

Entregar uma experiência no espírito de OneDrive/Google Drive: o usuário vê o estado de cache/upload no gerenciador de arquivos e em um painel de status, em Linux, macOS, Windows e Android, sem expor o RC e sem acoplar a GUI a um contrato de endpoint ainda instável. O conceito ataca as metas de `problem.md` usando a porta de domínio já provada no spike (`[EV]` spike `StatusSource`) e respeitando a constituição (princípio VI) e a stack §8 (`[EV]`).

## Options

### Option A — GUI Tauri v2 + Svelte 5 Runes, painel egui como exceção, overlays por adaptadores de SO

- **Sketch**: A GUI principal é uma aplicação Tauri v2 com frontend Svelte 5 Runes (configuração de remotes, mounts, preferências). Um painel de status separado, em eframe/egui, é a exceção autorizada para mostrar o estado detalhado consumido do rclone; ele não substitui a GUI principal. O domínio em Rust expõe uma porta de status e recebe adaptadores: Windows shell (overlay de ícones), macOS Finder Sync, Linux Nemo/Nautilus/Dolphin e Android SAF `DocumentsProvider`. Cada adaptador traduz o mesmo modelo de domínio para a API nativa da plataforma; o adaptador RC isola o contrato do endpoint (`[EV]` spike + stack; `[NV]` APIs de plataforma).
- **Appetite**: large (meses, 4 plataformas) — `[INF]`; spike já reduz a incógnita do consumidor de status.
- **Trade-offs**: Wins — cumpre a stack normativa, preserva a GUI principal, mantém o contrato upstream trocável, cobre Android com integração real, reaproveita o spike. Sacrifices — quatro superfícies nativas distintas aumentam custo de manutenção e testes; painel egui terá aparência não nativa (`[NV]`); entrega completa é longa. Riscos — contrato do @ncw pendente, permissões/notarização em macOS, limites de overlay no Windows, restrições de background no Android (`[NV]`/`[INF]`).
- **Rabbit holes**: (1) tentar transformar egui na GUI principal (proibido pelo texto da ideia e pela stack); (2) cada adaptador de SO virar um cliente RC separado (quebra o princípio VI); (3) polling por arquivo em diretórios grandes — amplificação/DoS (#9036, `[NV]`); (4) insistir em PRs empilhados cross-fork para contribuir upstream (`[NV]` não suportado); (5) esperar o contrato final antes de qualquer especificação (risco de paralisia).

### Option B — Generalizar o spike egui como produto único (smallest thing that could work)

- **Sketch**: Evoluir o spike `rclone-desktop-integration-egui` em um único painel eframe/egui que lista paths e estados, com overlays apenas onde for barato (Linux, via extensões já conhecidas do projeto anterior). Sem GUI Tauri/Svelte.
- **Appetite**: small (dias a poucas semanas) — `[INF]`.
- **Trade-offs**: Wins — começa rápido, valida o consumidor de status e entrega valor visível cedo; reaproveita 100% do spike existente. Sacrifices — viola a stack §8 ao transformar egui na GUI principal, não cobre Windows/macOS/Android de forma equivalente, não oferece configuração de remotes/mounts, e o visual não nativo é aceito explicitamente (`[EV]` stack + `[NV]` egui).
- **Rabbit holes**: (1) "temporariamente" virar a GUI definitiva; (2) multiplicar scripts de integração por file manager sem porta de domínio; (3) chamada HTTP síncrona na thread da UI do spike virando padrão de produção (`[EV]` limitação registrada).

### Option C — Reaproveitar/migrar o projeto anterior Python/GTK ou adotar cliente pronto (buy/inherit instead of build)

- **Sketch**: Retomar https://github.com/lfgranja/rclone-desktop-integration (Python/GTK + extensões Nemo/Dolphin/Nautilus, `rclone_rc_client/`, `rclone-vfs-native-library/`) e portar/manter como base do produto, ou adotar um cliente de terceiros existente.
- **Appetite**: medium para portar o legado; large para cobrir as quatro plataformas na stack padrão — `[INF]`.
- **Trade-offs**: Wins — reaproveita código e conhecimento das extensões Linux; reduz risco de redesign do consumidor RC. Sacrifices — Python como runtime de produção contraria a stack (`[EV]` §3: só exceção de prototipagem com dívida registrada), não há solução pronta que cubra Android SAF e o contrato upstream de forma satisfatória, e a manutenção de GTK legada cria dívida técnica (`[NV]`).
- **Rabbit holes**: (1) portar o legado "linha a linha" e herdar acoplamento direto ao RC; (2) depender de cliente proprietário/pago (fora da norma FOSS); (3) acreditar que extensões Linux se traduzem automaticamente para Finder Sync/Windows shell/SAF.

## Recommendation

**Recomendação explícita: Option A.** Ela é a única que satisfaz simultaneamente as metas de `problem.md` e as restrições normativas: GUI principal em Tauri v2 + Svelte 5 Runes, painel de status em eframe/egui como exceção documentada, e overlays implementados por adaptadores de SO — Windows shell, macOS Finder Sync, Linux Nemo/Nautilus/Dolphin e Android SAF `DocumentsProvider` — todos atrás da mesma porta de domínio. A avaliação comparativa da factory reforça a escolha da GUI (Tauri+Svelte 86.2 vs. egui 64.4) `[EV]`, enquanto o spike já prova que o consumidor de status pode ser isolado do contrato instável `[EV]`. Option B é útil como validação inicial, mas viola a stack se virar produto; Option C carrega dívida legada e não resolve Android. A recomendação **não** depende de contrato upstream final: ele é risco carregado com mitigação arquitetural (adaptador trocável), não pré-requisito para `/speckit.specify`.

## Out of Scope (for the recommended option)

- egui como GUI principal ou substituição do frontend Svelte 5 Runes.
- Reimplementação do rclone, do motor de cache/upload ou da API RC.
- RC exposto fora de loopback; credenciais em texto claro; novos serviços pagos/proprietários.
- Contrato final do @ncw, merge do PR #26, event streaming (#9036) e correção de DoS em diretórios grandes nesta wave.
- Suporte irrestrito a todas as versões do rclone sem matriz de compatibilidade explícita.
- Aparência nativa do painel egui (non-goal declarado).

## Assumptions to Validate

- A porta de domínio do spike (`StatusSource`, `local`/`upload` como `Option<String>`) é suficiente para representar o contrato proposto por @ncw (`status`, `percentage`) sem migrar a UI `[EV]` spike; `[NV]` contrato.
- `DocumentsProvider` consegue traduzir o estado de cache/upload do VFS para o SAF sem depender de um mount VFS visível ao Android `[NV]` — validar com spike Android antes de implementar.
- As APIs de overlay de Windows/macOS/Linux permitem atualização incremental sem polling por arquivo em diretórios grandes `[NV]`/`[INF]`.
- O RC pode ser mantido em loopback com autenticação em todas as plataformas, incluindo Android, sem exigir root `[NV]`.
- Há appetite para large (4 plataformas) na wave seguinte; se não houver, a decomposição deve priorizar desktop + contrato isolado e adiar Android por decisão explícita, não por omissão `[INF]`.

## Critérios de Prontidão para Especificação

- [x] CP001 A solução proposta cobre o problema definido
- [x] CP002 Escopo, não-escopo e trade-offs principais estão explícitos
- [x] CP003 Dependências e impactos relevantes foram identificados
- [x] CP004 Há caminho verificável para validar a solução (testes de contrato da porta; gates do spike; feature `specs/001-rclone-desktop-integration`)
- [x] CP005 Riscos críticos possuem mitigação ou aceite explícito (contrato pendente mitigado por adaptador trocável; RC por loopback/auth)

## Questões em Aberto

- [NEEDS CLARIFICATION: Contrato final @ncw — `status`/`percentage`/`vfs/dir-status` ou taxonomia do fork? (risco carregado)]
- [NEEDS CLARIFICATION: O painel egui roda como processo separado ou embedado no Tauri? (decisão de implementação, não de conceito)]
- [NEEDS CLARIFICATION: Android entra na primeira entrega ou em wave posterior?]
- [NEEDS CLARIFICATION: Como validar overlay no macOS sem conta de desenvolvedor/notarização durante o desenvolvimento?]
