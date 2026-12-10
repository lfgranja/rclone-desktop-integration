# Shape: Opções de entrega do payload Python

- **Slug**: overlay-python-delivery
- **Inputs**: `problem.md`, `research.md`
- **Appetite**: small (payload ~13 KB, um instalador já existente)

## Option A — Embutir no binário (`include_bytes!`) e instalar da memória

- **Conceito observável**: ao ativar a família Python, o app grava `rclone_overlay.py` e os 6 ícones a partir de bytes compilados no binário; nenhum diretório de payload é necessário.
- **Trade-offs**: atualização do payload só com novo binário; `include_bytes!` acopla caminho de build; precisa refatorar o instalador para aceitar bytes e manter atomicidade/rollback.
- **Rabbit holes**: caminho relativo em CI/cross; `include_bytes!` puxa arquivos de fora do crate (fonte/distro precisa incluí-los); testes de escrita a partir de memória; manter o override `RCLONE_OVERLAY_PAYLOAD_DIR` para dev.
- **O que derruba**: se o build não conseguir embutir os arquivos de forma determinística, ou se o instalador por bytes perder as garantias atuais.

## Option B — Empacotar como recurso Tauri (`bundle.resources`)

- **Conceito observável**: o payload viaja dentro do bundle; o app resolve `BaseDirectory::Resource` e copia para os diretórios do usuário.
- **Trade-offs**: configuração extra e caminho dependente do bundle (dev vs deb); convencional para assets; permite crescer sem inchar o binário.
- **Rabbit holes**: resolução em dev; AppImage futuro; testes sem bundle.
- **O que derruba**: se a resolução de recursos falhar no deb ou exigir permissões/escopo adicionais.

## Option C — Baixar na primeira execução (proposta do operador)

- **Conceito observável**: ao ativar, o app baixa o script + ícones de um canal oficial e instala.
- **Trade-offs**: desacopla atualização do release do app; mas exige hospedagem/asset, manifesto assinado, chave fixada, tratamento de offline/proxy e verificação de integridade antes de executar código no gerenciador.
- **Rabbit holes**: assinatura, rotação de chave, air-gap, falha de rede no primeiro uso, canal mutável.
- **O que derruba**: a decisão-mãe (`overlay-setup-ux` #6) exige manifesto assinado + chave fixada + necessidade medida — nenhum existe hoje; e o release atual não publica assets.

## Option D — Subpacote de distro em `/usr/share`

- **Conceito observável**: um subpacote instala o payload em `<prefix>/share/rclone-desktop-integration/overlay-payload`; o resolver já encontra.
- **Trade-offs**: idiomático em distro; exige trabalho de empacotamento por distro; não cobre dev nem usuários fora de repositório.
- **O que derruba**: nada técnico; é complemento, não substituto do caminho do app.

## Option E — Não fazer (manter manual)

- **Conceito observável**: documentar o passo manual; o erro permanece para quem não ler.
- **Trade-offs**: zero código; mantém a feature inutilizável e o suporte manual.

## Recommended option

**A — embutir no binário via `include_bytes!`** (com D como complemento de empacotamento em ciclo próprio e C mantido DEFER). É o menor caminho que satisfaz offline, sem root, por usuário, versionado com o app e sem nova configuração de bundle; o payload é pequeno e o instalador já existe. B fica como alternativa se o payload crescer; D complementa para distros.

## Out of Scope (da recomendada)

- Download em runtime; assinatura/manifesto; Flatpak/snap/AppImage; Windows/macOS; empacotar o loader do host.

## Assumptions to Validate

- `include_bytes!` funciona de forma determinística no build do crate Tauri (dev e CI) com os arquivos em `shell_integration/nautilus/` — hoje `[NV]`.
- **Precedência** entre bytes embutidos, `RCLONE_OVERLAY_PAYLOAD_DIR` e `/usr/share` (Opção D) precisa ser definida no specify: embutido como fallback (env/XDG vencem) ou como padrão (subpacote vira redundante).
- O instalador por bytes mantém atomicidade, rollback e idempotência atuais.
- O deb não precisa de mudança de `resources` para A; o override por env continua para dev.
