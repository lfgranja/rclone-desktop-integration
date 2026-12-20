# Concept: formulário dinâmico de remoto

- **Slug**: remote-form
- **Created**: 2026-12-20
- **Recommended option**: C

## Options

### Option A — Substituir o editor por formulário dinâmico
Provider dropdown → campos tipados → avançados, com "parâmetros brutos" como escape.
- Prós: ganho máximo. Contras: edição hoje não tem read-back seguro (defer); risco de perder o fallback.

### Option B — Dois modos (bruto padrão + aba "Assistido")
- Prós: baixo risco. Contras: duplica estado e não resolve a dor sozinho.

### Option C — Formulário só no criar; editar continua bruto (recomendada)
Criação guiada pelo schema (provider da lista normalizado, campos por `Type`, avançados colapsados, `Sensitive`/`IsPassword` mascarados e nunca preenchidos, validação no cliente), editor bruto mantido para edição/fallback, OAuth pelo wizard atual.
- Prós: evita o problema de segredo armazenado, cobre a primeira conta, mantém o fallback.
- Contras: edição segue crua.

### Option D — Wizard dirigido por perguntas
`config/create` nonInteractive com `continue/state/result` genéricos.
- Prós: OAuth arbitrário. Contras: custo alto (generalizar `wizard_answer` e o loop).

### Option E — Stepper provider-first (A+D em fases)
Melhor cobertura; defer até sondar o fork.

## Recommendation

**C agora**, **E em fases** depois (D como fatia própria). A é killar o fallback; B não paga o custo.

## Out of Scope (for the recommended option)

Edição com read-back, wizard OAuth generalizado, cache persistente do schema, Windows/macOS.

## Assumptions to Validate

- O fork expõe `config/providers`.
- O create comum não é usado para OAuth.
- O formulário comporta 52 campos do drive com colapso.
