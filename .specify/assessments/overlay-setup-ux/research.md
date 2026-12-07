# Idea Research: Ativação de integrações na instalação/primeira execução

- **Slug**: overlay-setup-ux
- **Created**: 2026-12-07
- **Evidence confidence (overall)**: medium-high para precedentes e políticas de plataforma (documentação primária de KDE/GNOME/Apple/Microsoft, help centers de fornecedores, repos oficiais); **low/[NV]** para o comportamento exato de cada cliente em cada distro.
- **Método**: quatro frentes de pesquisa paralelas em contexto limpo (A: UX de ativação por precedentes; B: embarcar vs baixar plugins; C: detecção e instalação por gerenciador; D: onboarding/HIG e ecossistema rclone) + sonda local read-only. Triangulação EN como fonte normativa (docs oficiais); PT usado em artefatos internos; DE/FR/JA não consultados nesta rodada (declarado).
- **Skill de pesquisa ativada via `npx skills use mattpocock/skills@research`** (sem instalação): pesquisa em background contra fontes primárias.

## Convenção de evidência

- `[EV]` — comando/arquivo local observado nesta sessão.
- `[EXT]` — afirmação externa com fonte primária citada (consulta 2026-12-07).
- `[NV]` — não verificado ao vivo.
- `[INF]` — inferência do agente.

## 1. Baseline local: o que o projeto já tem

