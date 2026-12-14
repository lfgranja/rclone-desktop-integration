# Eixo: demanda-observada — assess `platform-installers`

## Axis question

Decisional question: Is there OBSERVABLE demand/behavior (not declared wish) for per-platform installers (.rpm for Fedora users, .exe Windows, .dmg macOS, .apk Android) of a Tauri desktop app like this rclone GUI, separable from the operator's stated desire? What would separate go from kill on demand grounds?

Pergunta do eixo (restrita a este arquivo): existe comportamento observável — downloads, pedidos de terceiros identificáveis, instalações relatadas por não-operadores — que sustente demanda por instaladores por plataforma **deste** app, separado do desejo declarado do operador registrado em `.specify/assessments/platform-installers/intake.md:12-14,24`? Este arquivo só produz evidência; não decide.

Método/escopo: acesso em 2026-12-13 a páginas públicas do GitHub (releases, issues, contagens de download de assets) e à documentação oficial do Tauri; arquivos do repo citados por `path:line`. Contagens de download são `download_count` de assets do GitHub no momento do acesso (acumulado desde a publicação de cada release, sem normalização temporal, sem distinguir operador/bots/usuários). Selos: `[EV]` observação primária direta; `[INF]` inferência de transferência; `[NV]` não verificado/ausência no escopo buscado.

## Findings

### F1 — Neste repo, nenhum pedido externo por instalador não-.deb foi encontrado no índice público de issues em 2026-12-13 `[EV]`, confiança: high (para o resultado da busca); medium (como prova de ausência total)

