<!-- Sync Impact Report — constituição v1.3.0:
- Version change: 1.2.0 → 1.3.0
- Modified principles: nenhum dos seis renomeado; textos reescritos para o objetivo deste satélite
- Added principles: VII. Estado Operacional Pertence ao rclone; VIII. Contrato de Status Trocável por Configuração
- Added sections: Requisitos de Segurança, Persistência e Desempenho; Stack, Workspace e Gates de Qualidade
- Removed sections: nenhuma. O conteúdo de "Normas de Trabalho deste Workspace" e "Processo de Desenvolvimento e Portarias" foi preservado nas seções novas
- Follow-up TODOs: nenhum placeholder diferido; ratificação humana da emenda via PR pendente
- Change type: MINOR — dois princípios MUST novos e seções concretas para o satélite, sem remover princípios existentes
- Base: constituição v1.2.0 da mdmv-dark-factory, adaptada ao objetivo de integração desktop para rclone
- Status: rascunho para revisão humana; remover este bloco antes de commitar a emenda
-->

# rclone-desktop-integration Constitution

## Core Principles

### I. Trabalho Determinístico Primeiro

Todo trabalho que pode ser feito por script, template ou ação de código é feito assim, antes de escrita manual. Contratos, fixtures, modelos e o DAG de tarefas são definidos antes do código. Revisão de LLM é advisory e nunca substitui gate determinístico.

Rationale: reduz variância e custo; decisões de implementação não são delegadas ao modelo quando existe procedimento.

### II. Invariantes Testadas por Property-Based Testing

Todo invariante relevante é coberto por `proptest`: totalidade dos estados canônicos, faixa de `percentage` entre 0 e 100, monotonicidade de `generation`, imutabilidade de `Unmanaged`, simetria dos dois contratos de status e limites do agrupamento em lote. Testes de I/O usam `tempfile`. Casos de symlink e path traversal acompanham toda fronteira de mount, URI ou arquivo de preferências.

Rationale: exemplos isolados não cobrem classes inteiras de entradas.

### III. Linting no Nível Mais Estrito Não Conflitante

O nível mais estrito viável é obrigatório: `cargo fmt` com `max_width = 100`, `clippy::pedantic = "deny"` e `-D warnings`, com lint antes de teste no `verify.sh`. `unsafe_code = "forbid"`. Enquanto o front-end não tiver configuração própria, não presumir ESLint ou Prettier.

Rationale: dívida técnica e variância de implementação são mais caras que a configuração inicial dos gates.

### IV. Roteamento de Modelo por Custo/Benefício

Cada tarefa de planejamento, pesquisa, implementação ou revisão usa o modelo mais barato adequado. Nenhum modelo é escolhido por hábito. Quando existe procedimento determinístico, o procedimento prevalece sobre inferência.

Rationale: custo e disponibilidade importam, mas não autorizam relaxar gate nem delegar decisão de implementação.

### V. Governança do Fluxo SDD com Portarias Obrigatórias

O fluxo `constitution → intake → research → define → shape → decide → specify → clarify → plan → checklist → tasks → analyze → taskstoissues → implement → converge → validate → release` é executado na ordem definida. Nenhuma portaria é pulada. Princípio MUST violado é CRITICAL. `converge` é append-only. `release` depende de `validate` aprovado.

Gates: R1 exige `Veredito: go` em `decision.md`; R3 admite no máximo três esclarecimentos, um por vez; R4 exige `validate.md` aprovado antes de R7; R5 só corre com bug reportado; R6 converte cada `T###` em issue rastreável após `analyze` e antes de `implement`; R7 exige SemVer, changelog ligando FR/T/bug, rollback e comunicação.

Rationale: consistência da cadeia especificação → plano → tarefas → código.

### VI. Acoplamento por Adaptador/Interface e Roteamento de Provedores

**MUST**: código de domínio não importa nem instancia rclone, RC, sistema operacional, persistência, log, auth, SDK ou provedor concreto. Todo acoplamento externo passa por porta explícita em `libs/domain/src/ports/` e adaptador correspondente em `libs/infra/`.

**MUST, quando viável/desejável**: se o custo ou o comportamento da operação diferir entre provedores, o sistema prevê roteador determinístico, auditável e reversível.

Rationale: acoplamento direto torna trocas caras e impede acomodar mudanças de contrato sem alterar o domínio.

### VII. Estado Operacional Pertence ao rclone

**MUST**: remotes, cache VFS, uploads e jobs permanecem apenas na configuração e na API RC do rclone. `StateStore` persiste somente `Preference` e a configuração de conexão, com escrita atômica e permissão `0o600` via `SecureFileCreator` e `PathValidator`. Nenhum banco local, SQLite, Postgres, ORM ou IdP entra neste cliente. Nenhuma apresentação lê diretamente RC, arquivo de config do rclone ou arquivo de preferências.

Rationale: duplicar o estado operacional cria divergência e dados antigos apresentados como vigentes, além de contrariar o objetivo do satélite.

### VIII. Contrato de Status Trocável por Configuração

**MUST**: a aplicação aceita ao menos dois formatos de status. O formato do fork usa `paths`/`statuses` com `local`, `upload` e `bytes`. A proposta upstream usa `status`, `percentage` e `vfs/dir-status`. A escolha fica em configuração externa à apresentação. A conversão para `PathStatus` ocorre na camada de acesso. Nenhum painel, overlay, serviço ou provedor Android trata um formato como estável. A suíte de 20 casos passa 20/20 nos dois formatos, sem diferença observável.

