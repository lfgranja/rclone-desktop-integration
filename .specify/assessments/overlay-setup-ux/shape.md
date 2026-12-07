# Shape: Ativação de integrações na instalação/primeira execução

- **Slug**: overlay-setup-ux
- **Stage**: shape (após `define.md`)

## Desenho escolhido (resumo)

```text
primeiro run / Settings → "Integrações"
   │  detecção (3 eixos: instalado · rodando · extensível)
   ▼
lista inline: [x] Dolphin            disponível
              [ ] Nautilus           indisponível: instale python3-nautilus
              [ ] Thunar             sem mecanismo de emblema
              [ ] Explorer           só com admin (Windows) — indisponível aqui
   botões:  Aplicar   Pular   Abrir Settings
   │
   ▼ (por item ligado, sem root)
~/.local/share/qt6/plugins/kf6/overlayicon/rcloneoverlay.so  + ícones hicolor
   │
   ▼
capacity detection (T026) → aviso FR-007 some; desligar remove e aviso volta
```

O primeiro run mostra a lista **uma vez**; depois disso ela vive em Settings (reaberta a qualquer momento). A escolha por item é o próprio estado do disco (plugin instalado ou não); não há nova chave em `Preference` na v1.

## Opções consideradas

| Opção | Descrição | Avaliação | Destino |
|---|---|---|---|
| O1. Só instalador/subpacotes | A integração é um pacote separado; o app não pergunta nada | É o padrão Linux atual (Nextcloud/Dropbox/Insync) e resolve ABI/atualização; mas o usuário do `.deb`/AppImage não descobre, e appimage/sandbox não instala | **ADAPT** (canais de pacote), não a UX inteira |
| O2. Lista inline no first-run + Settings | Detecta, lista com toggles opt-in, “Pular”, seção permanente | Alinhada às HIG (KDE/GNOME/Apple/Microsoft), ao precedente pCloud/Syncthing Tray, reversível e testável | **ADOPT (escolhida)** |
| O3. Wizard obrigatório | Fluxo passo-a-passo bloqueante | KDE HIG proíbe perguntar preferências opcionais em wizard; rclone funciona sem integração | **AVOID** |
| O4. Instalação silenciosa do detectado | Instala tudo que encontra, sem perguntar | Extensão roda no processo do gerenciador (crash), consentimento é princípio de shell extensions; imprevisível em multiusuário | **REJECT** |
| O5. Ativação lazy no ponto de uso | Só oferece quando o usuário clica em “mostrar no gerenciador” | Precedente SeaDrive/Google Drive; complementa O2 sem substituí-la | **ADAPT** (item de menu, fase 2) |

## Aprovisionamento (payload)

| Canal | Desenho | Destino |
|---|---|---|
| Pacote deb/rpm | Subpacote/`Recommends` por gerenciador com dependência versionada do app (padrão Nextcloud: ~11–52 kB), mais o payload embarcado como base offline | **ADAPT** |
| Flatpak/snap | Extension point / `content` interface, `version` amarrado ao ABI, `no-autodownload` por padrão | **ADAPT** |
| macOS | `.appex` **dentro** do bundle assinado (não há escolha); enablement via `pluginkit`/Settings | **DEFER** (assess anterior: sponsor/Mac) |
| Windows | Feature opcional do MSI (per-machine, HKLM), instalador assinado | **DEFER** (assess anterior) |
| GitHub Releases (download em runtime) | Só fallback com manifesto assinado, chave fixada no app, hash conferido antes de mover; nunca TOFU; o webgui do rclone é o anti-exemplo | **DEFER** na v1 |
| AppImage/outros sem canal | Não instala no host; o app explica (issue 2217 do Nextcloud) | **ADAPT** (mensagem honesta) |

**Regra v1**: payload embarcado + registro por usuário no host detectado; download de binário não entra até existir um manifesto assinado e uma razão medida.

## Detecção (multi-sinal, sem root)

| Sinal | Responde | Uso |
|---|---|---|
| `command -v <binário>` | instalado/executável | primeiro filtro |
| pacote hospedeiro (`rpm -q`/`dpkg -s`/…-python) | extensível (loader presente) | motivo “instale X” |
| dirs de plugin (`~/.local/share/...`, `QT_PLUGIN_PATH`, `qtpaths6 --plugin-dir`) | carregável? | eixo extensível |
| `.desktop` / `xdg-mime query default inode/directory` | registrado/handler padrão | informativo |
| D-Bus `org.freedesktop.FileManager1` | quem atende agora | informativo |
| `pgrep` | rodando (extensão carrega no restart) | aviso “reinicie o gerenciador” |
| Flatpak (`~/.var/app`, binário do sandbox) | sandbox → não suportado | motivo específico |
| Windows HKLM; macOS `pluginkit` | escopo/estado | quando essas plataformas voltarem |

Regra: a UI classifica em **Disponível / Indisponível com motivo / Sem mecanismo** e nunca instala no último caso. O motivo sempre nomeia o pacote ou condição concreta.

## Registro por host (sem root)

- **Dolphin/KDE**: copiar `.so` para `~/.local/share/qt6/plugins/kf6/overlayicon/` + ícones hicolor; avisar (e oferecer abrir Settings) quando `QT_PLUGIN_PATH` for necessário na distro; reinício do Dolphin pelo usuário.
- **Nautilus/Nemo/Caja**: `.py` por namespace em `~/.local/share/<fm>-python/extensions/` + ícones; exige pacote hospedeiro (orientar, nunca `sudo`); aviso de crash/reinício.
- **Thunar/PCManFM**: sem API de emblema ⇒ “sem mecanismo” (fallback gvfs opt-in fica no assess anterior).
- **Windows/macOS**: apenas quando os DEFER forem retomados; HKLM/approval em checklist próprio.

## Persistência

- **Estado por item** = existência do plugin instalado (verdade do disco, reconstruível, sem chave nova).
- **“Pular”** = válido para a sessão; a seção continua em Settings (sem re-pergunta a cada launch na v1).
- Memória de “dispensado” entre launches exigiria um segundo store local → **DEFER** até ADR que emende a leitura da constituição VII (mesma tensão resolvida pela ADR 0005 para a projeção, mas aqui não há TTL natural).

## Versionamento e remoção

- Metadados do plugin declaram `schemaVersion` suportado (projeção) + versão do app; o app recusa mismatch com mensagem clara.
- Desligar remove `.so` e ícones **nossos** (nunca de terceiros) e reinicia o estado de capacidade; desinstalar remove tudo; a projeção expira sozinha.

## Sequência

1. Tela de integrações + detecção + instalação/remoção per-user do **Dolphin** (host real existe aqui).
2. Família GNOME quando houver host instalado (requer autorização para instalar pacote ou outro host).
3. Thunar/PCManFM: mensagem “sem mecanismo”.
4. Windows/macOS: herdam DEFER; Android: P4.

## O que este shape recusa

Wizard obrigatório; instalação silenciosa; `sudo` por menu de contexto; baixar binário sem assinatura verificável; novo store persistente escondido; prometer integração que o host não carrega; reiniciar o gerenciador à força.
