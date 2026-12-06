# Shape: Integrações de overlay e estado no gerenciador de arquivos

- **Slug**: overlay-integrations
- **Stage**: shape (após `define.md`; antes de `decide.md`)
- **Inputs**: `research.md` (frentes por plataforma + precedentes), `define.md` (goals/non-goals/gates), código local (`OverlayAdapter`, `OverlayDecisionService`, `AppState`, polling do frontend).

## Desenho escolhido (resumo)

```text
rclone RC (loopback, fonte única)
        │
        ▼
StatusSource ──► StatusService ──► PathStatus[] ──► DTO ──► painel (poll 2 s, como hoje)
                        │
                        └─► OverlayDecisionService.plan(statuses, previous, now)
                                   │  (só geração mudou; stale/Unmanaged fora)
                                   ▼
                        OverlayProjection (processo do app)
                        snapshot efêmero, atômico, 0600, com TTL
                                   │
              ┌────────────────────┼─────────────────────┐
              ▼                    ▼                     ▼
     Dolphin (Qt C++ fino)  GNOME python shim      (futuro)
     watcher + cache        watcher thread+cache   FinderSync lê App Group
     getOverlays = O(1)     update = O(1)          idem, sem rede/RC
```

A extensão em cada shell é **descartável e burra**: não conhece RC, contrato, credencial nem relógio de estado; ela só (1) pergunta “este path exato está na projeção vigente?”, (2) responde O(1) e (3) pede repintura quando a projeção muda. Toda inteligência (classificação, frescor, agregação, mapeamento visual) fica no app, que já é o dono da consulta.

## Opções consideradas

| Opção | Pintura | Instalação | Risco principal | Destino |
|---|---|---|---|---|
| A. Painel-only (baseline atual) | — (FR-007) | Nenhuma | Não entrega P2 | **Mantém-se** como degradação honesta em toda plataforma sem mecanismo provado |
| B. Extensão → RC direto | HTTP/auth por arquivo | Plugin em cada shell com segredo | Viola FR-001/VI/VII; jank; N parses | **REJECT** |
| C. Helper CLI spawn por arquivo | 1 processo/pintura | Helper no PATH | Anti-padrão Insync: custo e segfault sob escala | **REJECT** caminho de pintura; helper só como oráculo de teste |
| D. Daemon permanente próprio | O(1) via socket | Serviço/login-item novo | Vida residente, updates, permissões — produto novo | **DEFER** (sem outra razão para residir) |
| E. Socket servido pelo app (Nextcloud-like) | O(1) após push | Sem install extra; conexão persistente por shell | Servidor + reconexão dentro de Dolphin/Nautilus/Explorer; ~45 s de reconexão já vistos no precedente | **Fallback de transporte** se o spike rejeitar arquivo+watcher |
| F. **Projeção efêmera em arquivo (snapshot) + cache/watcher na extensão** | O(1); mudança via watcher→`overlaysChanged`/invalidate | Per-user onde o shell permite (Linux); App Group no macOS futuro | Exceção documentada à leitura literal de “só `Preference` persiste” → exige ADR; precisa TTL rigoroso | **ADAPT — escolhida** |
| G. OS-VFS (CFAPI/File Provider/WinFsp/FUSE próprio) | Quase zero (metadado do SO) | Sync root/domínio/driver; admin ou conta paga | Transfere/hidrata, possui réplica, callbacks permanentes | **REJECT** para este produto (ver `decide.md`) |
| H. `metadata::emblems` (gvfs) como mecanismo principal | Zero por enumeração | Escrita GIO do app/helper sobre metadado do usuário | Persistente, colide com star/emblemas do usuário, refresh fraco; inseguro como “verdade” | **ADAPT só como fallback Thunar/PCManFM** (opt-in, ver abaixo) |

## A projeção (o único artefato novo no processo do app)

### Geração

