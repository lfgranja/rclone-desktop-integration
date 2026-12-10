# Problem: Payload Python sem caminho de entrega

- **Slug**: overlay-python-delivery
- **Inputs used**: `intake.md`, `research.md`, código local (`overlay.rs`, `tauri.conf.json`, `release.yml`), decisão `overlay-setup-ux`
- **Problem statement**: o produto oferece ativar a integração Nautilus/Nemo/Caja, mas nenhum caminho de distribuição entrega o payload que o instalador exige; fora do ambiente de desenvolvimento o usuário recebe um erro fixo e a integração não instala.

## Affected Users & Stakeholders

- Usuários Linux com Nautilus/Nemo que ativam a integração no painel.
- Mantenedores do app (suporte e releases).
- Empacotadores de distro (o resolver já suporta `/usr/share`, mas não há subpacote).

## Evidence of the Problem

- `[EV]` `resolve_payload_dir_for_python` exige script + 6 ícones legíveis; ausência no caminho normal ⇒ `overlay payload is not available` (com override incompleto, falha posterior `unable to install python overlay integration`).
- `[EV]` `tauri.conf.json` não declara `bundle.resources`; `release.yml` não anexa artefatos; o deb existe só como artifact do CI.
- `[EXT]` O gerenciador carrega extensões de diretórios do usuário e exige reinício.

## Goals

- Entregar o payload por um caminho que funcione **offline**, sem root, por usuário, na instalação/ativação.
- **Restrição herdada** (não é goal neutro): a decisão-mãe #5 já escolheu entrega offline embarcada; o payload deve ser o mesmo artefato que o usuário instalou.
- Não introduzir rede, conta, backend, nova chave persistente ou passo manual.

## Non-Goals

- Empacotar o runtime Python ou o loader (`nautilus-python`/`nemo-python`) — dependência do host.
- Download de código em runtime nesta decisão (permanece DEFER com as condições da decisão-mãe).
- Flatpak/snap/AppImage e Windows/macOS.

## Success Metrics

- A partir de um pacote/artefato do app (deb do CI ou build local) + ativar a família Python ⇒ arquivos presentes nos três diretórios por usuário e ícones no hicolor, sem rede.
- Emblema visível no Nemo após reiniciar (já provado no ciclo 085 para o payload instalado).
- Remoção desfaz exatamente o que foi instalado; nenhum arquivo estranho é tocado.
- Nenhum novo estado persistido além dos arquivos instalados.

## Cost of Inaction

- A integração 2a fica inutilizável para quem instala o app; o erro parece bug de produto.
- Suporte manual ("coloque o payload em ...") escala mal e contradiz o fluxo de ativação já aprovado.

## Constraints

- Constituição: read-only, sem duplicar estado, sem segredo; sem nova chave persistente por requisito da decisão-mãe #6.
- Gate do alvo (`verify.sh`), crate Tauri separado, sem `unwrap/expect` em runtime, `forbid(unsafe_code)`.
- Bundle atual: deb; release atual não publica assets.

## "Done" Looks Like

Um usuário instala o pacote (deb do CI ou build local), ativa a família Python e a extensão é instalada a partir do próprio artefato do app, sem rede e sem passos manuais; a remoção limpa; o painel continua honesto quando o gerenciador/loader não existe.
