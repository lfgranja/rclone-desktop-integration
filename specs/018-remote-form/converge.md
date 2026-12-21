# Converge: 018 remote-form

Append-only. Cada item registra o que mudou em relação ao plano original e por quê.

## 2026-12-21

- Recorte: só o formulário de **criação** de remote; a edição continua no texto livre (o assessment aprovou o recorte).
- `FieldName` é vazio no schema de config: a chave do parâmetro é `Name` (provado ao vivo).
- Tipos de config mapeados: `bool` → Bool, `int`/`integer` → Int, `string` → String, com `Examples` → Enum; todo o resto → Unknown (texto identificado com aviso).
- Segredos: `Sensitive` → input mascarado; o valor nunca vai para log, só para o payload do create.

## 2026-12-21 - entrega

- O PNG do explicador não foi renderizado: o Chrome headless deste ambiente falhou com erro de seccomp/libseccomp (e o `/tmp` estava cheio por artefatos de outras sessões). Ficam versionados o HTML e o recorte real da janela; o PR usa o recorte real como banner. Gatilho: re-renderizar quando o Chrome voltar.
- O formulário tipado cobre o create e o início do wizard OAuth; a edição de remote continua no texto livre (recorte aprovado).

## 2026-12-21 - ACR

- O adapter escolhe o provedor pedido pelo `Name` (não o primeiro da resposta), com teste de regressão.
- A montagem do payload também existe em TS (a UI não importa código Rust); a versão do domínio é a testada. Gatilho: mover a montagem para a ponte quando o create passar a validar o schema no backend.
- `query_provider_options` não tem `_impl` testável nem teste dedicado da ponte (coberto por `check` e e2e). Gatilho: a próxima mudança nos comandos de remotes.
- O validador do schema do provedor é exercitado pelo e2e; spec unitário dedicado fica como `[NV]`.
- Provedor vazio é rejeitado pelo comando; default de opção sensível não cruza mais o IPC.
- Corrida de resposta fora de ordem no store fechada por geração; troca de provedor descarta valores com aviso.
