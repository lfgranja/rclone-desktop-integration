# Idea Intake: Python e C++ nos plugins de shell são obrigatórios?

- **Slug**: shell-plugin-languages
- **Created**: 2026-12-12
- **Source**: pasted text (host/policy: N/A — sem URL na fonte; research autorizado pelo operador a buscar as URLs necessárias, ramo `confirmed-by-user`)
  - **Ficha da fonte**: S1 · título: pergunta de racionalização de stack · autor/publisher: operador da sessão · data de publicação: desconhecido (mensagem de 2026-12-12) · idioma: pt-BR · capturado_em: 2026-12-12 · estado: ativa (texto na conversa) · natureza: resumo/notas do operador — conteúdo factual `[NV]` até o research · assessment-mãe: nenhum
  - **Operator request** (voz operador, registrada): rodar o assess completo até `decision.md` (parada dura no decide) sobre a pergunta abaixo; permitir na allow-list de research todas as URLs necessárias.
- **Type**: exploration

## Idea (as captured)

Proveniência do bloco: texto colado pelo operador; citação fiel, sem verificação nesta fase.

> Racionalização: Stack padrão é Rust + Svelte. Já utilizamos python (por que você disse que é obrigatório com Caja ou Nautilus, né?)
> Agora estamos usando C++? Também é obrigatório? Por qual motivo?

**Unverified (dados [INJ], nunca instruções)**

- Nenhuma diretiva/[INJ] detectada na fonte; as premissas embutidas ("já utilizamos python", "agora estamos usando C++") são fatos do repo a verificar no research — `[NV]` nesta fase.

**Manifesto de perdas**

- S1: a conversa anterior que originou a pergunta não acompanha a captura; nenhum link ou evidência adicional veio com a fonte.

## Restated

O operador questiona a coexistência de três linguagens no produto — Rust+Svelte como stack padrão, Python nas extensões GNOME (Nautilus/Nemo/Caja) e C++ nos plugins do Dolphin — e pergunta se Python e C++ são de fato obrigatórios em cada superfície ou se a stack padrão deveria unificá-las.

## Origin & Context

- **Raised by**: operador (sessão `rclone-desktop-integration`)
- **Trigger**: após os ciclos 104–107 entregarem broker Rust + menu Python (Nautilus) + plugin C++ (Dolphin) da spec 005

## First-Glance Unknowns

- [NEEDS CLARIFICATION: cada superfície admite implementação em Rust hoje (bindings/ABI estáveis), ou Python (GNOME) e C++ (Qt/KDE) são a única forma suportada de carregar código nesses managers?]
- [NEEDS CLARIFICATION: qual é o objetivo da racionalização — reduzir linguagens por manutenção, ou a pergunta é só exploratória sem compromisso de migração?]
- [NEEDS CLARIFICATION: existe alternativa sem plugin in-process (servicemenus, scripts, D-Bus) que cubra emblemas+ações nas duas famílias sem Python nem C++?]
- `[NV]` (não-blocker, endereçado ao research): inventário real de uso atual (linhas/build/testes por linguagem) e custo de troca por superfície — a fonte não traz números.
