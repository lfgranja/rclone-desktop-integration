# Clarificações: Integração desktop multiplataforma para rclone com overlays e painel de status

**Branch**: `001-rclone-desktop-integration` | **Data**: 2026-11-28 | **Spec/Assessment**: [spec.md](spec.md) · [decision.md](../../.specify/assessments/rclone-desktop-integration/decision.md)

**Input**: Perguntas, ambiguidades e pontos de decisão identificados em `spec.md`, `problem.md`, `concept.md` e nas ADRs 0001–0003.

## Objetivo

Registrar decisões de esclarecimento para reduzir ambiguidade antes de planejar/implementar, preservando contexto e impacto. Uma pergunta por clarificação, conforme a portaria R3 (máximo de três).

## Questões e Decisões

### CL001 — Contrato de estado da origem ainda pendente do mantenedor

- **Questão**: Qual contrato de status usar — o do fork (`paths`/`statuses` com `local`, `upload` e `bytes`) ou a proposta upstream com `status`/`percentage` e `vfs/dir-status` — se a resposta do mantenedor na issue #8779 ainda não chegou?
- **Contexto**: O veredito `go` registra a pendência como risco carregado; `concept.md`, `research.md` e ADR 0003 apontam que esperar a resposta paralisaria a especificação. O spike autorizado já isolou o consumidor de status.
- **Opções consideradas**: (A) aguardar a decisão upstream antes de especificar; (B) adotar apenas o contrato do fork e migrar depois; (C) definir um modelo de estado estável no domínio e implementar um adaptador trocável por contrato, selecionável por configuração.
- **Decisão**: Opção C. O modelo canônico de estado é estável e independente da origem; existem dois adaptadores de contrato — um para o formato do fork e outro para a proposta upstream — selecionados por configuração externa à apresentação. A pendência do mantenedor é acompanhada como risco, não como bloqueio; nenhuma mudança de contrato chega ao painel, aos overlays ou ao provedor de documentos.
- **Racional**: preserva o investimento no spike, mantém a GUI desacoplada da incógnita upstream e permite absorver a decisão futura sem reescrita (princípio VI da constituição e ADR 0001/0003).
- **Impacto**: `spec.md` passa a exigir explicitamente conversão para o modelo canônico (FR-002, FR-008, FR-009), degradação segura (FR-019) e o edge case "mudança de contrato"; o critério SC-004 mede 20/20 casos nos dois contratos. Nenhuma pré-condição de início é introduzida.
- **Status**: resolvido

### CL002 — Persistência local versus Postgres

- **Questão**: O cliente deve manter um banco local para remotes, cache e uploads, ou adotar Postgres, dado que a stack MDMV define "Postgres for everything"?
- **Contexto**: A ADR 0002 delimita que este satélite é cliente, sem componente servidor; o estado operacional já pertence ao rclone, e a stack exige ADR de projeto para reintroduzir SQLite ou decidir operação offline.
- **Opções consideradas**: (A) Postgres local/embarcado em cada dispositivo; (B) SQLite local por conveniência; (C) manter o estado operacional no rclone, persistir apenas preferências locais em arquivo com permissão restrita e reservar Postgres para eventual componente servidor.
- **Decisão**: Opção C. `StateStore` guarda somente preferências da GUI e configuração de conexão, com escrita atômica e permissão equivalente a `0o600`; remotes, cache e uploads são lidos do rclone via portas, sem duplicação. Postgres com `sqlx` e sem ORM fica canônico apenas se surgir serviço MDMV, com nova ADR; Zitadel/IdP não entra neste cliente.
- **Racional**: evita duplicar a fonte da verdade, remove infraestrutura de banco do dispositivo do usuário e respeita YAGNI/KISS sem revogar a norma da stack.
- **Impacto**: `spec.md` registra FR-013 (preferências atômicas e restritas, sem duplicação do estado operacional) e FR-011/FR-012 (RC em loopback, autenticado, sem segredos), além da assumption correspondente. Nenhuma tabela, migração ou serviço é incluído no planejamento desta feature.
- **Status**: resolvido

### CL003 — Escopo do Android e forma de integração

- **Questão**: Android entra nesta entrega e, se entrar, como os arquivos do rclone aparecem no sistema — por mount nativo ou por integração de documentos?
- **Contexto**: `problem.md`, `concept.md` e a ADR 0003 indicam que overlays de desktop não se aplicam ao Android e que a documentação canônica aponta o provedor de documentos do sistema como a integração real; o veredito `go` carregava a dúvida de escopo como pergunta de clarify.
- **Opções consideradas**: (A) adiar Android para wave posterior; (B) adaptar um overlay de desktop ao Android; (C) incluir Android como story P4 usando o provedor de documentos do sistema, sem mount nativo e sem elevação de privilégio.
- **Decisão**: Opção C. Android faz parte do escopo com a story P4, baseada em `DocumentsProvider` (SAF) para navegar, abrir e mostrar estado de cache/upload. Não há mount nativo, root, overlay de desktop no Android nem exigência de notarização para a validação do fluxo. Se nenhum provedor compatível estiver disponível, a funcionalidade de documentos é declarada indisponível e as demais seguem operacionais.
- **Racional**: cobre a quarta plataforma sem forçar uma API inadequada; mantém o mesmo modelo de estado compartilhado e reduz o risco de background/mount no Android.
- **Impacto**: `spec.md` inclui a User Story 4 com teste independente, os FR-020 e FR-021, os edge cases "Android sem provedor de documentos" e o critério SC-002 com 4/4 plataformas. O planejamento deve prever um spike de validação da representação de estado no provedor antes da implementação completa; a falta do provedor é degradação explícita, não falha silenciosa.
- **Status**: resolvido

## Resumo de Atualizações nos Artefatos

| Artefato | Seção/Item | Atualização aplicada | Referência |
|----------|------------|----------------------|------------|
| spec.md | User Story 1, Requirements (FR-002, FR-008, FR-009), Edge Cases, SC-004 | Modelo canônico de estado com dois contratos de origem convertidos por adaptador | CL001 |
| spec.md | Requirements (FR-011, FR-012, FR-013), Assumptions | RC em loopback/autenticado; preferências locais restritas; Postgres somente em servidor | CL002 |
| spec.md | User Story 4, Requirements (FR-020, FR-021), Edge Cases, SC-002 | Android incluído via provedor de documentos do sistema, sem mount nativo | CL003 |
| checklists/requirements.md | Categorias Arquitetura e Segurança | Itens de qualidade de requisitos alinhados às três decisões acima | CL001, CL002, CL003 |

## Pendências Remanescentes

- Nenhuma. As três perguntas foram respondidas e registradas; os itens que dependem de fontes externas continuam como risco monitorado, não como ambiguidade aberta:
  - Contrato final do mantenedor na issue #8779 (`[NV]`): risco carregado, absorvido por CL001.
  - Matriz exata de versões do rclone e distribuições Linux: definida no planejamento, sem impacto na especificação do comportamento observável.

## Notas

- Uma pergunta por clarificação, três no total, em conformidade com a portaria R3 da constituição (v1.2.0).
- Nenhum marcador de pergunta em aberto permanece neste artefato, em `spec.md` ou no checklist de qualidade.
- Evidências locais: ADRs 0001–0003, constituição v1.2.0, `STACK_TECNOLOGICA_MDMV.md` e artefatos de assess de 2026-11-28; itens de fontes externas não reverificadas nesta wave são marcados como `[NV]`.
