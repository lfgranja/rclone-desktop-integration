# Alternativas e custo da inação — platform-installers (eixo: alternativas-e-inacao)

## Pergunta do eixo

Quais são as alternativas reais a uma matriz completa multi-formato — incluindo
não fazer nada (manter só `.deb` + build de código-fonte), AppImage universal
só-Linux, Flatpak, rollout incremental por formato (rpm agora, exe/dmg/apk
depois) e comprar/não-construir (ex.: serviços externos de empacotamento)?
O que cada uma custa em esforço, fragilidade e fricção de usuário — separadamente?

Método deste eixo: leitura direta do repo em 2026-12-13 + páginas primárias
(Tauri v2, GitHub Docs billing, Flathub Docs, OBS, Azure) acessadas em
2026-12-13. Sem veredito/recomendação. Selos: `[EV]` evidência executada/lida
neste eixo, `[EV-mirror]` evidência de eixo/lab irmão citada sem reexecução,
`[INF]` inferência declarada, `[NV]` não verificado.

## Fatos-base comuns (repo, verificados neste eixo)

| Claim | Seal | Source | Conf. |
|---|---|---|---|
| Release atual: job único `ubuntu-latest`, asset `.deb` apenas, gate `needed` por substring `.deb` | `[EV]` | `.github/workflows/release.yml:11-14,39-55,125-132,159-166` | Alta |
| Bundle configurado só para `deb`; payload Dolphin (`*.so` + ícones) é staged no workflow (container Fedora 45, hash-check) e vai como resource dentro do deb | `[EV]` | `apps/desktop/src-tauri/tauri.conf.json:28-31`; `release.yml:57-73`; `scripts/ci/dolphin_build.sh:5,19` | Alta |
| Plugin Dolphin empacotado no deb é build Fedora 45 (`fedora:45`, Qt 6.12.1); em host Qt 6.11.3 o `ldd` reporta `version 'Qt_6.12' not found`; build `fedora:44` (Qt 6.11.3) não emitiu o aviso | `[EV-mirror]` | `.specify/validations/qt-kf-matrix-lab/evidence.md:5-12` (lab de 2026-12-13, não reexecutado neste eixo) | Alta p/ símbolo+hashes; Baixa p/ carga real em Dolphin GUI (`evidence.md:14`) |
| App instala o payload copiando para dirs do shell do host (`~/.local/share/qt6/plugins/...` p/ Dolphin; Fedora exige `QT_PLUGIN_PATH` p/ per-user) — o `.so` é carregado pelo Dolphin do host, linkado ao Qt6/KF6 do sistema, não ao binário principal | `[EV]` | `apps/desktop/src-tauri/src/commands/overlay.rs:71-92` (grep); `shell_integration/dolphin/README.md:74-85` | Alta |
| Broker usa `std::os::unix::net::{UnixListener, UnixStream}` sem cfg no topo do arquivo | `[EV]` | `libs/infra/src/overlays/broker.rs:15-16` (grep) | Alta |
| Não existe projeto Android: `apps/desktop/src-tauri/gen/` não existe na árvore rastreada (sem `android/`) | `[EV]` | árvore em `origin/dev` + glob do eixo restrições-locais em 2026-12-13 | Alta |
| Repo é PÚBLICO (`lfgranja/rclone-desktop-integration`, `visibility=PUBLIC`) | `[EV]` | `gh repo view --json visibility` em 2026-12-13 | Alta |

## Opção A — Não fazer nada: manter `.deb` + build de fonte