A resposta do mantenedor na issue #8779 está `[NV]`. O contrato pendente é risco carregado, não bloqueio.

Rationale: a mudança upstream é absorvida no adaptador sem reescrever domínio, GUI, overlays ou SAF.

## Requisitos de Segurança, Persistência e Desempenho

- API RC: bind em loopback por padrão, `localhost:5572`; autenticação obrigatória com `--rc-user`/`--rc-pass` ou `--rc-htpasswd`; TLS se a porta for alcançável por terceiros; `--rc-no-auth` nunca fora de loopback; configuração não loopback sem autenticação é recusada antes de qualquer conexão. Acesso ao RC equivale a acesso de shell.
- Segredos: credenciais ficam em `.tokens/` com `0o600`, referenciadas por `CredentialRef`; comparação com `subtle::ConstantTimeEq`; `AuthSession` nunca expõe segredo em `Debug` ou `Display`; nenhum segredo em log, erro, relatório ou arquivo legível por terceiros.
- Paths: `PathValidator` roda antes de qualquer I/O. Symlink é resolvido e classificado como gerenciado somente se o destino estiver dentro de mount configurado. Fora do mount, o arquivo é `Unmanaged`: sem consulta de status e sem overlay.
- Degradação: mount ausente vira `Unavailable` com timestamp antigo identificado como tal; cache em reinício vira `CacheRestarting`; desconexão vira `Disconnected`; retentativa usa backoff exponencial limitado. A aplicação nunca encerra por falha de origem e nunca apresenta valor antigo como atual.
- Desempenho: p95 de até 5 s entre mudança no VFS e exibição no painel e no overlay; no máximo uma consulta por 50 entradas visíveis; no máximo quatro consultas agrupadas por ciclo; nenhuma consulta por arquivo em diretório com mais de 1.000 entradas; alvo validado em 10.000 entradas com 200 visíveis. A UI não bloqueia durante consulta.
- Plataformas: Linux com Nemo, Nautilus e Dolphin; macOS com Finder Sync; Windows com shell overlay e icon handlers; Android com SAF `DocumentsProvider`, sem mount nativo, root ou elevação. Ausência de mecanismo de overlay reduz a funcionalidade com aviso explícito, sem derrubar painel nem gestão de remotes.

## Stack, Workspace e Gates de Qualidade

- Workspace Aroeira adaptada: `libs/domain/` em Rust puro com modelo, portas e serviços; `libs/infra/` com adaptadores de RC, storage, overlays, redação de segredos e bridge Android; `apps/desktop/` com Tauri v2 e Svelte 5; `apps/status-bar/` com eframe/egui apenas como diagnóstico confinado, conforme ADR 0003; `apps/android/provider/` em Kotlin; `tests/` transversais e `scripts/ci/` com gates. Sem backend nesta feature.
- Rust edition 2021 com versão fixada em `rust-toolchain.toml`. Erros com `Result<T, E>` e `?`; `thiserror` em libs e `anyhow` em apps; `.unwrap()` e `.expect()` proibidos em produção; `tokio` para código assíncrono. Nenhuma chamada síncrona à origem de estado no caminho de interação da UI.
- Front-end com Svelte 5 Runes obrigatórias (`$state`, `$derived`, `$effect`, `$props`); `export let` e stores legados proibidos; Tailwind CSS v4; `cn()` de `$lib/utils`; `lucide-svelte`; componentes shadcn-svelte copiados para `src/lib/components/ui/`; `{#snippet}` para slots.
- TDD obrigatório: cada story começa com tarefa `EXPECT RED`; o verde só é reivindicado com execução real e saída observada. Testes de segurança ficam separados: path traversal, symlink, permissões, matriz bind/autenticação RC e varredura de segredos.
- Gate autoritativo do satélite: `./verify.sh`, na ordem fmt → clippy pedantic → `cargo nextest run` → Vitest → Playwright → varredura de segredos. Gates de supply-chain usam `cargo deny check` e `cargo audit`. Gates determinísticos da factory são executados com `--root` apontando para este repositório. Nenhum gate é relaxado para obter verde.
- Evidência: `[EV]` exige comando, saída e data; `[NV]` permanece `[NV]` até reexecução; `[INF]` é inferência; `[TRANS]` e `[RELATO]` registram captura ou relato do operador. `[NV]` nunca vira `[EV]` por inferência. Contagens documentais e `Veredito: go` não aprovam R4.

## Governance

A constituição v1.3.0 é autoridade não negociável deste satélite, com a constituição v1.2.0 da mdmv-dark-factory como base. Ordem de autoridade: constituição → `~/development/MDMV/STACK_TECNOLOGICA_MDMV.md` → `spec.md` e `plan.md` → ADRs → `AGENTS.md`. A stack normativa prevalece sobre manuais legados; a exceção de egui depende de ADR e não autoriza substituir a GUI principal.

Emendas exigem PR no satélite, versão SemVer, changelog e revisão de conformidade. Violação de princípio MUST exige ajustar os artefatos, nunca diluir a regra. Commits são convencionais em PT-BR com prefixo do repo, por exemplo `docs(rclone-desktop-integration): ratifica constituição v1.3.0`. Nunca usar `git add -A` ou `git add .` na raiz do HQ. Nenhum agente aprova a própria saída.

Ratificação v1.2.0 em 2026-11-23. A emenda v1.3.0 foi redigida em 2026-11-28 e depende de ratificação humana via PR. Este checkout não tem `.git` próprio; operações de PR e issue são externas ao diretório.

**Version**: 1.3.0 | **Ratified**: 2026-11-23 | **Last Amended**: 2026-11-28
