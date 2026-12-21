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