| Dimensão | Claim | Seal | Source (acesso 2026-12-13) | Conf. |
|---|---|---|---|---|
| Esforço novo | Zero: caminho atual já funciona em job único Ubuntu | `[EV]` | `release.yml:11-14` (job único atual) | Alta |
| Fragilidade (CI) | Gate é mono-formato: se o `.deb` existir, `needed=false` pula todo o resto — um formato futuro ausente não reconstruiria nada num rerun | `[EV]` leitura do `if` único | `release.yml:39-55`; steps com `if: steps.check.outputs.needed == 'true'` | Alta p/ mecânica |
| Fricção usuário — Fedora/RPM | Único asset publicado é `.deb`; usuário Fedora/RPM fica sem instalador nativo (precisa conversão manual ou build de fonte) | `[INF]` (decorrência do asset único) | `release.yml:159-166` (upload só `*.deb`) | Média |
| Fricção usuário — Qt antigo | `.so` do Dolphin buildado em fedora:45 não carrega em runtime Qt < 6.12 (host F44/Qt 6.11.3) — emblemas Dolphin somem nesse público mesmo com o app instalado | `[EV-mirror]` | `qt-kf-matrix-lab/evidence.md:12` | Alta p/ `ldd`; ver base acima |
| Fricção usuário — Win/mac/Android | Nenhum instalador publicado para essas plataformas; alternativa é compilar de fonte (toolchain Rust pinada + Node 22 + pré-requisitos WebKitGTK2G 4.1 etc. listados no workflow) | `[EV]` lista de pré-requisitos do build atual; ausência de assets Win/mac é leitura do upload único | `release.yml:97-123,125-132` | Alta p/ pré-requisitos; Média p/ "sem asset" (leitura) |
| Custo caixa | R$0 em runners standard de repo público (ver Opção D) | `[EV]` | GitHub Actions billing (abaixo) + `gh repo view` PUBLIC | Alta |

## Opção B — AppImage-only universal (Linux)

| Dimensão | Claim | Seal | Source | Conf. |
|---|---|---|---|---|
| Esforço | Tauri tem target `appimage` no mesmo CLI/bundler (`targets` aceita `deb, rpm, appimage, pacman, nsis, msi, app, dmg` ou `all`) — é flag de bundle, não pipeline novo | `[EV]` | Tauri "Distribute"/config reference, https://v2.tauri.app/reference/config/ (2026-12-13) | Alta |
| Fricção usuário (benefício) | Não depende de pacotes do sistema; empacota dependências; roda sem instalar (`chmod a+x` + executar); suportado em muitas distros | `[EV]` | Tauri "AppImage", https://v2.tauri.app/distribute/appimage/ (2026-12-13) | Alta |
| Fricção usuário (custo) | Arquivo cresce da faixa 2–6 MB para 70+ MB (declaração do guia Tauri) | `[EV]` | idem AppImage | Alta |
| Fricção usuário (custo) | Sem integração com gerenciador de pacotes: sem update automático via apt/dnf; desktop integration é manual (conceito "one app = one file", tornar executável) | `[INF]` a partir de `[EV]` | AppImage concepts, https://docs.appimage.org/introduction/concepts.html (2026-12-13) + Tauri AppImage | Média |
| Fragilidade (base de build) | Deve-se buildar na base mais antiga suportada que forneça WebKitGTK 4.1 (ex.: Ubuntu 22.04/Debian 12); buildar mais novo eleva o piso de glibc (`GLIBC_2.33 not found` em sistema antigo) | `[EV]` | Tauri AppImage "Limitations" (2026-12-13) | Alta |
| Fragilidade (ARM) | `linuxdeploy` (tooling do Tauri) não faz cross-compile de AppImage ARM; só nativo/emulador — QEMU é "extremely slow", recomendado só com minutos gratuitos | `[EV]` | Tauri AppImage "AppImages for ARM-based devices" (2026-12-13) | Alta |
| O que NÃO resolve | O `.so` do Dolphin continua sendo carregado pelo Dolphin **do host** contra o Qt6/KF6 **do sistema** — empacotar o binário principal em AppImage não empacota o Qt do plugin; build fedora:45 segue exigindo `Qt_6.12` num F44 | `[INF]` sobre `[EV]`/`[EV-mirror]` | `shell_integration/dolphin/README.md:74-85`; `qt-kf-matrix-lab/evidence.md:12` | Média-Alta |

## Opção C — Flatpak (direto `.flatpak` ou via Flathub)

