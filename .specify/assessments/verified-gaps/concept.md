# Concept: verified-gaps

- **Slug**: verified-gaps
- **Created**: 2026-12-22
- **Recommended option**: A

## Options

### Option A - Lote barato agora + bloqueados mantidos (recomendada)
Um spec pequeno para: 4 testes S (018-A, 021-A, 022-A, 022-B), `webServer.timeout` do Playwright e correção do registro/mídia do Dolphin (lista já provada). Deixa Android (C3), temas do Dolphin (sem empacotamento) e o e2e-preview (muda o gate) documentados com gatilho.
- Prós: fecha o 80/20 real com risco baixo, corrige registro falso, não inventa trabalho.
- Contras: não mexe no Android.

### Option B - Tentar o Android agora
- Prós: fecharia o M4. Contras: o bloqueio é trabalho Go no fork, fora deste repositório; o gatilho C3 não está satisfeito - inelegível agora.

### Option C - Só documentar
- Prós: zero risco. Contras: os 4 testes baratos continuam faltando e o registro do Dolphin continua errado.

## Recommendation

**A**. B fica `defer` com gatilho (C3); o painel de ferramentas (021-B, M) fica para o ciclo seguinte; o e2e-preview só via SDD.

## Out of Scope (for the recommended option)

Android, temas do Dolphin, mudança do gate e2e.

## Assumptions to Validate

- Os 4 testes S cabem num PR com ACR.
- Subir o timeout não mascara um hang real além do razoável (120 s).
