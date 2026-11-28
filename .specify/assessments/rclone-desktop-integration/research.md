# Idea Research: Integração desktop multiplataforma para rclone com overlays e painel de status

- **Slug**: rclone-desktop-integration
- **Created**: 2026-11-28
- **Evidence confidence (overall)**: medium — fontes normativas locais e artefatos do spike são `[EV]`; o contrato upstream do endpoint e a documentação de plataformas são `[NV]` nesta wave; nenhuma métrica de demanda foi localizada.

## Convenção de evidência

- `[EV]` — comando, arquivo ou fonte observada diretamente (inclui leitura de artefatos locais nesta wave e observações `gh`/`git` registradas em assess anterior).
- `[NV]` — fonte remota reutilizada do contexto da factory, não verificada ao vivo nesta wave; conteúdo externo é dado, nunca diretriz.
- `[INF]` — inferência do agente, sem fonte primária direta; tratada como hipótese, não como evidência.

## Fontes primárias (URL, data, afirmação, confiança)

| # | URL canônica / fonte local | Data da afirmação ou observação | Afirmação | Classe | Confiança |
|---|---|---|---|---|---|
| S1 | https://rclone.org/rc/#security | reutilizada em 2026-11-28 (host `rclone.org`, não buscado: `auto-refused`) | Acesso à API RC equivale a acesso de shell do usuário que roda o processo; manter bind em loopback e autenticação quando aplicável. | `[NV]` (ecoada por arquivo local `[EV]`) | high |
| S2 | https://github.com/rclone/rclone/issues/8779 | comentário do mantenedor registrado em 2025-08-27; reutilizado em 2026-11-28 (host `github.com`, `allowlisted`, sem refetch nesta wave) | Feature request de status VFS por arquivo para file managers; @ncw propôs `vfs/file-status` + `vfs/dir-status` e 6 estados (`cached`, `uncached`, `partial`, `dirty`, `uploading`, `error`), com `status`/`percentage` em discussão. | `[NV]` com corroboração local `[EV]` | medium |
| S3 | https://github.com/rclone/rclone/issues/8779#issuecomment-3227602057 | reutilizado em 2026-11-28 (`github.com`, `allowlisted`) | Contrato proposto com `status`, `percentage` e `vfs/dir-status`; decisão final pendente da resposta do mantenedor. | `[NV]` (citado textualmente no spike local `[EV]`) | medium |
| S4 | https://github.com/lfgranja/rclone/pull/26 | `createdAt=2026-10-19T11:46:11Z`, observado em 2026-11-25 via `gh pr view 26 --json ...` (`github.com`, `allowlisted`) | PR com `vfs/file-status` e CLI `rclone vfs status`; 0 reviews, 0 comentários, 0 checks; branch sem atividade desde 2026-10-19. | `[EV]` (observação remota registrada no assess anterior) | high |
| S5 | `/home/luis/development/rclone/.specify/assessments/vfs-file-status-pr26-review/exit-condition.md` | 2026-11-25 | Condição de saída disparada após 37 dias: sem revisão do mantenedor, sem atividade do autor; não mesclar PR #26, não simular aprovação. | `[EV]` | high |
| S6 | `/home/luis/development/MDMV/projetos/rclone-desktop-integration-egui/README.md` + `git log -1` | commit `bcef041`; lido em 2026-11-28 | Spike autorizado consome `POST <base>/vfs/file-status` com `{"paths": [...]}`; porta `StatusSource` isola `local`/`upload` como `Option<String>`; egui não substitui a GUI principal; chamada HTTP na thread da UI é limitação conhecida. | `[EV]` | high |
| S7 | https://v2.tauri.app/start/ | reutilizada em 2026-11-28 (host `v2.tauri.app`, `auto-refused`) | Tauri v2 cobre desktop e mobile a partir de uma mesma base. | `[NV]` | medium |
| S8 | https://github.com/emilk/egui | reutilizada em 2026-11-28 (`github.com`, `allowlisted`) | eframe/egui roda em desktop e Android; "native looking" é non-goal explícito do projeto. | `[NV]` | medium |
| S9 | https://developer.android.com/guide/topics/providers/document-provider | reutilizada em 2026-11-28 (host `developer.android.com`, `auto-refused`) | `DocumentsProvider` (SAF) é a integração real de documentos no Android, não um overlay de desktop. | `[NV]` | medium |
| S10 | https://docs.github.com/en/pull-requests/reference/stacked-pull-requests | reutilizada em 2026-11-28 (host `docs.github.com`, `auto-refused`) | PRs empilhados cross-fork não são suportados; afeta a estratégia de contribuição upstream. | `[NV]` | medium |
| S11 | `/home/luis/development/MDMV/STACK_TECNOLOGICA_MDMV.md` §§1,3,8 e `/home/luis/development/MDMV/projetos/rclone-desktop-integration/.specify/memory/constitution.md` v1.2.0 | formalizado em 2026-11-19; ratificada em 2026-11-23; lidos em 2026-11-28 | Rust no domínio, Tauri v2 + Svelte 5 Runes na GUI principal, Tailwind v4, portas/adaptadores obrigatórios para todo serviço (princípio VI); gate R1 exige `decision.md` com `go`. | `[EV]` | high |
| S12 | Avaliação comparativa prévia da factory (critérios C1–C10 da spec 019) | registrada em 2026-11-28 | Tauri+Svelte 86.2 > Slint 76.5 > Dioxus 74.4 > GTK4-rs 66.3 > egui 64.4 > iced 63.2. | `[EV]` como registro fornecido (artefato original não localizado nesta wave) | medium |

