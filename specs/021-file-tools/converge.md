# Converge: 021 file-tools

Append-only. Cada item registra o que mudou em relação ao plano original e por quê.

## 2026-12-22

- `copyurl` e `cleanup` ficam fora desta fatia (o assessment os separou pelo risco: sobrescreve destino / apaga lixeira). Gatilho nomeado: quando a UI de download por URL e a confirmação destrutiva do cleanup existirem.
- A revogação usa o endpoint existente com `unlink: true`; a expiração continua sem promessa (prova registrada exigida pelo 006).
- `operations/check` neste build não devolve `match`: o modelo não tem esse campo.

## 2026-12-22 - ACR

- Revogação corrigida: `fs` é o root do remote (`demo:`); o caminho viaja só em `remote`, nunca duplicado.
- O painel de ferramentas carrega o `fsinfo` do remote: o tipo de hash vem das hashes anunciadas e "Revogar link" exige `PublicLink` (fail-open quando desconhecido).
- O relatório de check exibe os nomes divergentes/faltantes/erros, não só as contagens.
- Falha de ferramenta limpa o resultado apresentado; revogação bem-sucedida mostra um aviso curto.
- `operations/size` exige `count`/`bytes`: campo ausente é indisponível, nunca zero inventado.
- Testes de domínio do relatório e das linhas de hash adicionados; validador unitário do cliente e teste de componente do painel seguem como `[NV]`.

- 021-B fechado: teste de componente do painel de ferramentas (relatório com listas nomeadas, hashes, medida, armar a revogação e erro honesto) em `remote_manager.spec.ts`.
