# Converge: readme-rewrite (008)

**Data**: 2026-12-14 · append-only

## Convergência FR → evidência

- FR-001…FR-010 implementados em T001 (`README.md` novo, 98 linhas/7.809 B); validação determinística em T002 (`evidence.md` passos 1–8, todos PASS no head da worktree).
- Issues R6 abertas: `008-readme-rewrite-T001`…`T005` → #564–#568 (URLs no corpo do PR).
- Issue pré-existente #135 (T039) permanece como tracking do pedido original; este PR a referencia (não fecha: ela também pedia atualização do `verify.sh`, fora do escopo docs-only daqui).

## Residuais declarados (não bloqueiam validate)

- NC-1: default EN-primary registrado no clarify; se o operador mandar PT-BR-primary, o shape é reaberto (decisão do operador, não defeito desta entrega).
- NC-2: sinal de dano observado segue `[NV]`; nenhuma métrica dependeu dele.
- Fresh-reader walk não executado por agente (exige leitor novo): verificação manual `[NV]` residual — o checklist D1–D11 + cadeia `main.rs` substitui parcialmente; risco aceito e nomeado.
- Divergência WT×HEAD em `AGENTS.md`/`OBJETIVO.md`/`ROADMAP.md` da working tree principal (sessão do ciclo 178, PR #563) intocada por esta sessão; texto usa a união conservadora `[NV]`.
- README segue sem gate de conteúdo dedicado (C4 do research): mitigado por leanness + delegação; criar gate é trabalho futuro nomeado, não desta spec.

## O que NÃO entrou (fronteira)

Nenhum código, installer, tradução PT-BR, mídia visual, wiki/docs-site ou instrução de checksum foi criado ou alterado.