- Claim: a busca pública retorna 142 issues no total e **0 issues de autor ≠ operador** (`lfgranja`); o único item não-operador (`-author:lfgranja`, issues+PRs) é bot de documentação. Buscas por termo dentro do repo: `apk`=0, `rpm`=8, `dmg`=3 — os hits de `rpm`/`dmg`/`windows`/`macos`/`installer` são issues do próprio operador (ex.: #82 "Create Packaging and Distribution Strategy", #93 "Create Windows and macOS Distribution Strategy", #79 "Implement Cross-Platform GUI Support", #515 matriz Qt/KF em Fedora), todas com corpo de estratégia/tarefa interna.
- Sources (≥2 independentes):
  1. "Issues · lfgranja/rclone-desktop-integration" — busca pública `type:issue` e `-author:lfgranja` (142 total; 0 autor não-operador) — https://github.com/lfgranja/rclone-desktop-integration/issues — acesso 2026-12-13 `[EV]`.
  2. "Create Packaging and Distribution Strategy · Issue #82" (autor `lfgranja`, 0 comentários) — https://github.com/lfgranja/rclone-desktop-integration/issues/82 — acesso 2026-12-13 `[EV]`; idem #93 — https://github.com/lfgranja/rclone-desktop-integration/issues/93 — acesso 2026-12-13 `[EV]`.
  3. Corroboração interna: o único formato publicado hoje é `.deb` — `apps/desktop/src-tauri/tauri.conf.json:30` (`"targets": ["deb"]`) e `.github/workflows/release.yml:166` (upload só de `bundle/deb/*.deb`), ou seja, hoje nem existe asset `.rpm`/`.exe`/`.dmg`/`.apk` cujos downloads pudessem ser observados `[EV]`.

### F2 — O comportamento observável existente (uso do `.deb` atual) é real porém mínimo: 7 downloads somados em 3 releases com asset `[EV]`, confiança: high

- Claim: assets publicados e respectivos `download_count` em 2026-12-13: `v0.0.5-alpha` `.deb`=2, `v0.0.4-alpha` `.deb`=3, `v0.0.3-alpha` `.deb`=2 (total 7). Repositório com 2 stars e 0 forks na mesma data. As duas releases anteriores (`v0.0.2-alpha`, `v0.0.1-alpha`) não têm assets. Isso é comportamento (download), mas em volume de unidades — compatível com o próprio operador/inspeções, sem fonte que distinga quem baixou `[NV]` quanto à identidade.
- Sources:
  1. "Release v0.0.5-alpha · lfgranja/rclone-desktop-integration" (asset `.deb`, download_count=2 via API de releases do GitHub) — https://github.com/lfgranja/rclone-desktop-integration/releases/tag/v0.0.5-alpha — acesso 2026-12-13 `[EV]`; idem v0.0.4-alpha (=3) — https://github.com/lfgranja/rclone-desktop-integration/releases/tag/v0.0.4-alpha e v0.0.3-alpha (=2) — https://github.com/lfgranja/rclone-desktop-integration/releases/tag/v0.0.3-alpha.
  2. "lfgranja/rclone-desktop-integration" (stars=2, forks=0) — https://github.com/lfgranja/rclone-desktop-integration — acesso 2026-12-13 `[EV]`.
  3. Interno: `ROADMAP.md:91` registra apenas o `.deb` da `v0.0.4-alpha` como asset publicado e inspecionado (run 49048840390) `[EV]`.

### F3 — Um GUI rclone comparável e maduro (RcloneBrowser) exibe demanda comportamental ampla por binários por plataforma `[EV]`; a transferência para este app é `[INF]`, confiança: high (contagens) / medium (transferência)

- Claim: na release `1.8.0` do RcloneBrowser (GUI rclone pré-existente, repo de 2019, 2965 stars/264 forks em 2026-12-13), os downloads acumulados por asset são: Linux AppImage x86_64=439.104 (i386=3.015, armhf=1.630), Windows `.exe` 64-bit=106.643 (32-bit=12.996), macOS `.dmg`=22.656. Ou seja, instaladores/binários por plataforma são o canal pelo qual usuários desse tipo de ferramenta GUI de fato baixam o produto — comportamento, não pedido declarado. Não há asset `.apk`/Android nessa release.
- Sources:
  1. "Release 1.8.0 · kapitainsky/RcloneBrowser" (assets e download_counts acima) — https://github.com/kapitainsky/RcloneBrowser/releases/tag/1.8.0 — acesso 2026-12-13 `[EV]`.
  2. "kapitainsky/RcloneBrowser" (stars=2965, forks=264, created 2019-08-21) — https://github.com/kapitainsky/RcloneBrowser — acesso 2026-12-13 `[EV]` (independente por endpoint/recurso do GitHub; mede maturidade prévia à release).
- Nota de transferência `[INF]`: longevidade (desde 2019), ausência de signing/notarização comparável e categoria (Qt/C++ vs Tauri) diferem deste app; as contagens provam demanda por *aquele* GUI rclone multi-plataforma, não por este.

### F4 — Na distribuição oficial do próprio rclone, o canal `.rpm` tem uso real, porém ~1% do volume do `.deb` (amd64) `[EV]`; interpretação causal `[INF]`, confiança: high (contagens) / medium (interpretação)

- Claim: nas releases `v1.74.4`–`v1.76.1` do rclone, `linux-amd64.rpm` soma 648–1.051 downloads por release contra 63.332–107.741 do `linux-amd64.deb` (razão `.rpm`/`.deb` ≈ 0,7%–1,8%; em `v1.76.1`: 161 vs 9.095, mas esta é a mais recente e menos acumulada). Há, portanto, comportamento observável de download de `.rpm` no ecossistema rclone — e ele é duas ordens de magnitude menor que o do `.deb` nesses canais oficiais.
- Sources:
  1. "Release v1.76.1 · rclone/rclone" (deb=9.095; rpm=161; windows-amd64.zip=22.545; osx-arm64.zip=1.359) — https://github.com/rclone/rclone/releases/tag/v1.76.1 — acesso 2026-12-13 `[EV]`.
  2. Releases `v1.74.4`–`v1.76.0` (pares deb/rpm acima) — https://github.com/rclone/rclone/releases — acesso 2026-12-13 `[EV]` (série de 6 releases, mesma direção).
- Ressalvas `[INF]`/`[NV]`: proeminência/instruções de download podem enviesar o canal; usuários Fedora podem instalar por `dnf`/COPR/repo fora do asset do GitHub (não contado); participação Fedora na base rclone não é medida por estas fontes.

### F5 — A documentação oficial do Tauri trata instalador por plataforma como rota padrão de distribuição (capacidade/fornecimento, não demanda) `[EV]` para a capacidade; inferir demanda disso é `[INF]` low

- Claim: o Tauri documenta, por plataforma: Windows via `.msi` (WiX, só construível no Windows) ou `-setup.exe` NSIS (com cross-compilation mostrada); macOS via bundle + `.dmg` (inclui páginas de signing/notarização); Linux via `.deb`, `.rpm` e AppImage como páginas próprias. Isso evidencia que formato nativo por SO é o mecanismo esperado do ecossistema — não quantifica quantos usuários finais deste app os querem.
- Sources:
  1. "Windows Installer | Tauri" ("distributed as Microsoft Installers (.msi files) using the WiX Toolset v3 or as setup executables (-setup.exe files) using NSIS"; ".msi installers can only be created on Windows") — https://v2.tauri.app/distribute/windows-installer/ — acesso 2026-12-13 `[EV]`.
  2. "DMG | Tauri" ("The DMG (Apple Disk Image) format is a common macOS installer file… run the tauri build command in a Mac computer") — https://v2.tauri.app/distribute/dmg/ — acesso 2026-12-13 `[EV]`; "RPM | Tauri" (build/assinatura de `.rpm`, ex. `tauri-app-0.0.0-1.x86_64.rpm`) — https://v2.tauri.app/distribute/rpm/ — acesso 2026-12-13 `[EV]`; "Debian | Tauri" — https://v2.tauri.app/distribute/debian/ — acesso 2026-12-13 `[EV]`; "AppImage | Tauri" — https://v2.tauri.app/distribute/appimage/ — acesso 2026-12-13 `[EV]`.

### F6 — A fricção de instalação documentada neste repo é evidência de laboratório do operador, não relato de usuário externo `[EV]`; generalizar para usuários Fedora externos é `[INF]` medium/low

- Claim: o achado concreto de fricção Fedora (artefato construído em fedora:45 exige Qt ≥6.12 em runtime; matriz fedora:44/45 no ciclo 149; venue win/mac no ciclo 150) foi produzido pelo operador em labs, com issue e comentários também do operador — nenhum instalador externo relatando falha/sucesso entrou no registro. O repo declara explicitamente `Explorer (Windows) e Finder Sync (macOS): 0%` e `dual-platform ~40%` só no Linux; a definição de pronto multiplataforma de 4 plataformas está em `ROADMAP.md:116` como **intenção** ("O projeto estará completo quando: P1–P4 funcionarem nas quatro plataformas…"), não como demanda observada.
- Sources:
  1. `ROADMAP.md:36` (matriz fedora:44/45, achado Qt ≥6.12) e `ROADMAP.md:40,77,88` (runtime win/mac/Android pendente; `sun_path` macOS `[INF]`) — `[EV]` (repo file).
  2. "feat(lab): Qt/KF cross-version build matrix over two Fedora containers · Issue #515" (autor e 3 comentários, todos `lfgranja`, 2026-12-13) — https://github.com/lfgranja/rclone-desktop-integration/issues/515 — acesso 2026-12-13 `[EV]`. Corroboração: `OBJETIVO.md:74` (Explorer/Finder 0%; incompatibilidade `Qt_6.12` registrada) `[EV]`.

### F7 — Para `.apk`/Android, nenhuma demanda observável separada foi encontrada no escopo buscado `[NV]`; confiança: medium

- Claim: (i) busca `apk` no repo = 0 (F1); (ii) P4 está a 0% — sem projeto Android, só venue de emulador que "ships no Android code"; (iii) nem o GUI rclone comparável (RcloneBrowser 1.8.0) nem a release mais recente do rclone publicam asset Android/`apk`. Não se encontrou, nas fontes permitidas, download/pedido externo por um `.apk` de GUI rclone Tauri.
- Sources:
  1. `ROADMAP.md:39` e `ROADMAP.md:83-84` (P4 0%; venue de emulador, toolchain inexistente); `.github/workflows/android-emulator-probe.yml:1-4` ("ships no Android code") — `[EV]` (repo files).
  2. "Release 1.8.0 · kapitainsky/RcloneBrowser" (assets: AppImage/.exe/.dmg, sem Android) — https://github.com/kapitainsky/RcloneBrowser/releases/tag/1.8.0 — acesso 2026-12-13 `[EV]`; "Release v1.76.1 · rclone/rclone" (nenhum asset `android` na release) — https://github.com/rclone/rclone/releases/tag/v1.76.1 — acesso 2026-12-13 `[EV]`.

## Evidence-against (contra a existência de demanda externa observável por instaladores por plataforma *deste* app, em 2026-12-13)

- **Zero autores de issue não-operadores** no índice público (142 issues, todos do operador; único item externo é bot) — F1 `[EV]`.
- **Volume de adoção atual em unidades**: 7 downloads de `.deb` somados, 2 stars, 0 forks — F2 `[EV]`. Não há base observável da qual derivar demanda proporcional por SO.
- **Issues de estratégia de distribuição não atraíram resposta**: #82, #93 e #79 com 0 comentários; comentários humanos externos existentes nos primeiros 100 comentários são sobre documentação ("Can I work on the Documentation?", issue #62, autor `Dev-GA-Arjun`) e sobre APIs de acessibilidade para teste cross-platform (issue #91, autor `m13v`) — nenhum sobre instalador/formato `[EV]` (https://github.com/lfgranja/rclone-desktop-integration/issues/62 e …/issues/91, acesso 2026-12-13).
- **No ecossistema rclone, o canal `.rpm` oficial é residual** frente ao `.deb` (≈0,7%–1,8% amd64 por release) — F4 `[EV]` para contagens; a leitura "logo a demanda `.rpm` deste app seria residual" é `[INF]` medium.
- **Android**: comparáveis rclone (GUI e upstream) não distribuem `.apk`/binário Android nas releases examinadas — F7 `[EV]` no escopo.
- **Docs do Tauri não são evidência de demanda**: são evidência de capacidade/convenção de distribuição — F5 `[EV]` capacidade / `[INF]` low se lidas como demanda.
- **Intenção declarada ≠ demanda**: `ROADMAP.md:116` (definição de pronto em 4 plataformas) e `intake.md:12-24` (pedido do operador) são declarações; nenhum dos dois registra pedido, download ou instalação por terceiros `[EV]`.
- **Ausência de telemetria por desenho**: `OBJETIVO.md:60` ("Não terá … telemetria de usuário final") — não existe série de uso por SO neste produto que pudesse confirmar demanda `[EV]` (repo file).

## Gaps — o que falta observar e o que separaria as hipóteses (sem veredito)

Sinais observáveis que, se registrados, mudariam a classificação deste eixo de `[NV]` para `[EV]` em qualquer direção (critérios descritivos, não uma decisão):

1. **Pedido de terceiro identificável por formato**: ≥1 issue/discussão de conta distinta do operador (e não-bot) pedindo `.rpm` com detalhe de ambiente (ex.: Fedora 44, Qt 6.11, erro de símbolo/versão ao executar o artefato atual) — hoje 0 (F1). Contaria como demanda declarada de terceiro; ainda não é comportamento.
2. **Comportamento de download por formato, com janela definida**: publicar um asset experimental (qualquer formato) e observar `download_count` em janela comparável à do `.deb` atual (hoje: base de 2–3 downloads/release), normalizando tempo desde a publicação e excluindo downloads do próprio mantenedor quando identificáveis. Sem janela/normalização, contagens entre releases de idades distintas não separam demanda de acumulação (cf. F4, onde o recency explica parte da diferença).
3. **Instalação relatada por não-operador**: relato reproduzível de instalação limpa (ou de falha) de um artefato por plataforma em máquina de terceiro — distinto dos labs do operador (#515, ciclo 149), que provam viabilidade/fricção técnica, não demanda (F6).
4. **Para `.exe`/`.dmg` especificamente**: qualquer download/pedido externo pressupõe antes as pernas de portabilidade hoje a 0% (`OBJETIVO.md:74,96`; broker `sun_path` macOS `[INF]`, `ROADMAP.md:40`) — demanda observável por esses formatos não pode ser medida enquanto não existir asset; hoje ela é estruturalmente `[NV]`, não zero provado.
5. **Para `.apk`**: pré-requisito observável seria a existência do P4 (hoje inexistente, F7); sem app Android, não há canal para observar demanda — `[NV]` por construção, não evidência de ausência de interesse no abstrato.
6. **Base instalada por SO desconhecida**: não há telemetria (`OBJETIVO.md:60`) nem censo de usuários Fedora/Windows/macOS deste app; logo, mesmo downloads futuros não permitem estimar *fração* da base por plataforma sem denominador declarado `[NV]`.
7. **Limites das fontes usadas**: `download_count` do GitHub não distingue operador/CI/bot/usuário final, não mede instalação bem-sucedida nem uso contínuo, e acumula com o tempo; buscas de issues dependem do índice do GitHub na data de acesso. Ausência encontrada em 2026-12-13 não prova ausência em canais não públicos (chat, e-mail, fóruns rclone) — nenhum desses canais foi acessado por estar fora da allow-list `[NV]`.
