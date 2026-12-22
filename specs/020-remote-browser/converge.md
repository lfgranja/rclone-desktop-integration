# Converge: 020 remote-browser

Append-only. Cada item registra o que mudou em relação ao plano original e por quê.

## 2026-12-21

- O painel do navegador cobre um remote por vez (o selecionado no `RemoteManager`) com listagem, criar pasta, apagar e copiar; mover entra na mesma operação de destino da cópia quando o backend anunciar `Move`.
- A cópia é `sync/copy` com `_async: true`: o app não mantém job próprio; o painel de transferências existente lê `core/stats`.
- Ações destrutivas usam confirmação em dois passos no próprio botão (mesmo padrão do 016), sem modal novo.

## 2026-12-21 - ACR

- Diretórios sintéticos com `Size: -1` passam a ser aceitos (tamanho normalizado para 0); antes eram descartados e a navegação em backends não-locais era impossível.
- O proptest do guard achou um contraexemplo real (`"¡\\u{b}/"`): segmentos agora são trimados, então a normalização é idempotente de verdade.
- Dois passos só para destrutivas (mover/apagar); criar pasta e copiar executam no primeiro clique. A chave de armar inclui o remote e é limpa ao fechar o navegador ou navegar.
- Copiar aparece só para diretórios e mover só para arquivos (os endpoints são específicos); criar pasta é gateado por `CanHaveEmptyDirectories`.
- `operations/stat` existe na porta e no adapter (com contrato), mas não há comando Tauri nem consumidor de UI: corte registrado; `validate.md` e `release.md` corrigidos.
- `RemoteOperation::enabled_by` ainda não é a fonte da UI (o painel consulta `browserSupports` com os nomes do fsinfo); ganhou testes unitários no domínio e fica como decisão de referência.

- Correção do registro anterior: a chave armada é limpa ao ABRIR o navegador e ao NAVEGAR; ao fechar, a lista desmonta e não há alvo clicável. O painel compara pela chave com o remote (helper `isArmed`).
