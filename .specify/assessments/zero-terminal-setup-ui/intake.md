# Idea Intake: ZERO terminal na instalação/configuração do rcloneDI

- **Slug**: zero-terminal-setup-ui
- **Created**: 2026-12-15
- **Source**: texto colado pelo operador nesta sessão + retomada do disco (2026-12-15)
- **Type**: new-capability

## Degradação declarada (arquivo remetido ausente + retomada — fallback §1 do prompt do ciclo)

- `PROMPT_INTAKE.md` e `PROMPT_ORQUESTRACAO_80_20.md` (v5) estão **ausentes neste repo** (como no ciclo anterior `first-run-setup-ui`); aplicado o fallback mínimo do prompt do ciclo + templates locais `.omp/commands/speckit.assess.*`. Ficou de fora o mesmo detalhe declarado no ciclo anterior (ramos/escadas do intake; hierarquia/proibições/spawn da v5 além dos resumos do prompt do ciclo).
- **Retomada**: na abertura deste ciclo, `sources/` já continha 6 arquivos de research de sessão anterior (2026-12-15/16, com âncoras ao head `753a3d3` da época) e nenhum artefato canônico — inclusive este `intake.md` estava ausente, embora as fontes o citem (linhas 41–43) com três NCs. Este arquivo **reconstitui** o intake a partir da fonte atual do operador + das definições de NC já gravadas nas fontes; nenhuma fonte foi re-executada nem re-coletada nesta retomada.
- Path-safety: `.specify/` e `.specify/assessments/` são diretórios reais (não symlinks), verificados antes de escrever.

## Três vozes

### Voz `operador`

- Exige decisão ao fim do ciclo: `needs-clarification` **não** é desfecho aceitável; rodar quantas etapas/pesquisas/rodadas forem necessárias até um `go` (integral, pleno, parcial, estreito ou condicional), um `DEFER` com gatilho definido, ou um `kill`, com motivos explícitos.
- Declara a imposição ("um 'go' de imposição meu mesmo (SWE)"): o objetivo do ciclo é identificar as melhores formas de implementar **zero necessidade de terminal/CLI para o usuário do rcloneDI** — incluindo, portanto, instalar o binário (responde à antiga NC-1 como escopo: instalação dentro do escopo zero-terminal).
- Autoriza todas as URLs necessárias na allowlist do research (`confirmed-by-operator`), mantidas as recusas de scheme/host das proibições do ciclo.

### Voz `fonte`

> ZERO terminal na instalação / configuração do rcloneDI.
> Tudo feito pela GUI, de preferência auxiliando a preencher.

### Voz `captura`

## Restated

É exigido que instalar e configurar o rcloneDI — incluindo instalar/localizar o binário do rclone, subir o daemon RC autenticado e gravar a credencial, e configurar remotes com preenchimento assistido a partir do que o usuário já tem — aconteça inteiramente pela GUI, sem que o usuário precise de terminal ou CLI em nenhuma etapa.

## Origin & Context

- **Raised by**: operador/SWE (imposição declarada nesta sessão)
- **Trigger**: após a promoção `v0.0.10-alpha` (ciclo 195), releitura da fricção de setup manual que motivou o assess anterior — o diagnóstico pré-flight shipped (spec 009) reduziu a adivinhação, mas continuou exigindo terminal para corrigir cada item.
- **Capturado em**: 2026-12-15 (sessão corrente, retomada do disco)

## First-Glance Unknowns

- [NEEDS CLARIFICATION: NC-1 — "zero terminal" inclui instalar o binário do rclone (elevação via GUI, download ou binário embutido no pacote), ou apenas a configuração pós-instalação do rcloneDI? Destino único: research.md/eixo `restricoes-locais`. (A voz `operador` desta retomada declara escopo incluindo a instalação; as restrições de cada caminho continuam questão de evidência.)]
- [NEEDS CLARIFICATION: NC-2 — o app pode gerar a credencial RC e supervisionar o `rcd`, ou o daemon continua externo? Destino único: research.md/eixo `premortem`.]
- [NEEDS CLARIFICATION: NC-3 — escopo aceitável do auto-preenchimento: só nomes de remotes via RC (já sancionado), ou também parâmetros/valores da configuração existente, vedados pela constituição VII como nela escritos? Destino único: research.md/eixo `restricoes-locais`.]
