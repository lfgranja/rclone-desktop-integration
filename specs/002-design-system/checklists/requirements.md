# Requirements Quality Checklist: VFS Observatory — design system e app shell

**Purpose**: Revisão de qualidade dos requisitos em `spec.md` e `clarify.md` antes do planejamento/implementação.

**Created**: 2026-12-01

**Feature**: [spec.md](../spec.md)

**Note**: Gerado a partir do template `.specify/templates/checklist-template.md` após `specify` e `clarify`. A revisão cobre qualidade dos requisitos, não implementação.

**Review Ownership**: Artefato de revisão de qualidade de requisitos. `[x]` significa critério revisado e satisfeito; não significa que a implementação foi concluída.

**Marker Semantics**: `[x]` = critério de qualidade revisado e satisfeito; `[ ]` = ainda exige esclarecimento/correção. Nenhum item marcado afirma que teste, captura ou código de implementação foram executados nesta wave.

## Escopo e Histórias de Usuário

- [x] CHK001 Há exatamente três histórias priorizadas (P1 shell/tema, P2 estado canônico, P3 guia vivo), cada uma com justificativa de prioridade.
- [x] CHK002 Cada história declara teste independente e entrega valor sem exigir implementação das demais.
- [x] CHK003 Cada história contém ao menos um cenário Given/When/Then com resultado observável.
- [x] CHK004 O escopo e o não-escopo são distinguíveis: sem novas dependências, Tailwind, backend/RC ou novos estados.
- [x] CHK005 A spec não depende de nomes de classes/tokens internos para descrever comportamento de produto; os detalhes ficam em `plan.md`/`DESIGN.md`.

## Requisitos Funcionais

- [x] CHK006 Os FRs são numerados de FR-001 a FR-016, sem lacunas, com MUST/MUST NOT consistente.
- [x] CHK007 Cada FR é testável e descreve comportamento observável, não intenção vaga.
- [x] CHK008 FR-001..FR-004 cobrem tokens, marca, base e componentes sem prescrever uma nova identidade visual.
- [x] CHK009 FR-005, FR-011 e FR-012 cobrem shell, semântica, foco e alvos de 44 px de forma verificável.
- [x] CHK010 FR-006 e FR-015 delimitam a única persistência (tema local) e proíbem duplicação de estado operacional.
- [x] CHK011 FR-007/FR-008/FR-009/FR-010 cobrem linhas, percentual, stale, espectro, filtros e remotes.
- [x] CHK012 FR-013 e FR-016 cobrem movimento reduzido e contraste AA sem depender de inspeção visual como única prova.
- [x] CHK013 FR-014 exige um guia vivo que reutiliza componentes/tokens reais, evitando uma segunda paleta.
- [x] CHK014 Os dez estados canônicos são nomeados de forma consistente com o modelo existente e sem adicionar novos estados.

## Critérios de Sucesso

- [x] CHK015 Há oito critérios de sucesso, cada um com medida, contexto e resultado esperado.
- [x] CHK016 SC-001 mede a cobertura de tokens; SC-003 mede 10/10 estados; SC-006 mede a paridade do guia.
- [x] CHK017 SC-002 mede larguras 1440/1180/820/320 e ausência de overflow em 320 px.
- [x] CHK018 SC-004 mede nomes acessíveis, foco e alvos; SC-005 mede contraste AA e redundância de sinal.
- [x] CHK019 SC-007 mede redução de movimento; SC-008 mede regressão da suíte e ausência de dependências novas.
- [x] CHK020 Os SCs não citam ferramentas específicas como prova única e são compatíveis com Vitest/Playwright já existentes.

## Casos de Borda e Evidência

- [x] CHK021 Lista vazia, filtro sem resultado, stale, percentual inválido, path longo, storage indisponível e RC indisponível têm comportamento definido.
- [x] CHK022 O comportamento em tema claro e a regra do laranja sobre fundo claro estão explícitos.
- [x] CHK023 A ausência de capturas/contraste medido é declarada como pendência `[NV]`, não como conformidade presumida.
- [x] CHK024 A disponibilidade de fontes e o fallback do sistema estão declarados como premissa, não como fato observado.

## Consistência e Governança

- [x] CHK025 `decision.md` contém `Veredito: go` e `clarify.md` tem exatamente três decisões resolvidas (R3), sem perguntas abertas.
- [x] CHK026 O plano registra a divergência Tailwind como risco pré-existente, sem introduzir dependência nem relaxar a constituição.

## SDD Phase Presence & Quality Gates

- [x] CHK027 Os artefatos de fase estão presentes: assessments com decisão `go`, `spec.md`, `clarify.md`, `plan.md`, este checklist, `tasks.md`, `analyze.md` e `converge.md`.
- [x] CHK028 O TDD é exigido nas tarefas: cada história começa com tarefa `EXPECT RED`; o verde só pode ser reivindicado com execução observada. Nenhuma evidência red/green é afirmada nesta wave documental.

## Notes

- Itens marcados `[x]` refletem revisão de requisitos, não execução de testes, gates ou capturas.
- Capturas visuais, contraste em webview e fontes reais permanecem pendências de verificação (`[NV]`).
- A divergência Tailwind frente à stack/ADR 0001 é dívida pré-existente registrada em `analyze.md` (F004) e no plano (R-01).