| Dimensão | Claim | Seal | Source | Conf. |
|---|---|---|---|---|
| Esforço | Tauri lista Flatpak entre os formatos Linux de distribuição; via Flathub, submissão exige manifest + metainfo AppStream validado + dependency manifests (cargo/npm etc. gerados por ferramentas da comunidade) incluídos na submissão | `[EV]` | Tauri Distribute, https://v2.tauri.app/distribute/ ; Flathub Requirements, https://docs.flathub.org/docs/for-app-authors/requirements (2026-12-13) | Alta |
| Esforço (build) | Sem acesso à rede durante o build no Flathub: todas as dependências devem vir por fontes públicas declaradas no manifest, baixadas antes do build | `[EV]` | Flathub Requirements §Dependency manifest / §No network access during build (2026-12-13) | Alta |
| Fragilidade (revisão) | Revisão humana discricionária; runtime/baseapp EOL não é aceito; política pode disparar re-review pós-aceite | `[EV]` | Flathub Requirements §§End-of-life dependency policy, preâmbulo (2026-12-13) | Alta |
| Fragilidade (categoria) | Submissões incompatíveis/restritas pelo sandbox — "file managers, terminals, IDEs with a broad scope are generally not well-suited… Unless officially submitted by upstream and explicitly committed, will not be accepted" | `[EV]` | Flathub Requirements §Submissions incompatible or restricted by Flatpak sandbox (2026-12-13) | Alta |
| Fricção p/ ESTE app `[INF]` | O app precisa: ler config do rclone e a raiz de montagem no host, falar com o broker em `$XDG_RUNTIME_DIR/.../broker.sock` e **instalar arquivos nos dirs de plugin do Dolphin/Nautilus do host** (`~/.local/share/qt6/plugins/...`). Escrito de dentro do sandbox, esses caminhos cairiam no home isolado do app, não no scan path do file manager do host — interação não testada (gap) | `[INF]` sobre `[EV]` de paths | `overlay.rs:71-92`; `shell_integration/dolphin/README.md:74-85`; projeção em `$XDG_RUNTIME_DIR` (`dolphin/README.md:6-7`) | Média (não-espiado) |
| Fricção usuário (benefício) | Canal de loja+update do Flathub após aceite (submissão revisada é pré-condição de hospedagem/distribuição) | `[EV]` | Flathub Requirements, preâmbulo (2026-12-13) | Alta |
| Custo caixa | Hospedagem Flathub: preço/limites não verificados neste eixo | `[NV]` | — | — |

## Opção D — Rollout incremental por formato (rpm → exe/dmg → apk)

