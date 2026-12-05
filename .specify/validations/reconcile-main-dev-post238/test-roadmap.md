# Roteiro — reconcile main->dev pós PR #238

## Objetivo
Restaurar ancestralidade (`main` ancestral de `dev`) após merge humano da PR #238 (dev->main), que criou commit de merge em `main`.

## Passos
1. Confirmar `origin/main` contém merge de #238 (`e3fead3`).
2. Mesclar `origin/main` em branch baseada em `origin/dev` (fast-forward esperado).
3. Abrir PR para `dev`; confirmar CI GREEN; ACR; mesclar.

## [NV]
- Nenhum comportamento de produto alterado.
