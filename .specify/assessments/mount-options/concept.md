# Concept: opções de montagem no diálogo

- **Slug**: mount-options
- **Created**: 2026-12-20
- **Recommended option**: A

## Options

### Option A — Diálogo tipado com schema do daemon
Formulário gerado de `options/info blocks=vfs,mount` (cache por sessão), validadores por tipo no domínio, pré/pós-condições, guarda-corpos (`allow-other` só com fuse.conf; `read-only` explicado; cache-mode com limites sugeridos). Sem persistência.
- Prós: usa a superfície oficial e provada, evita lista estática envelhecida, sem novo estado.
- Contras: sem perfil salvo (o usuário reescolhe a cada mount); depende do fork expor `options/info`.

### Option B — A + perfil persistido por remote
A mais salvar o perfil em `Preference` (após fiar o store, ADR 0008).
- Prós: melhor UX. Contras: exige o ciclo do `FileStateStore` (migração, comandos, testes) - outra fatia.

### Option C — Do nothing
- Prós: zero risco. Contras: defaults seguem.

## Recommendation

**A agora**, **B em fatia própria** (ADR 0008). A entrega o valor real (opções corretas) com validação e sem novo estado.

## Out of Scope (for the recommended option)

Perfil persistido, passthrough cru, `daemon*`, `debug_fuse`, read-back do mount vivo, Windows/macOS.

## Assumptions to Validate

- Fork expõe `options/info` (sonda).
- O timeout de 5 s é suficiente para `mount/mount` (ou precisa de tratamento de falso negativo).