| Dimensão | Claim | Seal | Source | Conf. |
|---|---|---|---|---|
| Esforço — rpm/deb/appimage | Mesmo CLI Tauri no Linux: `tauri build` gera o bundle no dir do formato (`bundle/rpm`); `depends/conflicts/provides/files`/scriptlets são configuráveis em `tauri.conf.json` | `[EV]` | Tauri "RPM", https://v2.tauri.app/distribute/rpm/ (2026-12-13) | Alta |
| Esforço — piso glibc/Qt fácil de errar | A mesma limitação de base antiga (Ubuntu 22.04/Debian 12, WebKitGTK 4.1) vale p/ RPM: buildar na base errada quebra F44/nos antigos via glibc — o "rpm que roda em F44+F45" é problema de base de build, não de formato | `[EV]` | Tauri RPM "Limitations" (2026-12-13) | Alta |
| Esforço — dmg | DMG só se cria rodando `tauri build` **num Mac** (`--bundles dmg`) | `[EV]` | Tauri "DMG", https://v2.tauri.app/distribute/dmg/ (2026-12-13) | Alta |
| Esforço — exe/msi | `.msi` só em Windows (WiX só roda em Windows); NSIS cross-compile de Linux/macOS é possível "com caveats… last resort", menos testado, exige LLVM/LLD + `cargo-xwin` + target MSVC | `[EV]` | Tauri "Windows Installer", https://v2.tauri.app/distribute/windows-installer/ (2026-12-13) | Alta |
| Esforço — apk | Sem projeto Android no repo (`gen/android` inexistente na árvore rastreada): apk não é flag de bundler, é pré-condição de projeto P4 existente — fora do escopo de bundling | `[EV]` ausência + `[EV-mirror]` lab emulador | `ls apps/desktop/src-tauri/gen`; `.specify/assessments/platform-installers/sources/restricoes-locais.md` F5 | Alta p/ ausência |
| Custo caixa — runners | Standard em repo público = **grátis** (todas as plataformas standard); larger runners são cobrados mesmo em público | `[EV]` | GitHub Actions billing, https://docs.github.com/en/billing/concepts/product-billing/github-actions (2026-12-13) | Alta |
| Custo caixa — se privado/fora do included | Por minuto: Linux 2-core $0.006, Windows 2-core $0.010, macOS $0.062 (≈10× Linux) — matriz Win+mac custa ordens acima da per-release atual neste regime | `[EV]` | idem billing, tabela "Baseline minute costs" (2026-12-13) | Alta |
| Fricção se NÃO assinar — macOS | Assinatura é requerida p/ evitar aviso de app "broken" ao baixar; conta Apple Developer paga = US$99/ano; plano grátis só p/ teste e **não notariza**; ad-hoc signing existe mas o macOS ainda exige whitelist em Privacy & Security | `[EV]` | Tauri "macOS Code Signing", https://v2.tauri.app/distribute/sign/macos/ (2026-12-13) | Alta |
| Fricção se NÃO assinar — Windows | Assinar não é requerido p/ executar, mas sem assinatura: aviso SmartScreen; exceção Windows 11 com Smart App Control ligado **bloqueia** app unsigned (nem whitelist por-app) | `[EV]` | Tauri "Windows Code Signing", https://v2.tauri.app/distribute/sign/windows/ (2026-12-13) | Alta |
| Custo assinatura — Windows | OV é "geralmente mais barato e disponível a indivíduos"; desde 2024 EV não dá reputação instantânea no SmartScreen (OV e EV constroem reputação igual); guia do Tauri não precifica o certificado | `[EV]` p/ texto; preço `[NV]` | idem sign/windows (2026-12-13) | Alta texto / — preço |
| Fragilidade (matriz) | Cada runner novo é superfície de falha nova: probe anterior registrou Windows não compilando (`std::os::unix` no broker etc.) e macOS 79 passed/1 failed (`--lib`, broker) — matriz completa publica essas falhas por formato | `[EV-mirror]` | `restricoes-locais.md` F3/F4 (run 49116432639); `broker.rs:15-16` confere imports | Alta p/ probe; Média p/ estado atual |
| Fragilidade (gate) | Gate de asset precisa virar por-formato: hoje `needed` é booleano único atrelado ao `.deb` (ver Opção A) | `[EV]` | `release.yml:39-55,159-166` | Alta |

## Opção E — Comprar/não-construir (serviços externos)

