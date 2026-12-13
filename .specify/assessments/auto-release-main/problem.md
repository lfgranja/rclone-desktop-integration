# Problem Definition: Release sem política de bump — expectativa de automação sem desenho correspondente

- **Slug**: auto-release-main
- **Created**: 2026-12-13
- **Inputs used**: intake.md | research.md | user input

## Problem Statement

O pipeline de release consome a versão já commitada, mas quem decide quando essa versão muda, por quanto e com qual registro não tem política escrita: na prática o bump é um ato manual esparso (3 tags em 2026-12-05..10 contra 61 merges em `main` no regime 2026-12-05..13) e o `release.yml` responde a quase todos os merges com um no-op silencioso. Sem a fronteira explícita entre “merge que deve releasar” e “merge que não deve”, a pergunta sobre automação reabre a cada promoção — e a única inconsistência observada (CHANGELOG ausente em metade dos bumps) passa despercebida.

## Affected Users & Stakeholders

- **Users**: mantenedor/operador do ALVO e SWE — quem decide quando publicar; futuros contribuidores/agentes — herdam a dúvida “deveria estar automático?” sem o desenho registrado.
- **Stakeholders**: SWE — dono do portão Tier-4 (`dev → main` humano) e da emissão formal de release (R7); ecossistema de ferramentas (release-please/cocogitto) — donos dos fluxos que a premissa pressupõe.

## Goals

- Cada merge em `main` ter resposta determinística e escrita: releasa ou não releasa, e por quê.
- Todo bump carregar registro completo (versão sincronizada nos 3 arquivos + entrada de CHANGELOG), sem exceção silenciosa.
- Nenhuma automação nova entrar sem provar, antes, que resolve um custo observado maior que o seu setup.

## Non-Goals

- Publicar release a cada merge literal (incluindo docs/reconciliações).
- Substituir o portão humano de promoção por automação de publicação.
- Trocar o desenho do asset-gate (ciclo 092) ou o build do `.deb`/payload Dolphin.

## Success Metrics

- Política de bump citável em ≤1 artefato (quando bumpar, quanto, com quais arquivos/registro) (baseline hoje: só prosa dispersa em `release-policy.md` + comentários do workflow).
- Zero bump sem entrada de CHANGELOG daqui em diante (baseline: 2 de 4 bumps históricos sem entrada — 0.0.1 e 0.0.4).
- Zero divergência entre os 3 arquivos de versão no head de qualquer promoção (baseline: 0 observadas em 11 commits tocados; 1 drift de lock pré-tag corrigido no mesmo dia).

## "Pronto parece" (comportamento observável)

Diante de um merge candidato em `main`, um leitor responde sem pesquisar: houve mudança releasável (`feat`/`fix`/breaking) desde a última tag? Então o bump e o registro já estão no head a ser mergeado, e o merge humano publica. Não houve? O no-op é o comportamento correto e esperado — não um defeito.

## Cost of Inaction

Baixo em runtime, real em decisão: cada promoção sem bump é um no-op de segundos, mas a ausência de política (i) deixa o CHANGELOG inconsistente como registro de release, (ii) adia payloads já prontos (o `.deb` com plugins Dolphin só existe para usuários quando alguém lembra de bumpar), e (iii) mantém viva uma premissa falsa (“deveria ser automático a cada merge”) que atrai propostas de automação mal dimensionadas.

## Open Questions

- NC-1 herdada do research (destino: decide): “a cada merge” = promoção com mudança releasável desde a última tag, não merge literal.
- NC-2 herdada do research (destino: decide): a promoção humana continua o único portão; versão e notas continuam decididas no head mesclado, não depois dele.
- NC-3 herdada do research (destino: decide): o conjunto sincronizado é `{tauri.conf.json, Cargo.toml do crate Tauri, Cargo.lock}`; cobertura por ferramenta externa só com spike dry-run, se algum dia for adotada.
- Restrições nomeadas: R7 (R4 aprovado antes; SemVer + changelog FR/T/bug + rollback + comunicação); Tier-4 (merge `dev → main` humano; agente não altera workflow/policy); SemVer item 3 (versão lançada nunca se muta).
