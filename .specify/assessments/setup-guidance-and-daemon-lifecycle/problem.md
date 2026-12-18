# Problem Definition: becos sem saída no setup e destino incerto do daemon

- **Slug**: setup-guidance-and-daemon-lifecycle
- **Created**: 2026-12-17
- **Inputs used**: intake.md | research.md | user input (diretivas do operador)

## Problem Statement

Pessoas que usam o rcloneDI ficam sem saída dentro do app quando o ambiente não coopera: sem `systemd --user` elas recebem uma falha nomeada mas não sabem o que fazer em seguida, e o próprio botão que repete a falha continua ofertado; em fluxos OAuth elas veem códigos crus sem orientação e um fluxo interrompido pode deixar sessão presa e remote parcial para trás; e ao fechar o app elas não sabem se o daemon que subiram continuará rodando nem têm escolha sobre isso.

## Affected Users & Stakeholders

- **Users**: pessoa instalando o rcloneDI num ambiente sem user manager (container, WSL, distro sem systemd, sessão mínima) — recebe falha sem próximo passo acionável.
- **Users**: pessoa criando um remote OAuth (fora dos 5 provedores hardcoded ou após erro/abandono) — sem recuperação guiada.
- **Users**: pessoa que mantém o daemon entre aberturas do app — hoje ele morre silenciosamente no fechamento.
- **Stakeholders**: operador/SWE (impôs as diretivas desta avaliação); mantenedores/ACR (contrato de segurança do RC, que equivale a shell); quem revisa a spec 010 (FR-004/SC-002 fixam o comportamento atual e uma mudança exige emenda).

## Goals

- Quando um pré-requisito falta, a pessoa entende a causa e tem um próximo passo acionável dentro do app (com o caminho manual explicitamente nomeado quando é a saída honesta).
- Uma pessoa consegue se recuperar de um fluxo OAuth interrompido sem deixar lixo (sessão OAuth presa, remote parcial, porta ocupada sem explicação).
- Ao fechar, a pessoa decide explicitamente o destino do daemon que o app subiu, com um default seguro e sem prometer persistência que o produto não entrega.
- Nada disso amplia a superfície de segredo nem relaxa os contratos de loopback/credencial.

## Non-Goals

- Habilitar a unit no login (`enable`, linger) ou prometer sobrevivência ao logout.
- Criar spawn alternativo do daemon sem prova no spike-gate.
- Lembrar a escolha numa nova chave de `Preference` ou emendar a constituição neste ciclo.
- Provar login real com provedor OAuth (exige conta/cliente do operador).
- Substituir o caminho manual quando `systemd --user` não existe.
- Re-spike completo do wizard contra o fork pinado (pode virar condição de validação).

## Success Metrics

- **Cobertura de orientação**: todo código de erro OAuth/setup apresentado na UI tem orientação correspondente (o que aconteceu + o que fazer). Baseline: códigos crus, sem orientação por código.
- **Fechamento com daemon iniciado**: o app pergunta; "manter" deixa o daemon adotável na próxima abertura; "parar" encerra. Baseline: para silenciosamente, sem teste do hook.
- **Systemd ausente**: subir daemon não é ofertado como se fosse funcionar (ou é desabilitado com causa visível) e "Parar daemon" não reporta falso sucesso. Baseline: botão ofertado; stop pode devolver `ok:true, not_running`.
- **OAuth interrompido**: timeout/fechamento chama `oauthstop` e não deixa remote parcial. Baseline: cleanup só no cancelamento explícito.
- **Qualidade**: cenários novos cobertos por testes Rust/vitest/e2e; crate Tauri verificado no roteiro; nenhum segredo novo em UI, payload, log, argv ou env.

## Cost of Inaction

- A pessoa continua saindo do app para o terminal exatamente nos casos que a spec 010 queria eliminar, ou fica presa num erro repetido.
- Fluxos OAuth abandonados deixam a sessão do daemon ocupada e remotes parciais, exigindo intervenção manual.
- O daemon que a pessoa esperava manter morre sem aviso a cada fechamento; a diretiva do operador fica não atendida.
- O falso sucesso do "Parar daemon" corrói a confiança no diagnóstico shipped.

## Open Questions

- [NEEDS CLARIFICATION: NC-1 — nível de condução quando `systemd --user` falta: texto enriquecido + comando copiável, ação executável, ou híbrido?]
- [NEEDS CLARIFICATION: NC-2 — semântica da persistência: perguntar sempre (sessão) vs lembrar; manter só após fechar o app vs também após logout?]
- [NEEDS CLARIFICATION: NC-3 — escopo OAuth residual: apenas estados de erro/cleanup/copiar URL, ou também formulários dinâmicos por provedor?]