| Dimensão | Claim | Seal | Source | Conf. |
|---|---|---|---|---|
| CrabNebula Cloud — o que é | Parceiro oficial Tauri: CDN p/ distribuir instaladores+updates globalmente, canais de release, métricas; setup = login GitHub → org/app → instalar CLI; há GitHub Action oficial p/ upload | `[EV]` | Tauri "CrabNebula Cloud", https://v2.tauri.app/distribute/crabnebula-cloud/ (2026-12-13) | Alta |
| CrabNebula — preço | Página do fornecedor afirma "CrabNebula Cloud is now free" (acessada 2026-12-13); cotas/limites do plano grátis não verificados | `[EV]` afirmação do vendor; limites `[NV]` | https://crabnebula.dev/cloud/ (2026-12-13) | Média |
| CrabNebula — o que NÃO compra | O serviço **distribui/upload** bundles já construídos ("install its CLI to create a release and upload the Tauri bundles") — não gera a matriz deb/rpm/exe/dmg nem assina por você (leitura da descrição) | `[INF]` sobre `[EV]` | idem Tauri CrabNebula (2026-12-13) | Média |
| OBS (Open Build Service) — o que é | Sistema genérico p/ buildar e distribuir pacotes binários de fontes de forma automática/consistente/reprodutível, p/ várias OS e arquiteturas; build em jail recriado do zero a cada vez, rebuild das dependências; poupa manter instalações de N OS / "compiler farms" | `[EV]` | https://openbuildservice.org/ (2026-12-13) | Alta |
| OBS — esforço que sobra | O trabalho de empacotador (receitas spec/control por distro) continua com o mantenedor; nenhuma receita Tauri/OBS verificada neste eixo | `[NV]` | — (só a página institucional foi lida) | — |
| OBS — escopo | Cobre pacotes de distros Linux (deb/rpm etc.); não cobre exe/dmg/apk — leitura da descrição de escopo | `[INF]` | idem OBS (2026-12-13) | Média |
| Azure Artifact Signing (assinatura Windows gerenciada) | Solução gerenciada de assinatura Microsoft (cert lifecycle automático); tier Basic: 5.000 assinaturas/mês, Premium: 100.000 — página de pricing renderizou preço como `-` na locale acessada | `[EV]` cotas; preço `[NV]` | https://azure.microsoft.com/en-us/pricing/details/artifact-signing/ (2026-12-13) | Alta cotas |
| Apple Developer Program | É programa pago (US$99/ano), não serviço de empacotamento: certificação/notarização continuam etapas do próprio build de dmg | `[EV]` | Tauri sign/macos (2026-12-13) | Alta |

## Custo da inação (evidência separada da escolha)

- Usuário Fedora/RPM: único asset é `.deb` — sem instalador nativo; conversão
  manual/build de fonte é o caminho restante. `[INF]` sobre `release.yml:159-166`.
- Usuário Fedora 44 (Qt 6.11): com o `.deb` atual, o plugin Dolphin
  (build fedora:45/Qt 6.12) não carrega — sintoma é ausência silenciosa de
  emblemas, não erro de instalação do app principal. `[EV-mirror]`
  `qt-kf-matrix-lab/evidence.md:12`.
- Usuário Windows/macOS/Android: nenhum asset; e o código atual nem compila
  em Windows (probe) / tem 1 falha de teste em macOS `--lib` (broker) —
  inação aqui não é só "sem instalador", é "plataforma não-portada".
  `[EV-mirror]` `restricoes-locais.md` F3/F4.
- Manutenção de release: o gate `.deb`-only significa que retries não
  recuperam por formato — um futuro formato faltante ficaria invisível ao
  rerun enquanto o `.deb` existir. `[EV]` `release.yml:39-55`.
- Sem canal de update: distribuição atual é download manual de asset por
  release (upload único no `release.yml:159-166`); nenhum updater/CDN
  configurado no repo (leitura). `[EV]`/`[INF]` — confiança Média.
- Demanda não medida: nenhum dado de download por distro/OS foi coletado
  neste eixo — o tamanho do público afetado pela inação é `[NV]`.

## Gaps

1. Nenhum build rpm/AppImage/Flatpak foi executado neste repo neste eixo —
   esforços acima são leitura de docs primárias + mecânica atual, não spike.
2. Interação Flatpak-sandbox × broker/`.sock` × instalação de plugin no
   file manager do host: não testada (só inferência sobre paths do repo).
3. AppImage: caminho do resource `overlay-payload` a partir do mount
   read-only do AppImage e comportamento sem FUSE no host-alvo: `[NV]`.
4. Preços não confirmados em página primária: Azure Artifact Signing
   (renderizou `-`), certificado OV Windows, cotas do CrabNebula grátis,
   hospedagem Flathub.
5. OBS: nenhuma receita Tauri-in-OBS verificada; esforço de receitas por
   distro não medido.
6. Sinal de demanda (downloads por plataforma/distro, pedidos de rpm):
   não coletado — custo de inação está quantificado só do lado da oferta.
7. Runner images atuais (`ubuntu-latest` = qual base/glibc?) não conferidas
   contra o piso Ubuntu 22.04/Debian 12 do guia Tauri.