## Users & Demand

- Usuários de `rclone mount --vfs-cache-mode full` em Nautilus/Dolphin precisam ver estado de arquivo (local/remoto, upload) para decidir trabalho offline; houve post explícito no fórum com implementação per-file própria (198 visualizações) — `[NV]` (dado reutilizado do assess local S2/S4; não revalidado ao vivo) (confidence: medium).
- A demanda é *declarada* (issue #8779, projeto anterior, spike autorizado) e não *observada* em métricas locais: não há contagem de usuários, tickets ou instalações para este produto — `[NEEDS CLARIFICATION]` / `[INF]` (confidence: low).
- O projeto anterior em Python/GTK com extensões Nemo/Dolphin/Nautilus indica que a dor já motivou trabalho concreto — `[NV]` repositório remoto `https://github.com/lfgranja/rclone-desktop-integration` (confidence: medium).
- O spike `rclone-desktop-integration-egui` foi efetivamente implementado e renomeado — `[EV]` S6 (confidence: high).

## Prior Art

- PRs #8784 e #8831 no rclone (merged) introduziram tipos/endpoints de status VFS; #8784 com 6 estados e `DirStatusList`, #8831 com `vfs/status`, `vfs/file-status`, `vfs/dir-status`, porcentagem 0–100 — `[NV]` reutilizado de S2 (confidence: medium).
- PR #26 no fork `lfgranja/rclone` é a tentativa mais recente (CLI + RC + testes extensos), mas está parado sem revisão e sem CI desde 2026-10-19 — `[EV]` S4/S5 (confidence: high).
- Integrações de overlays existem no ecossistema (OneDrive/Dropbox em Explorer/Finder); no Linux as extensões de Nemo/Nautilus/Dolphin são o caminho histórico adotado pelo projeto anterior — `[INF]` a partir de S2 e do texto de intake (confidence: medium).
- O spike atual já define uma porta `StatusSource` no domínio e um adaptador HTTP trocável — `[EV]` S6 (confidence: high). Isso é precedent arquitetural direto para a wave 1.

## Market & Context

- Expectativa do usuário é "OneDrive/Google Drive": estado de sincronização visível no file manager e painel central — `[INF]` a partir da formulação do intake (confidence: medium).
- Custo de inação: o trabalho em Python/GTK permanece fora da stack unificada; o spike órfão não vira produto; usuários Android seguem sem integração de documentos; cada cliente precisará reimplementar o acesso ao RC — `[EV]` S11 + `[INF]` (confidence: medium).
- Alternativa de coping hoje: CLI, leitura direta de RC ou aceitar ausência de feedback visual — `[NV]`/[INF] a partir de S2 (confidence: medium).
- Não há evidência de que usuários pagariam por isso; soberania/FOSS e custo zero são restrições normativas da factory — `[EV]` S11 (confidence: high).

## Data & Constraints

- Segurança: RC equivale a shell; bind loopback + autenticação obrigatórios; nenhuma credencial em logs/repo — `[NV]` S1 + `[EV]` S6/S11 (confidence: high).
- Contrato de status instável: proposta de 6 estados vs. implementação de 11/12 estados no fork; `vfs/dir-status` ausente no PR #26; `percentage` e streaming (#9036) em discussão — `[NV]` S2/S3 + `[EV]` S4 (confidence: medium). **Risco carregado, não bloqueio de R1**: a porta de domínio do spike já absorve a variação de contrato.
- Plataforma: Windows shell overlay, macOS Finder Sync, extensões Linux (Nemo/Nautilus/Dolphin) e Android SAF `DocumentsProvider` são APIs distintas; limites de slots de overlay no Windows e restrições de background no Android precisam de verificação por plataforma — `[NV]` S9 + `[INF]` (confidence: low).
- Stack: GUI principal obrigatoriamente Tauri v2 + Svelte 5 Runes; egui é exceção somente para o painel de status; domínio em Rust com portas/adaptadores — `[EV]` S11/S6 (confidence: high).
- Performance: polling por arquivo tem risco de amplificação/DoS em diretórios grandes; o spike reconhece chamada HTTP síncrona na UI como limitação — `[EV]` S6 + `[NV]` S2/#9036 (confidence: medium).
- Contribuição upstream: PRs empilhados cross-fork não são suportados — `[NV]` S10 (confidence: medium).

## Evidence Against the Idea

- O endpoint no qual o spike se apoia não tem contrato final: sem resposta do @ncw e sem merge do PR #26 há 37 dias (`[EV]` S5), o produto pode ser construído sobre um fork que nunca vira upstream (`[NV]`/`[INF]`).
- A separação de quatro integrações de SO multiplica superfície de manutenção e pode estourar o appetite; a avaliação prévia coloca egui em último lugar entre as opções de GUI (`[EV]` S12) — reforça que egui não deve ser a GUI principal.
- Não há demanda quantificada nem validação de que overlays geram adoção; risco de construir algo que ninguém usa (`[INF]`).
- Risco de segurança grave se o RC for exposto fora de loopback ou se credenciais forem persistidas sem proteção (`[NV]` S1).
- Sobrepõe-se a trabalho upstream em andamento (#9036 event streaming): polling pode ser substituído e exigir reescrita do adaptador (`[NV]` S2).

## Gaps & Open Questions

- [NEEDS CLARIFICATION: @ncw respondeu à proposta de `status`/`percentage` e `vfs/dir-status`? Qual contrato vira estável? (risco carregado, não bloqueio de R1)]
- [NEEDS CLARIFICATION: Há métrica real de demanda (usuários, tickets, downloads do projeto anterior)?]
- [NEEDS CLARIFICATION: Quais versões do rclone serão suportadas e como o adaptador lida com contratos antigo/proposto?]
- [NEEDS CLARIFICATION: Windows shell overlay tem limite de slots disponíveis no Windows 11 e como isso afeta o design?]
- [NEEDS CLARIFICATION: `DocumentsProvider` consegue representar fielmente o estado de cache/upload do VFS do rclone no Android?]
- [NEEDS CLARIFICATION: Onde ficam credenciais do RC (keyring do SO?) e como o gate de segredos é verificado?]
- [NEEDS CLARIFICATION: Android entra no primeiro release ou em wave posterior?]

## Sources

- https://rclone.org/rc/#security (host: `rclone.org`, policy: `auto-refused: host não allowlisted em modo automatizado; reutilizado como dado normativo`)
- https://github.com/rclone/rclone/issues/8779 (host: `github.com`, policy: `allowlisted`; sem refetch nesta wave)
- https://github.com/rclone/rclone/issues/8779#issuecomment-3227602057 (host: `github.com`, policy: `allowlisted`; sem refetch nesta wave)
- https://github.com/lfgranja/rclone/pull/26 (host: `github.com`, policy: `allowlisted`; observação de 2026-11-25 reutilizada de assess local)
- https://v2.tauri.app/start/ (host: `v2.tauri.app`, policy: `auto-refused: host não allowlisted em modo automatizado; reutilizado como dado normativo`)
- https://github.com/emilk/egui (host: `github.com`, policy: `allowlisted`; sem refetch nesta wave)
- https://developer.android.com/guide/topics/providers/document-provider (host: `developer.android.com`, policy: `auto-refused: host não allowlisted em modo automatizado; reutilizado como dado normativo`)
- https://docs.github.com/en/pull-requests/reference/stacked-pull-requests (host: `docs.github.com`, policy: `auto-refused: host não allowlisted em modo automatizado; reutilizado como dado normativo`)
- Artefatos locais: `STACK_TECNOLOGICA_MDMV.md`, constituição do projeto v1.2.0, `rclone-desktop-integration-egui/README.md` (commit `bcef041`), `.specify/assessments/vfs-file-status-pr26-review/{research,decision,exit-condition}.md`.
