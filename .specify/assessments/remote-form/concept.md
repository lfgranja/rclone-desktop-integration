# Concept: remote-form

- **Slug**: remote-form
- **Created**: 2026-12-21
- **Recommended option**: A

## Options

### Option A - Formulário tipado por provedor no create (recomendada)
Ao escolher o provider, buscar `config/providers` e renderizar as opções: bool → select sim/não, enum por `Examples` → select, segredo → input mascarado, número → input numérico, obrigatório marcado, avançadas sob demanda, resto → texto identificado. O payload continua `Record<string,string>` para `config/create`.
- Prós: usa o schema existente, não muda a API, cobre o setup inteiro, reaproveita o padrão tipado do 014.
- Contras: provedores com muitas opções exigem "avançadas" e busca; o schema é estático (sem condicionais).

### Option B - Manter o texto livre + sugestões
Autocompletar os nomes das opções, mantendo o parse `chave=valor`.
- Prós: menor. Contras: não resolve tipagem, obrigatórios nem segredo mascarado; é só um paliativo.

### Option C - Do nothing
- Prós: zero risco. Contras: a dor #10 segue.

## Recommendation

**A**, com o mesmo recorte do 014: só o que o daemon anuncia, degradação honesta e nenhum campo inventado.

## Out of Scope (for the recommended option)

Edição de remote existente (o update hoje é texto livre e fica como está), validação de valor além do tipo, condicionais do schema.

## Assumptions to Validate

- O OAuth wizard continua funcionando com o formulário tipado (campos obrigatórios do provedor antes do wizard).
- O payload tipado não quebra `config/create`.