1. O poll existente continua sendo o único relógio: o frontend chama `query_status` a cada 2 s e o backend consulta a fonte **uma vez por ciclo** (como hoje). Não nasce consulta nova por causa de overlay.
2. Ao fim de cada `AppState::query`, o resultado `Vec<PathStatus>` alimenta `OverlayDecisionService.plan(statuses, previous_decisions, now_ms)`. O serviço emite só o que mudou de `source_generation` — esse **diff** serve para invalidação/repintura nos shells, mas **não** é o que se escreve: a projeção publica o **snapshot completo retido** a cada ciclo bem-sucedido, renovando `generatedAtMs`/`expiresAtMs` (é a renovação, não o diff, que mantém badges inalterados vivos dentro do TTL).
3. Um `OverlayProjection` em memória (no `AppState`, atrás do `OverlayAdapter` quando houver) retém `previous_decisions` + o mapa `path → (badgeVisual, state, generation, observed_at)` vigente e publica o snapshot resultante. **Evicção**: path ausente dos `PathStatus` do ciclo corrente — ou presente como `Unmanaged`/`stale`/futuro, portanto sem decisão corrente — sai do mapa retido já na publicação seguinte (sua repintura vem do diff de remoção); nada sobrevive por inércia além de um ciclo. Hoje o backend não retém nada entre queries (`StatusService` é construído por chamada, `[EV]` `state.rs:354-363`); reter **derivados em memória do processo** não é persistir estado operacional — é o mesmo ciclo de vida do app. Nenhuma chave nova entra no `Preference` (as 6 atuais bastam; `overlay_enabled` já existe).

### Transporte e formato (Linux do piloto)

- **Local**: `$XDG_RUNTIME_DIR/rclone-desktop-integration/overlay-projection.json` (tmpfs do usuário; morre no logout). Diretório `0700`, arquivo `0600`, escrita atômica tmp+rename no mesmo diretório (leitor nunca vê JSON parcial). Sem `XDG_RUNTIME_DIR`, o piloto **não publica** (reporta indisponível) em vez de cair para cache persistente escondido.
- **Schema** (versionado; exemplo de forma, não de valores):

```json
{
  "schemaVersion": 1,
  "generatedAtMs": 1765000000000,
  "expiresAtMs": 1765000005000,
  "generation": 1234,
  "roots": ["/mnt/rclone"],
  "entries": [
    { "path": "subdir/gamma.txt", "badge": "syncing", "state": "Uploading", "generation": 1234 }
  ]
}
```

  Sem `percentage` no piloto (ícone não carrega número; o percentual continua no painel e no oráculo de diagnóstico). Sem remote, sem endpoint, sem credencial, sem config — só paths gerenciados já classificados. Paths relativos aos roots evitam vazar estrutura fora do mount e reduzem o arquivo; a extensão resolve contra o URL recebido.
- **TTL**: `expiresAtMs = generatedAtMs + 5_000` (≥2 ciclos de poll de 2 s, ≤ limiar do SC-001), **renovado a cada publicação** (snapshot completo, item 2 da Geração). Leitor trata `now > expiresAtMs`, arquivo ausente ou `generation` regressiva como **NOP** (sem emblema), nunca como último estado. Ao sair, o app remove o arquivo se conseguir; mesmo sem remover, o TTL neutraliza.
- **Normalização**: chaves comparadas como path limpo (sem `.`/`..` duplicado); no macOS futuro, normalização NFC antes do lookup (lição Nextcloud `[EXT]`). Symlink já foi resolvido na classificação do domínio: o que está na projeção é, por construção, gerenciado (FR-014/FR-015).

### Vocabulário visual do piloto (6 famílias, sem mudar o domínio)

O domínio continua emitindo os 9 `BadgeKind`; o **mapeamento visual** é responsabilidade do adaptador de projeção (infra), para shell nenhum precisar conhecer os 10 estados:

| Badge visual | Estados canônicos | Ícone sugerido | Nota |
|---|---|---|---|
| `ok` | `LocalAvailable` | check | Estável; some com a projeção |
| `remote` | `RemoteOnly` | nuvem | “Só existe no remoto” |
| `partial` | `Partial` | meio-preenchido | ≠ remoto, ≠ erro |
| `syncing` | `PendingUpload`, `Uploading` | setas de sync | Percentual **só** no painel |
| `error` | `Error` | alerta/X | Precedência máxima na pasta |
| `unavailable` | `Unavailable`, `Disconnected`, `CacheRestarting` | cinza/outline | Estado *observado* indisponível — distinto de projeção vencida (NOP) |
| *(nenhum)* | `Unmanaged`, projeção vencida/ausente | — | Fora do mount ou sem verdade vigente: silêncio |

