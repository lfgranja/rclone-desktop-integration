# Concept: file-tools

- **Slug**: file-tools
- **Created**: 2026-12-22
- **Recommended option**: A

## Options

### Option A - Ferramentas read-only + revogar link (recomendada)
Painel com três relatórios read-only por remote (verificar origem×destino, hashear, medir) e a ação de revogar o link público criado pelo broker. Cada um consulta o fsinfo (hashes, `PublicLink`) e usa o plumbing existente.
- Prós: valor imediato sem risco destrutivo; o daemon já faz o trabalho; usa o mapa de capacidades.
- Contras: três comandos Tauri novos; relatórios podem ser longos.

### Option B - A + copyurl + cleanup
- Prós: cobre toda a fila #8. Contras: copyurl sobrescreve destino e cleanup apaga lixeira/versões; exigem confirmações e revisão próprias - melhor numa fatia própria.

### Option C - Do nothing
- Prós: zero risco. Contras: dor #5 segue e o link fica irrevogável no app.

## Recommendation

**A** agora; **B** depois com gatilho nomeado ("quando a UI de download por URL e a confirmação destrutiva do cleanup existirem").

## Out of Scope (for the recommended option)

copyurl, cleanup, expiração de link sem prova, motor de sync.

## Assumptions to Validate

- O relatório de check cabe no painel ou vira lista truncada com contagem completa.
- O broker expõe o `unlink` sem guardar credencial.
