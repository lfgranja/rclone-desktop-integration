# Source: provider-options

- Sonda ao vivo do fork pinado (`v1.76.0-beta.10544.45a804510`), `rclone rcd --rc-no-auth`, 2026-12-21: `config/providers` com `{"provider":"s3"}` devolve 69 provedores; `s3` tem `Prefix: "s3"` e 78 opções.
- Forma de uma opção (s3): `Name`, `Type` (`string`, `bool`, `int`, `CommaSepList`, `Encoding`, …), `Required`, `Advanced`, `Sensitive`, `DefaultStr`, `Help`, e `Examples` como lista de `{Value, Help}` quando o daemon anuncia valores.
- `FieldName` é vazio no schema de `config/providers` (o nome da opção é a chave do parâmetro em `config/create`).
- `apps/desktop/src/lib/components/RemoteManager.svelte` (hoje): criação por texto livre `chave=valor` por linha, sem tipagem, sem máscara de segredo e sem exemplos.