**Agregação de pasta** (calculada na ingestão do poll, incluída como entrada da pasta quando o shell não consultou a pasta como path): precedência `error > syncing > unavailable > partial > remote > ok`; `Unmanaged`/ignorado **não contamina** o pai (regra Nextcloud `[EXT]`); symlink para fora nunca entra. Se o shell perguntar pela pasta e ela tiver decisão própria mais nova, a decisão própria vence a agregada.

### Segurança da projeção

- Arquivo do *mesmo usuário*, `0600`, fora do mount-root (Figura: nunca dentro de uma pasta que o rclone serve — um snapshot dentro do VFS viraria arquivo do remote).
- Conteúdo = estado derivado já exibido no painel; mesmo assim, tratado como sensível por conter hábitos de uso: sem log de conteúdo, sem nome de remote, sem endpoint.
- A extensão valida prefixo contra `roots` antes do lookup (barato, lexical) mas a barreira real é a inclusão prévia na projeção pelo classificador do domínio.

## Adaptadores por plataforma (forma, não código)

### Dolphin (piloto)

- Plugin Qt6/C++ `KOverlayIconPlugin` (namespace `kf6/overlayicon`), **um** objeto com `QFileSystemWatcher` no snapshot + `QHash<QString,QString>` path→badge; em mudança, diff e `overlaysChanged(url)` só para URLs alterados (debounce ~250 ms para não repintar em rajada). `getOverlays` = *short-circuit* por `roots` + lookup O(1); zero I/O, zero socket, zero RC.
- Ícones: conjunto hicolor `rclone-desktop-integration` instalado por usuário (`~/.local/share/icons/hicolor/.../apps/`) com os 6 nomes acima; o plugin pede por nome, o tema resolve.
- Instalação do spike: `.so` no caminho de busca do Qt do usuário + reinício do Dolphin; o instalador do spike **não** promete funcionar em toda distro — ele *detecta* (sonda de `libraryPaths` efetivos) e reporta onde pousou. Coexistência com `dolphin-plugins` é critério de aceite (`define.md` item 2), não esperança.

### Nautilus/Nemo/Caja (segunda leva Linux)