| Fato | Evidência |
|---|---|
| `OverlayAdapter` é push por lote; `OverlayDecisionService` puro; projeção efêmera (ADR 0005) publicada pelo app com TTL de 5 s. | `[EV]` `libs/domain/src/ports.rs`, `service/overlay_decision.rs`, `libs/infra/src/overlays/projection.rs` |
| O plugin Dolphin é um spike versionado em `shell_integration/dolphin/` (não empacotado pelo app); instalação per-user exige `QT_PLUGIN_PATH` no Fedora 44. | `[EV]` README do spike; probe `scripts/ci/dolphin_overlay_probe.sh` |
| Detecção real de capacidade mergeada como `6530a93` (PR #286): lê `<qt dir>/kf6/overlayicon/rcloneoverlay.so`; sem mecanismo, o painel mostra o aviso FR-007. | `[EV]` `libs/infra/src/overlays/capability.rs`; `git log` |
| `COMPILED_OVERLAY_ADAPTERS` é vazio; nenhuma integração é instalada pelo app; nenhuma preferência nova é persistida (6 chaves). | `[EV]` `apps/desktop/src-tauri/src/commands/overlay.rs`; `model.rs` |
| Neste host só o Dolphin está instalado (Fedora 44 KDE, Wayland + X11); nenhum Nautilus/Nemo/Caja/Thunar/PCManFM; `QT_PLUGIN_PATH` unset. | `[EV]` sonda local 2026-12-07 |
| Bundle `.deb` existe; workflow de release existe com efeito `[NV]`; nada anexado a release. | `[EV]` `.github/workflows/ci.yml`; `[NV]` efeito de release |

## 2. Frente A — UX de ativação de integrações (precedentes)

**A1. Windows: consentimento é feature do instalador, quase sempre ligada por padrão, e per-machine.** O MSI do ownCloud expõe `ShellExtensions` como feature opcional habilitada por padrão, com `NO_SHELL_EXTENSIONS`/`REMOVE=ShellExtensions` para omitir, e alerta que pode ser preciso reiniciar para (des)carregar a extensão do Explorer `[EXT]`. É uma decisão por máquina feita por quem roda o instalador, não uma pergunta por usuário. Nenhum wizard de first-run para integração foi encontrado nos clientes verificados `[NV]`.

**A2. Linux: o pacote por gerenciador é o mecanismo de consentimento.** Nextcloud instrui instalar o pacote do gerenciador (`nautilus-nextcloud`, `dolphin-nextcloud`, `nemo-nextcloud`, `caja-nextcloud`); Dropbox, Insync e Syncthing Tray seguem o mesmo modelo de pacote separado `[EXT]`. O app não pergunta nada.

**A3. Exceção: o script do ownCloud detecta e instala.** `install-extensions.sh --auto` lê `/etc/os-release`, sonda `caja/dolphin/nautilus/nemo` via `command -v` e instala o pacote correspondente com `sudo`/`pkexec` `[EXT]`. É one-shot, não observa mudanças futuras `[NV]`.

**A4. pCloud é o precedente mais próximo do toggle in-app com detecção.** Settings → General → "Show context menu" habilita ações em Nautilus, Dolphin, Nemo, Caja e Thunar; se nenhum gerenciador compatível existe, oferece instalar antes de habilitar; a escolha é reversível no mesmo toggle `[EXT]`. Re-pergunta após instalação posterior `[NV]`.

**A5. macOS: o SO é dono do consentimento; o app explica ou abre a tela.** Mountain Duck instala sem admin mas a extensão do Finder só liga em System Settings → Login Items & Extensions; OneDrive documenta o toggle e `pluginkit` para admins; Google Drive usa botão "Enable" no Finder `[EXT]`. Nenhum app silenciosamente liga.

**A6. Ativação pode ser lazy, no ponto de uso.** SeaDrive 3.0 ativa ao clicar no Finder; Google Drive expõe "Enable" dentro do Finder `[EXT]`. Alternativa real ao checkbox de instalação.

**A7. HIG: extensões são esperadas como opt-in nas configurações do sistema.** HIG da Apple documenta Finder Sync como via sancionada para estado/menu; docs de fornecedores mostram default off até a pessoa habilitar `[EXT]`. Não localizei orientação direta no índice do KDE HIG `[NV]`.

## 3. Frente B — Embarcar vs baixar plugins

**B1. No Linux o plugin do Dolphin é biblioteca C++ in-process e o ABI manda.** `KOverlayIconPlugin` liga a `KF6::KIOCore`; KDE Frameworks mantêm compatibilidade dentro do major e quebram na transição (KF5→KF6, Qt5→Qt6). Um `.so` baixado compilado contra outra stack pode não carregar ou derrubar o Dolphin; o padrão maduro é o pacote da distro recompilado contra a stack local `[EXT]`.

**B2. O padrão consolidado é subpacote minúsculo com dependência versionada, não plugin embutido.** Ubuntu: `nautilus-nextcloud` (~11 kB) depende de `nautilus`, `python3-nautilus` e `nextcloud-desktop` com faixa exata; `.deb` do Dolphin ~35–52 kB. Resolve ABI, detecção e quem atualiza o quê (distro atualiza junto) `[EXT]`.

**B3. Formatos sandboxed/bundled não instalam plugin no host.** AppImage não instala integração (issue 2217 do Nextcloud); Flatpak exige extension point (`add-extensions`, `version` para quebras de ABI, `no-autodownload: true` por padrão); snap usa `content` interface `[EXT]`.

**B4. No macOS embarcar não é escolha.** App extensions ficam em `Contents/PlugIns/` do bundle; local errado gera problemas de assinatura/notarização. Baixar o `.appex` no first-run contorna a assinatura do bundle e briga com o Gatekeeper `[EXT]`.

**B5. No Windows o handler roda dentro do Explorer: mínimo, opcional e defensivo.** DLL COM in-process; crash/hang derruba o Explorer para todos. Além do teto de 15 slots/11 úteis, pastas do OneDrive nem executam handlers `[EXT]`. Instalar como feature opcional do MSI e registrar só quando fizer sentido.

**B6. GitHub Releases serve, mas não é gerenciador de pacotes.** Até 1.000 assets, 2 GiB por arquivo; releases comuns são mutáveis; immutable releases travam assets/tag e geram atestação Sigstore (`gh release verify-asset`). HTTPS+checksum protegem contra corrupção, não contra release comprometida; autenticidade exige assinatura com chave fixada no app (minisign/cosign), nunca TOFU, e o mesmo rigor de `cargo deny`/`audit` `[EXT]`.

**B7. Version skew é contrato explícito.** Três modelos: lockstep (appex com o app), dependência estrita (pacote Debian preso), branch (extensão Flatpak presa ao ABI). O plugin deve declarar faixa de schema suportada + versão do app; o app recusa mismatch com mensagem clara, sem degradar em silêncio `[INF]`.

**B8. Licença segue a fronteira de processo.** GPL FAQ: fork/exec + pipes/sockets = programas separados; linking dinâmico com troca de estruturas = programa combinado. Plugin GPL carregado no Dolphin é combinado com o Dolphin, não com o app MIT que fala por socket `[EXT]`. Desenho recomendado (híbrido por canal): embarcar o payload (offline/air-gapped) e registrar só para o host detectado; deb/rpm como subpacote/Recommends; Flatpak extensão; snap content; `.appex` embutido; MSI feature; GitHub Releases assinado apenas como fallback com rollback e chave fixada `[NV]`.

## 4. Frente C — Detecção e instalação por gerenciador

**C1. Linux sem root: quatro sinais que respondem perguntas diferentes, nenhum sozinho.** `command -v` = instalado/executável; `rpm -q`/`dpkg -s` = pacote presente; `.desktop` = registrado no menu; `xdg-mime query default inode/directory` = handler padrão (pode ser VS Code); D-Bus `org.freedesktop.FileManager1` = quem atende `ShowItems/ShowFolders` agora (Nautilus ≥3.4, Dolphin ≥15.08, PCManFM-Qt 2.1.0; Thunar/Caja usam nomes marcados); `pgrep` = rodando agora (extensão só carrega no restart). Classificar em três eixos: **instalado, rodando, extensível** (pacote hospedeiro + ABI) `[EXT]`.

**C2. Dolphin/KDE.** Namespace `kf6/overlayicon`; `KPluginMetaData::findPlugins` resolve contra `QCoreApplication::libraryPaths()`, por isso `QT_PLUGIN_PATH` muda o resultado. Medido: sem a variável o plugin de usuário não carrega no Fedora 44 `[EV]`; sem pacote Python hospedeiro. Detecção: `command -v dolphin`, `qtpaths6 --plugin-dir`, presença do namespace `[EV]`.

**C3. Família GNOME: o pacote hospedeiro e a ABI, não o binário.** Dirs `$XDG_DATA_HOME/{nautilus,nemo,caja}-python/extensions`; pacotes `python3-nautilus`/`nautilus-python`, `nemo-python`, `python3-caja`. Nautilus 43 → API 4.0; Nautilus 49 → typelib 4.1 e `nautilus-python 4.0.1` fixava 4.0, quebrando toda extensão Python (Fedora bug 2414234, corrigido em 4.1.0) `[EXT]`. Sem reload: reiniciar (`nautilus -q`, …); extensão roda no processo do gerenciador e crash derruba o app.

**C4. Flatpak: ou é extension point, ou a extensão solta não carrega.** Nautilus em Flatpak roda em sandbox; extensão precisa de extension point; script solto no host não entra. Detectar processo/binary de Flatpak e marcar "detectado, não suportado" em vez de instalar `[EXT]`.

**C5. Thunar/PCManFM(-Qt): detectar, mas sem API de emblema dinâmico.** `thunarx-python` carrega de `$XDG_DATA_HOME/thunarx-python/extensions` com reinício; thunarx não expõe InfoProvider; PCManFM(-Qt) sem loader. Binário presente ⇒ "sem mecanismo"; único caminho é `metadata::emblems` via GIO (fallback opt-in do assess anterior).

**C6. Windows Explorer: presença sempre verdadeira; a pergunta é per-machine × per-user.** Overlays são COM in-process em `HKLM`, então instalador per-user não tem overlays (WiX do Nextcloud). Limite 15/11 úteis, ordem ASCII. Detecção: ler chave HKLM + CLSID/InprocServer32; distinguir escopo do MSI `[EXT]`. `[NV]` comportamento de HKCU para overlays.

**C7. macOS Finder: presença sempre verdadeira, enablement é estado por usuário.** `pluginkit -m -i <bundle-id>` / `-e use|ignore`; no código `FIFinderSyncController.isExtensionEnabled` e `showExtensionManagementInterface()` `[EXT]`.

**C8. UX: perguntar no primeiro run, com motivo específico quando indisponível.** Instaladores de pacote são silenciosos; o momento confiável é o first run + Settings depois. Apresentar o motivo concreto (pacote hospedeiro ausente com nome, Flatpak, ABI, `QT_PLUGIN_PATH`, per-user no Windows, extensão desabilitada no macOS), nunca um toggle genérico `[EV]` (decisão FR-007 existente).

## 5. Frente D — Onboarding e ecossistema rclone

**D1. Integração opcional pertence a uma lista inline, não a wizard de first-run.** KDE HIG: wizard só para setup obrigatório ou ensino opcional pulável, proíbe perguntar preferências opcionais nele; GNOME: primeira tela vazia é placeholder com botão para iniciar assistente; Apple: onboarding rápido e opcional; Microsoft: perguntar no setup só o necessário e universal. rclone funciona sem nenhuma integração ⇒ detectar, listar, permitir ligar depois, "Pular" sempre visível `[EXT]`.

**D2. Listar o detectado, um toggle por item, estado visível.** pCloud: Settings → General → Show context menu cobre Nautilus/Dolphin/Nemo/Caja/Thunar e oferece instalar um gerenciador se nenhum existir. Syncthing Tray: assistente na primeira execução, reabrível pelas configurações. Default opt-in (desligado) porque a extensão roda no processo do gerenciador; cada linha mostra detectado, versão, o que será instalado e se precisa reiniciar `[EXT]`.

**D3. Instalar por usuário, sem elevação; permissão do SO é passo separado.** Nautilus carrega primeiro de `$XDG_DATA_HOME/nautilus-python/extensions`, permitindo instalar/remover sem root; Mountain Duck instala sem admin no macOS/Windows, mas a integração do Finder precisa ser habilitada em System Settings. Nunca sudo por menu de contexto; abrir a tela de consentimento do SO quando existir `[EXT]`.

**D4. GUIs do ecossistema rclone montam ou embutem, não fazem plugin de shell.** RcloneView fala por RC API (binário embutido ou daemon), organiza Explorer/Compare/Sync/Mount/Terminal; sem extensão Finder/Explorer/Nautilus documentada. Quem quer rclone no gerenciador usa mount e deixa o SO tratar como pasta, ou um drive virtual (pCloud/Mountain Duck). É mais robusto que injetar código no processo do gerenciador e deve ser o padrão; a extensão de shell fica como conveniência para ações pontuais `[EXT]`.

**D5. O download em runtime do próprio rclone web GUI é o anti-exemplo.** `fs/rc/webgui/webgui.go` (v1.75.1) busca o asset mais recente no GitHub, compara arquivo `tag`, baixa o zip, apaga a extração anterior e grava a tag **sem hash nem assinatura** (TODO no próprio código); falha só gera log e o app segue. Se baixar em runtime: baixar em tmp, verificar antes de mover, nunca extrair sobre instalação em uso `[EXT]`.

**D6. Já existe no rclone um caminho de atualização verificado: copie esse modelo.** `SHA256SUMS` assinado em PGP; `rclone selfupdate` verifica hash e assinatura com chave pública compilada no binário. Para extensões: manifesto assinado com chave embutida no app, hash conferido antes de carregar no gerenciador `[EXT]`.

**D7. Lembrar a decisão, re-detectar em silêncio e manter entrada nas configurações.** Apple HIG: tutorial pulado não reaparece, mas continua fácil de achar em settings/ajuda. Syncthing Tray idem. Guardar estado por item (`nunca`, `dispensado na versão X`, `habilitado`) e só re-perguntar se o ambiente mudou materialmente (novo gerenciador apareceu) ou se a pessoa abriu a tela `[EXT]`.

**D8. Acessibilidade e localização fazem parte do contrato da primeira execução.** KDE HIG: teclado completo, foco visível, nome/tipo por leitor de tela, texto a 14pt, nada só por cor/áudio, respeitar animações; ícones dependem de contexto cultural. Na prática: lista real com checkboxes, estado em texto ao lado do ícone, ordem de foco Instalar → Pular → Configurar, sem nomes de gerenciadores fixos em inglês `[EXT]`.

## 6. Síntese transversal (o que os padrões sustentam)

1. **Consentimento explícito, opt-in, granular, reversível** e no primeiro run (instaladores não são interativos), com reabertura em Settings e memória por item.
2. **Detectar em três eixos (instalado, rodando, extensível)** com sinais complementares; nunca prometer integração que o host não carrega (Flatpak, ABI, `QT_PLUGIN_PATH`, per-machine no Windows).
3. **Embarcar o payload** e registrar por host: subpacote/Recommends em deb/rpm, extension point em Flatpak, content no snap, `.appex` no bundle macOS, feature de MSI no Windows. **Download em runtime só como fallback assinado** (chave fixada, hash), nunca TOFU, nunca sem verificação.
4. **ABI e version skew são contrato**: plugin declara faixa de schema + versão do app; mismatch é mensagem clara.
5. **A extensão de shell é conveniência, não o produto**: o mount como pasta (já suportado pelo rclone) continua sendo o caminho robusto; overlays agregam contexto visual.
6. **Licença**: plugins GPL permanecem arquivos/processos separados, nunca linkados no binário MIT.

## 7. O que continua `[NV]` depois da pesquisa

1. Re-pergunta automática quando um novo gerenciador aparece (nenhum precedente documentado implementa).
2. Comportamento de overlays via HKCU no Windows e reuso de slots.
3. Carga da extensão FinderSync em Sequoia/Tahoe ARM+Intel.
4. Instalação per-user do Dolphin em outras distros e coexistência com `dolphin-plugins`.
5. Números de uso/demanda por plataforma (sem telemetria por desenho).
6. Efeito de release/deploy (workflow existe, efeito não observado).
