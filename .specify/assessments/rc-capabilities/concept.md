# Concept: descoberta de capacidades

- **Slug**: rc-capabilities
- **Created**: 2026-12-20
- **Recommended option**: B

## Options

### Option A — Só `rc/list` + tabela de métodos
Matriz de capacidades no domínio, avaliada só pelo registro de métodos do daemon.
- Prós: 1 request, sem custo por backend, elimina "método não encontrado". Contras: não sabe de features por backend.

### Option B — Duas camadas `rc/list` × `fsinfo` (recomendada)
A mais `fsinfo` por fs com resultado tri-estado (`Supported | Unsupported | Unknown`), motivo por capacidade, cache de sessão (daemon) e TTL 300 s (fs).
- Prós: responde "o daemon expõe" e "o backend suporta" sem mentir; base para esconder/desabilitar com motivo.
- Contras: custo de `fsinfo` por fs; exige corrigir o casing.

### Option C — Lazy por superfície de UI
- Prós: zero custo inicial. Contras: viola "nunca sondar no caminho do menu" sem prefetch.

### Option D — Matriz estática por versão (`core/version`)
- Prós: barato. Contras: manutenção da tabela e mente por backend/feature.

### Option E — Reativa por erro (404 → ausente)
- Prós: zero custo. Contras: o primeiro clique falha (estado atual).

## Recommendation

**B**, entregue como **A** primeiro (o `rc/list` é barato e definitivo), com **D** como fallback quando a sonda falhar. **E** não substitui A.

## Out of Scope (for the recommended option)

Habilitar métodos perigosos pela presença, persistir capacidades entre sessões.

## Assumptions to Validate

- O fork responde `rc/list` e `fsinfo` (sonda).
- O casing real é `Features` (corrigir o parser e capturar fixture).
- A matriz cobre as ações do menu/broker.
