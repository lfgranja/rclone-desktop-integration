# Concept — Instaladores por plataforma a partir do release único

- **Slug**: platform-installers
- **Inputs**: `intake.md` · `research.md` · evidências dos ciclos 147–151

## Opções

### Option A — Matrix incremental, piso honesto (recomendada)
Começar pelo que o job Linux existente já sustenta: o mesmo build gera **deb+rpm** (`--bundles deb,rpm`), com o **plugin Dolphin buildado na imagem mais antiga suportada (fedora:44)** para o artefato carregar em F44 **e** F45, e o **gate de release por formato** (cada asset esperado olhado separadamente; rerun reconstrói só o ausente). AppImage entra como decisão do specify (mesmo job, custo de tamanho/piso glibc medidos na fatia). `.exe`, `.dmg` e `.apk` ficam condicionados às suas pré-condições nomeadas (portabilidade Windows; fix do broker + decisão de assinatura no macOS; projeto P4 no Android), cada um com seu assess/spec quando a pré-condição amadurecer.
- **Appetite**: medium (budget, não estimativa) — 1 job existente + troca de imagem do plugin + gate por formato + probes de instalação por formato.
- **Trade-offs**: Fedora ganha instalador nativo já; o piso glibc/Qt do binário principal continua o do runner Ubuntu atual (declarar no specify); Windows/macOS seguem sem asset até suas fatias.
- **Rabbit holes**: virar a matrix inteira de uma vez (B) antes de provar o rpm; assinar/notarizar sem decisão de custo; perseguir "universal" Linux que não existe como target.
- **O que a derruba**: se o build na base antiga (f44) quebrar o plugin ou o app (símbolos faltantes no caminho inverso) — a matriz do ciclo 149 já provou os dois sentidos de compilação, mas o specify deve reprovar com probe de instalação nas duas imagens.

### Option B — Matrix completa de uma vez
Incluir já `.exe` (NSIS ou MSI), `.dmg` universal e `.apk` na mesma entrega, assumindo portabilidade, assinatura/notarização e projeto Android como parte do escopo.
- **Appetite**: large.
- **Trade-offs**: entrega a promessa inteira num gesto; concentra risco (3 pré-condições grandes em paralelo), custo recorrente potencialmente não-zero (assinaturas) e superfície de falha de release máxima.
- **Rabbit holes**: SmartScreen/Gatekeeper sem reputação, custódia de chave Android, matriz de runners com timeouts TCG/assinatura.
- **O que a derruba**: qualquer pré-condição barrar — Windows hoje **não compila** `[EV]`, macOS tem falha de broker sem causa-raiz `[INF]`, Android não tem projeto `[EV]`. São três assess próprios disfarçados de um.

### Option C — Não fazer (manter `.deb` + build de fonte; opcionalmente AppImage)
Nenhum formato novo; documentar instalação por fonte/conversão.
- **Appetite**: small.
- **Trade-offs**: zero esforço novo; mantém a fricção Fedora (sem rpm nativo) e o plugin quebrado em Qt <6.12 no `.deb` atual — inclusive para quem instala "certo" pelo deb.
- **O que a derruba**: nada técnico — é a linha de base contra a qual A/B se medem (custo da inação nomeado no problem.md).

Recommended option: A

## Fora do shape
- Não inclui: portabilidade Windows (`cfg(unix)`/equivalentes), fix do broker no macOS, decisão de assinatura/notarização (Windows/macOS) ou de custódia de chave (Android), projeto Android/P4, Flatpak/Flathub, AppImage como garantia (decisão do specify), alteração de gates existentes além do escopo por formato do release.

## Assumptions to Validate
- O artefato do plugin buildado em fedora:44 carrega em runtime fedora:45 (forward compat de símbolos Qt) — validar com probe de instalação+`ldd` nas duas imagens no specify.
- O target `rpm` do bundler aceita as declarações de dependência Fedora corretas derivadas do set atual (nomes `qt6-*`/`kf6-*`, não os Debian) — validar com install probe em container limpo F44/F45.
- O gate por formato preserva a idempotência atual (rerun do mesmo SHA não duplica nem perde assets; `--clobber` só onde já existe).
- Custo permanece R$0: job Linux standard + probes, sem larger runners nem assinaturas nesta fatia.
