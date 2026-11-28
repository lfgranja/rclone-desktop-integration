# Decision: Integração desktop multiplataforma para rclone com overlays e painel de status

- **Slug**: rclone-desktop-integration
- **Decided**: 2026-11-28
- **Verdict**: go
- **Veredito: go** (gate R1 — `specify` liberado)
- **Artifacts reviewed**: intake.md (sim) | research.md (sim) | problem.md (sim) | concept.md (sim)

## Scorecard

| Criterion | Rating | Justification |
|-----------|--------|---------------|
| Problem validity | strong | Dor declarada e observada em artefatos locais: spike autorizado (`bcef041`), issue #8779, projeto anterior Python/GTK e assess do endpoint sem evolução há 37 dias; ausência de métricas não invalida o problema, apenas limita sua quantificação. |
| Evidence strength | adequate | Múltiplas fontes primárias com classificação explícita: `[EV]` (stack, constituição, spike, exit-condition) e `[NV]` (rclone.org, issues #8779/#9036, Tauri, egui, SAF, stacked PRs); nenhum dado quantitativo de demanda e contrato upstream sem resposta final — insuficiente para `strong`, suficiente para `go`. |
| Value vs. inaction | strong | Sem o produto, usuários seguem sem sinal de cache/upload, legado fora da stack permanece órfão, spike não vira capacidade verificável e janela de influência no contrato upstream se fecha. |
| Feasibility / appetite | adequate | Option A é credível e começa da porta já implementada no spike, mas exige large (4 plataformas nativas + Android SAF); riscos de plataforma e de contrato são reais e não eliminados. |
| Strategic fit | strong | Alinhado a `STACK_TECNOLOGICA_MDMV.md` §§3,8 (Rust/Tauri/Svelte 5) e ao princípio VI da constituição (portas/adaptadores); egui é exceção restrita ao painel, exatamente como autorizado; Tauri+Svelte lidera a avaliação prévia (86.2). |
| Risk posture | adequate | Riscos mapeados e mitigáveis: RC como shell → loopback/auth; contrato instável → porta de domínio com 2 adaptadores, registro como risco carregado; fragmentação de SO → adaptadores por plataforma; polling/DoS → limites e caminho de migração para event streaming; egui não nativo → non-goal aceito. Nenhum risco é `unknown` sem dono. |

## Verdict & Rationale

**Veredito: go** (gate R1 da constituição: `specify` exige `decision.md` com `go`). O problema é real, a evidência é `adequate` (não `weak`, não `unknown`), há opção recomendada (Option A) e o custo da inação supera o custo de especificar agora. A recomendação preserva a GUI principal em Tauri v2 + Svelte 5 Runes, mantém eframe/egui como painel de status excepcional e coloca Windows shell, macOS Finder Sync, Linux Nemo/Nautilus/Dolphin e Android SAF `DocumentsProvider` atrás de adaptadores de uma mesma porta de domínio.

O **contrato do endpoint está pendente da resposta do @ncw** (`[NV]` issue #8779 / comentário propondo `status`, `percentage` e `vfs/dir-status`; `[EV]` spike e exit-condition de 2026-11-25 registram que o PR #26 segue sem revisão). Ele é registrado como **risco carregado**, não como bloqueio de R1: a porta `StatusSource` do spike já demonstra que a variação de contrato pode ser absorvida por um adaptador sem reescrever a UI; `/speckit.specify` deve carregar o risco como requisito de compatibilidade e critério de aceite, não como pré-condição para começar. Não há `kill` porque a direção é estratégica e o investimento prévio é real; não há `needs-clarification` porque nenhuma incógnita impede de especificar o isolamento de contrato e a arquitetura de adaptadores.

## If needs-clarification

Não aplicável — veredito `go`. Itens que permanecem em aberto são **carregados como risco/pergunta de clarify**, não bloqueantes de R1:

- [NEEDS CLARIFICATION: resposta final do @ncw sobre `status`/`percentage` e `vfs/dir-status` — risco carregado, monitorar durante `specify`/`clarify`.]
- [NEEDS CLARIFICATION: Android na primeira entrega ou wave posterior — decidir no máximo em `clarify` (gate R3).]
- [NEEDS CLARIFICATION: baseline de latência e demanda quantificada — medir/validar durante `specify`.]
- **Revisit stage**: `research` apenas se o contrato upstream mudar de forma incompatível com a porta de domínio; nesse caso, reavaliar a mitigateção (adaptador) em `shape` sem reabrir R1 automaticamente.

## If go — Handoff to `/speckit.specify`

- **Problem**: usuários de rclone nas quatro plataformas não têm estado de cache/upload visível no file manager nem painel unificado; dependem de CLI/RC ou extensões legadas fora da stack.
- **Chosen approach**: Option A — GUI principal Tauri v2 + Svelte 5 Runes; painel de status em eframe/egui como exceção; overlays por adaptadores de SO (Windows shell, macOS Finder Sync, Linux Nemo/Nautilus/Dolphin, Android SAF `DocumentsProvider`); domínio Rust com porta de status e adaptador RC trocável.
- **In scope**: (1) porta de domínio de status e modelo estável; (2) adaptador RC com compatibilidade para contrato do fork e contrato proposto upstream; (3) painel egui consumindo a porta (sem HTTP na thread da UI); (4) GUI principal Tauri v2 + Svelte 5 Runes; (5) adaptadores de overlay por plataforma com contratos de teste; (6) configuração de segurança RC (loopback/autenticação; sem segredos em log/repo); (7) feature `specs/001-rclone-desktop-integration` prevista em `.specify/feature.json` `[EV]`.
- **Out of scope**: egui como GUI principal; reimplementar rclone/cache/upload; RC público; credenciais em claro; merge/upstream do PR #26; event streaming (#9036) e DoS em diretórios grandes; eventuais serviços pagos/proprietários; aparência nativa do painel egui.
- **Success metrics**: p95 de atualização de status ≤ 5 s (baseline a medir); 4 adaptadores de plataforma com testes de contrato; 100% do acesso via porta de domínio com ≥2 adaptadores testados; 100% RC em loopback/autenticação nos testes e zero segredos nos gates; zero regressões de build/lint na GUI principal; adoção a definir em `clarify`.
- **Carried-forward open questions**: contrato final @ncw (risco carregado); versões do rclone e matriz Linux suportadas; Android na primeira entrega; validação de overlays sem notarização em macOS; capacidade real do SAF de representar estado VFS; baseline de latência/demanda.

## Próximo passo

`/speckit.specify` com o handoff acima como entrada, na feature `specs/001-rclone-desktop-integration`. Nenhum gate, lint, teste, formatação ou operação de git foi executada nesta wave de assess.
