# ADR 0009 - Perfil de mounts como arquivo de intenção próprio

## Contexto

O app não persiste mounts: quem monta um remote perde o mount ao reiniciar o app ou o daemon, e a saída documentada é editar a unit systemd à mão (dor #8 da varredura). O assessment `mount-persistence` aprovou uma fatia mínima (perfil + reconciliação na abertura) condicionada a uma ADR sobre o artefato antes de gravar qualquer coisa.

O domínio/infra já tem um store `Preference` (6 chaves), mas o app Tauri não o fia - o ADR 0008 registra que o frontend persiste apenas o tema e a dispensa do overlay em `localStorage`.

## Decisão

O perfil de mounts é um **arquivo próprio** `mounts.json` no diretório de dados do app (`$XDG_DATA_HOME/rclone-desktop-integration/`):

- escrita atômica (arquivo temporário + rename), `posix 0600`, diretório seguro;
- chaves estritas conhecidas: JSON estranho faz o arquivo ser rejeitado **inteiro** (nunca meia-leitura);
- contém só intenção: `{remote, desired, updatedAt}` por entrada - nenhuma credencial, token ou caminho de configuração do rclone;
- lido pelo app na abertura e atualizado quando o usuário monta/desmonta pelo app.

## Alternativas consideradas

- **Store `Preference`**: seria uma chave a mais no store existente, mas ele não está fiado e fiá-lo exigiria rever o ADR 0008 - outra mudança.
- **`localStorage` no frontend**: rejeitado; não é atômico, não é `0600` e a intenção de mount é do app, não do webview.

## Consequências

- A verdade operacional continua no rclone: o perfil é intenção, reconciliada contra `mount/listmounts` (constituição VII).
- A reconciliação nunca desmonta - um mount removido pelo usuário é intenção desligada, não uma remoção forçada.
- Sem autostart no login e sem `enable` da unit nesta fatia (`defer` com gatilho).
- Stale mount (`fusermount -uz`) via `push spawn` fica fora: exige revisão de segurança própria.

## Evidência

- Sonda ao vivo do fork pinado: `mount/mount` e `mount/listmounts` respondem `[EV 2026-12-21]`.
- `FileStateStore` já implementa escrita atômica `0600` com rejeição de chaves estranhas - o padrão é reaproveitado.

## Data/Status

2026-12-21 · Aceita (fatia 017).
