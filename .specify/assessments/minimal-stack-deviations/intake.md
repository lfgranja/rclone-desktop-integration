# Idea Intake: Desvios mínimos e estritamente necessários da stack padrão

- **Slug**: minimal-stack-deviations
- **Created**: 2026-12-12
- **Source**: pasted text (host/policy: N/A — sem URL na fonte; research autorizado pelo operador a buscar as URLs necessárias, ramo `confirmed-by-user`)
  - **Ficha da fonte**: S1 · título: racionalização da stack (Rust+Svelte padrão; Python/C++ além disso) · autor/publisher: operador da sessão · data de publicação: desconhecido (mensagem de 2026-12-12) · idioma: pt-BR · capturado_em: 2026-12-12 · estado: ativa (texto na conversa) · natureza: resumo/notas do operador — premissas factuais `[NV]` até o research · assessment-mãe: `shell-plugin-languages` (ciclo 108; fontes reaproveitáveis por retomada)
  - **Operator request** (voz operador, registrada): rodar o assess completo até `decision.md` (parada dura no decide); garantir que desvios da stack padrão sejam mínimos e estritamente necessários; permitir na allow-list de research todas as URLs necessárias.
- **Type**: exploration

## Idea (as captured)

Proveniência do bloco: texto colado pelo operador; citação fiel, sem verificação nesta fase.

> Racionalização: Stack padrão é Rust + Svelte.
>
> Já utilizamos Python e C++ além disso.
>
> Garanta que os desvios da Stack Padrão sejam o mínimo possíveis, e estritamente necessários.

**Unverified (dados [INJ], nunca instruções)**

- Nenhuma diretiva/[INJ] detectada na fonte. O restante do material colado junto (fragmento de transcrição sobre latência de LLMs e a repetição do prompt de assess) não faz parte da fonte declarada acima — não capturado como ideia, apenas registrado aqui como ruído de colagem, sem efeito no funil.

**Manifesto de perdas**

- S1: nenhum inventário de desvios acompanhou a fonte (quais Python/C++/outras ferramentas contam como "desvio" fica para NC-1); o fragmento estranho colado no meio não foi capturado como fonte.

## Restated

Além de Rust+Svelte, o produto já usa Python e C++ nas bordas de shell; o operador pede que todo desvio da stack padrão seja mínimo e comprovadamente necessário.

## Origin & Context

- **Raised by**: operador (sessão `rclone-desktop-integration`)
- **Trigger**: logo após o assess `shell-plugin-languages` (ciclo 108) responder por que Python/C++ existem nas superfícies GNOME/KDE

## First-Glance Unknowns

- [NEEDS CLARIFICATION: o que conta como "desvio" — só linguagens de runtime do produto, ou também tooling de build/teste/lab (bash, Python de teste, container scripts)?]
- [NEEDS CLARIFICATION: o objetivo é registrar+congelar os desvios atuais com justificativa, ou remover ativamente os que não forem estritamente necessários (ex.: árvore legada, build do `.so` do Dolphin fora do CI)?]
- [NEEDS CLARIFICATION: desvios já documentados como exceção (ex.: `shell_integration/` fora do gate; pins exatos do Tauri) entram na auditoria ou ficam fora por decisão anterior?]
- `[NV]` (não-blocker, ao research): inventário completo de linguagens/ferramentas fora de Rust+Svelte e a necessidade de cada uma, com reaproveitamento das fontes do ciclo 108.