- Um shim Python por namespace (mesmo arquivo-fonte gerado por substituição `Nautilus↔Nemo↔Caja`, como o Nextcloud), formato API 4.0 (`*args`, sem widgets GTK). `update_file_info` faz apenas: resolve o path local, confere prefixo, consulta o dict em memória alimentado por uma *thread*/*Gio.FileMonitor* sobre o snapshot; `add_emblem("rclone-desktop-integration-<badge>")` em hit, nada em miss. `invalidate_extension_info()` só na transição real (com guarda anti-loop tipo `skipNextUpdate`).
- A thread de monitoramento é o ponto frágil (crash derruba o gerenciador): código mínimo, sem rede/RC, e *toggle* de emergência documentado (remover/renomear o `.py` + reiniciar o FM restaura o baseline).
- Ícones `emblem-...` no tema hicolor do usuário, `gtk-update-icon-cache`; ausência de `python3-nautilus`/`nemo-python`/`python3-caja` apenas orienta a instalação do pacote da distro (único sudo do fluxo, e é do hospedeiro, não da extensão).

### Thunar/PCManFM(-Qt) (fallback, não paridade)

- Sem API: o app (não o gerenciador) escreve `metadata::emblems` via GIO **somente na transição** de estado de um path visível, lendo-modificando-preservando emblemas/star pré-existentes do usuário e prefixando os nossos (`rclone-desktop-integration-<badge>`); na desativação/desinstalação, remove exatamente os nossos. Opt-in explícito na UI (“escreve metadados locais do gvfs”), porque persiste no banco do `gvfsd-metadata` além do processo.
- Declarado como degradação elegante: Thunar/PCManFM podem precisar de refresh manual (F5) e o `touch` forçante usado pelo `nemo-emblems` oficial está **proibido** (read-only). Custom actions (UCA/file-manager-actions) servem, no máximo, para um item de menu “mostrar no painel” — nunca para emblema.

### Windows/macOS/Android/iOS (desenho futuro, sem código neste ciclo)

- **Windows**: nenhum desenho entra em `shape` executável agora; o único retomável seria handler COM único + named-pipe/cache (padrão Nextcloud/Seafile), com instalador HKLM assinado — custo que `decide.md` recusa hoje. CFAPI não tem desenho compatível com read-only.
- **macOS**: retomável só como FinderSync badge-only lendo o **mesmo schema** de snapshot, agora no container do App Group (a appex não lê `XDG_RUNTIME_DIR`); normalização NFC; menu contextual fora do MVP e sempre read-only (“mostrar detalhes” validando o path dentro do root).
- **Android**: `DocumentsProvider` consome o estado canônico por uma ponte própria (app Kotlin separado, precedente `librclone` do RSAF `[EXT]`), com `EXTRA_LOADING` onde a consulta exceder o orçamento de UI; nada de overlay de desktop, nada de mount.
- **iOS**: sem desenho — depende de backend/conta (ver `decide.md`).

## Portas e arquivos (intenção; sem editar código neste assess)

- Domínio **inalterado**: `OverlayAdapter::apply` continua sendo a porta; `OverlayDecisionService` continua puro. O mapeamento `BadgeKind → badgeVisual` e a agregação são funções puras novas em infra (testáveis com proptest: totalidade sobre os 9 badges, precedência de pasta, TTL ⇒ NOP), não no domínio — o domínio não deve conhecer vocabulário de ícone.
- Infra: `libs/infra/src/overlays/projection.rs` (publicador do snapshot: diff por geração, escrita atômica `0600`, TTL, sem segredo) ao lado de `capability.rs` (detecção honesta por plataforma para o FR-007). O plugin Qt e os shims Python moram **fora** dos crates Rust (precedente Nextcloud: `shell_integration/`), com instaladores por usuário versionados no repo.
- Tauri: `AppState` passa a reter `previous_decisions`/projeção e a publicar após cada `query`; `COMPILED_OVERLAY_ADAPTERS` só deixa de ser vazio quando um adaptador estiver **compilado e detectável** naquela plataforma (FR-007 continua honesto até lá). Nenhum comando novo expõe path arbitrário ao shell: a projeção é endereço local do filesystem, não IPC Tauri.
- ADR prévio obrigatório: **ADR-0005 “Projeção efêmera de overlay”** registrando por que um arquivo derivado fora do `Preference` não viola a constituição VII (não é estado operacional persistido nem duplicação: é cache descartável com TTL, reconstruível a cada poll, sem segredo). Sem ADR, sem implementação.

## Sequência de introdução (spike → produto)

1. **ADR-0005** + testes de propriedade do mapeamento/agregação/TTL (RED primeiro, como manda a constituição II).
2. **Publicador Rust** do snapshot + oráculo CLI de diagnóstico (lê a projeção e imprime o badge de um path — substitui qualquer “helper por arquivo” no caminho de pintura).
3. **Plugin Dolphin do spike** + ícones + instalador por usuário/detector de `libraryPaths`; gates de `define.md` medidos em distros reais.
4. Se o spike falhar em instalação/coexistência, **parar** e registrar: o fallback (socket) só entra com o motivo medido, não por preferência teórica.
5. **Shims GNOME-family** (um arquivo, três namespaces) reusando o mesmo publicador; crash/Flatpak nomeados como riscos aceitos ou bloqueios, conforme a medição.
6. **Fallback gvfs** para Thunar/PCManFM, opt-in, com limpeza provada por teste de transição.
7. Só então revisitar Windows/macOS (com sponsor/custo) e Android (story P4 própria, com emulador/dispositivo).

## O que este `shape` recusa explicitamente

Consulta síncrona por pintura em qualquer shell; extensão com credencial ou cliente RC embutido; estado codificado no nome do arquivo; `touch` para forçar refresh; socket novo por chamada; corrida por slots HKLM; sync-root/domínio órfão após exit; daemon permanente “só para badge”; e qualquer mecanismo que precise transferir arquivo para pintar um ícone.
