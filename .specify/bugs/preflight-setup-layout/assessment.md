# Bug Assessment: Painel de pré-flight espremido na coluna da rail (≤1180px)

- **Slug**: preflight-setup-layout
- **Verdict**: valid · **Severity**: medium
- **Reported**: 2026-12-18 (captura do app instalado, janela 1160×928)
- **Environment**: Linux, Tauri 2 + WebKitGTK, checkout `dev` @ `178027b` + working tree

## Symptom

Captura do operador: o painel "Diagnóstico de primeira execução" aparece com ~174px de largura, encostado à esquerda, texto quebrado palavra por palavra e conteúdo cortado na borda inferior da janela. O restante da janela fica vazio.

## Reproduction

1. `npm --prefix apps/desktop run dev -- --port 4173 --host 127.0.0.1`
2. Abrir `http://127.0.0.1:4173/?mock=1&setup=1` com viewport 1160×928.
3. Medir `main.workspace--setup`: 248px (= `--ds-rail-width`); painel: 174px de largura × 2635px de altura.

A captura pré-fix (`/tmp/opencode/setup-layout.png`) reproduz a do operador. O computado confirma o frame com `grid-template-columns: 248px 912px`.

## Expected vs Actual

- Esperado: coluna única centrada, painel legível (até 46rem).
- Atual: frame em 2 colunas; painel dentro da faixa da rail.

## Preserved behavior

Os testes funcionais da superfície de setup passavam; só o layout degradava. Nenhum conteúdo se perde (o painel inteiro está lá, apenas espremido).

## Root cause

`apps/desktop/src/App.svelte`: `.frame--setup { grid-template-columns: minmax(0,1fr) }` tem a mesma especificidade de `.frame`, mas `@media (max-width: 1180px) { .frame { grid-template-columns: var(--ds-rail-width) minmax(0,1fr) } }` vem depois no CSS e vence por ordem de origem. Acima de 1180px o override funcionava; em 1160px (janela comum) não.

## Proposed Remediation

- Aumentar a especificidade: `.frame.frame--setup`.
- `margin-inline: auto` em `.workspace--setup` para centralizar também no frame `flex-column` em ≤820px.
- Regressão e2e em `first_run_setup.spec.ts` medindo largura > 600px e centralização em 1160/800px.

## Files likely to change

- `apps/desktop/src/App.svelte`
- `apps/desktop/tests/e2e/first_run_setup.spec.ts`

## Risks & Considerations

Mudança só de CSS, restrita a classes usadas no modo setup. A janela Tauri real não foi exercitada nesta sessão; o binário instalado só muda após recompilar/reinstalar.
