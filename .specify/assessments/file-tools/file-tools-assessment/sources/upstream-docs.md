# Source: upstream-docs

Fontes primárias (acesso 2026-12-21): https://rclone.org/commands/ · /commands/rclone_check/ · /rclone_hashsum/ · /rclone_size/ · /rclone_copyurl/ · /rclone_cleanup/ · /rclone_link/ · https://rclone.org/rc/

| Ferramenta (CLI / RC) | O que faz | Params principais | Perigo | Caveats de backend | GUI? |
|---|---|---|---|---|---|
| `check` / `operations/check` | Compara origem e destino por tamanho + hashes; relatório de divergências; não altera nada. | `srcFs`, `dstFs`, `download`, `checkFileHash`, `oneWay`, `combined`, `missingOnSrc`, `missingOnDst`, `match`, `differ`, `error` → `success`, `status`, `hashType` + arrays. | Nenhum (read-only). | Sem hash no backend exige `download`. | Sim (relatório). |
| `hashsum` / `operations/hashsum` | Emite um arquivo de hashes dos objetos do caminho. | `fs`, `hashType`, `download`, `base64` → `hashsum[]`, `hashType`. | Nenhum. | Hash não suportado → sem hash; `download` resolve. | Sim (inspecionar/copiar). |
| `size` / `operations/size` | Conta objetos e bytes sob o caminho (recursivo). | `fs` → `count`, `bytes`. | Nenhum. | Backends sem tamanho contam como vazio com aviso. | Sim (propriedades). |
| `copyurl` / `operations/copyurl` | Baixa uma URL direto para `dest:path`, sem arquivo temporário. | `fs`, `remote`, `url`, `autoFilename`. | **Sobrescreve** o destino; puxa conteúdo arbitrário. | Destino precisa ser gravável. | Sim com destino explícito. |
| `cleanup` / `operations/cleanup` | "Limpa o remote": esvazia a lixeira ou apaga versões antigas. | `fs`. | **Destrutivo e irreversível.** | "Not supported by all remotes"; efeito por backend `[NV]`. | Só com confirmação forte e capacidade exibida. |
| `link` / `operations/publiclink` | Cria, obtém ou remove link público de um arquivo/pasta. | `fs`, `remote`, `unlink`, `expire` → `url`. | **Exposição**: link sem expiração/password acessível sem conta; `unlink` revoga. | Capacidades dependem do remote; `expire`/`unlink` podem ser ignorados em silêncio. `operations/link` não está documentado no rc.md - só `operations/publiclink` `[NV]`. | Sim (compartilhar com escolha de expiração). |

A coluna "GUI?" é inferência do revisor `[INF]`, não conteúdo da doc; o resto restateia as fontes acima e o que não está nelas é `[NV]`.
