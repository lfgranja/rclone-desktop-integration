# Concept: capability-discovery

- **Slug**: capability-discovery
- **Created**: 2026-12-21
- **Recommended option**: A

## Options

### Option A - Mapa de capacidades da sessão (métodos + fsinfo) consumido pela UI
Uma consulta única no início da sessão (e sob demanda por remote) monta `{methods: Set<string>, perRemote: Map<remote, FsInfo>}`; os painéis consultam helpers puros (`supports('core/transferred')`, `hasFeature(remote, 'Move')`) para esconder/desabilitar com motivo.
- Prós: reutilizável pelas features recentes (015/016/018), sem estado persistido, degradação simples (mapa vazio = comportamento atual).
- Contras: precisa de refetch quando o daemon muda de estado; mais uma consulta por sessão.

### Option B - Só fsinfo por remote
- Prós: menor. Contras: não cobre métodos RC ausentes (o caso mais comum em daemon antigo).

### Option C - Do nothing
- Prós: zero risco. Contras: cada feature continua inventando sua degradação.

## Recommendation

**A**, com a regra de que descoberta indisponível = mapa vazio = comportamento atual (nunca esconder por ignorância).

## Out of Scope (for the recommended option)

As operações do #7; persistência; mudança no daemon.

## Assumptions to Validate

- `rc/list` e `operations/fsinfo` são baratos o suficiente para uma consulta por sessão.
- O mapa por remote usa o nome do remote como prefixo do fs (mesma regra do 015).
