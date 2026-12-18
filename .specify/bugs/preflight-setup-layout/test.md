# Bug Verification: Painel de pré-flight espremido na coluna da rail

- **Slug**: preflight-setup-layout
- **Tested**: 2026-12-18
- **Assessment**: ./assessment.md
- **Fix**: ./fix.md
- **Result**: verified

## Summary

O sintoma não reproduz mais: em 1160 e 800px o workspace de setup mede 736px e fica centralizado (antes, em 1160px: 248px, na faixa da rail). Nenhuma regressão encontrada nas suítes.

## Checks Performed

| Check | Command / Action | Result | Notes |
|---|---|---|---|
| Reprodução (pré-fix) | mock `?mock=1&setup=1` @1160×928, medição | fail (esperado) | workspace 248px; painel 174×2635px |
| Reprodução (pós-fix) | mesma medição @1300/1160/800 | pass | workspace 736px, centralizado nas três larguras |
| Testes novos/atualizados | `npm --prefix apps/desktop run test:e2e -- tests/e2e/first_run_setup.spec.ts` | pass | 4/4, incluindo a regressão nova |
| Regressão | `npm --prefix apps/desktop run test:e2e` | pass | 66/66 no `verify.sh`, incluindo a regressão nova |
| Unitários | `npm --prefix apps/desktop run test:unit` | pass | 226/226 |
| Lint / type-check | `npm --prefix apps/desktop run check` | pass | 0 erros, 0 avisos |

## Output Excerpts

```text
# antes
1160 {"main":{"x":0,"w":248},"panel":{"x":37,"w":174,"h":2635}}
# depois
1300 {"main":{"x":282,"w":736},"panel":{"x":324,"w":653}}
1160 {"main":{"x":212,"w":736},"panel":{"x":249,"w":662}}
800  {"main":{"x":32, "w":736},"panel":{"x":48, "w":704}}

# e2e
✓ keeps the diagnostics panel out of the rail track and centered (2.0s)
4 passed (46.7s)
```

## Residual Risks

- A janela Tauri real (WebKitGTK) não foi exercitada; a reprodução e a prova foram em modo mock no Chromium, mesmo viewport. O defeito é de cascata CSS padrão, mas o runtime do WebView não foi observado.
- O binário instalado no computador continua com o layout antigo até recompilar/reinstalar.
- O teste cobre 1160 e 800px; larguras intermediárias (ex.: 1000px) foram cobertas por medição, não por asserção.

## Recommendation

Fechar o bug — verificado no modo mock com regressão e suítes verdes; o que resta é recompilar/reinstalar o app para o binário receber o fix.
