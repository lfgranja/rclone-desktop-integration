# Sources — eixo: descoberta de capacidades (`rc/list`, `fsinfo`)

- **Pergunta decisória**: que evidência separa `go` de `defer/kill` para o app adaptar a UI ao que o daemon conectado realmente expõe?
- **Executado por**: subagente de pesquisa (evidência apenas; síntese no research.md), 2026-12-20.
- **Selos**: `[EV]` = docs/código/medição citados; `[NV]` = não confirmado.

## Resposta decisiva

O que separa é se o app precisa falar com daemons heterogêneos **e** se existe sonda barata e autoritativa (`rc/list`) combinada com uma por backend (`fsinfo`). Ambos são verdadeiros e medíveis: `go` no menor slice; o que segura parte do escopo é a confiabilidade de `fsinfo` (o parser do app não lê o shape real).

## (1) `rc/list` `[EV]`

- Registro `Registry.List()` ordenado; resposta `{"commands":[...]}` com `Path`, `Title`, `Help`, `NoAuth`, `NeedsRequest`, `NeedsResponse`.
- **Medido** (v1.76.1): 97 métodos, **79.206 bytes** (~59 KB de `Help`); `operations/fsinfo`, `operations/about`, `operations/publiclink`, `vfs/refresh`, `core/version` presentes; `vfs/file-status` **ausente**.
- `NoAuth=true`; não instancia backend, não abre config, sem rede além da requisição.
- Custo de cliente: 1 round-trip + ~80 KB descartáveis (só `Path` importa).

## (2) `fsinfo` por remote `[EV]`

Resposta real para `fs=/tmp`: `Features` (mapa nome→bool, 52 chaves, 21 true no local), `Hashes` (14), `MetadataInfo`, `Name`, `Root`, `String`, `Precision`.
- **Instancia o backend** (`rc.GetFs`): pode custar config/token; remote inexistente → 500 `didn't find section in config file`.
- 3.294 bytes no local; por fs instanciado (remote+raiz), não do daemon.
- Desde v1.76.1 `operations/fsinfo` tem `AuthRequired` (CVE-2026-41179, backend instantiation); medido `NoAuth=false` [S2][S7]; advisory [NV].

## (3) Mapear método→capacidade sem mentir

- **Tabela estática no domínio**: `capacidade → métodos exigidos + features fsinfo + texto de motivo`.
- Avaliação em ordem, **tri-estado** (`Supported | Unsupported | Unknown`), nunca booleano: método ausente ⇒ Unsupported definitivo; `fsinfo` ausente ⇒ Unknown; feature false ⇒ Unsupported por fs; true ⇒ Supported; falha ⇒ Unknown.
- UI: esconder só o Unsupported de daemon; desabilitar com motivo visível para Unsupported de backend ou Unknown; habilitar só o provado.
- Presença de método ≠ ação utilizável (ex.: `vfs/refresh` exige VFS); capacidade exige o conjunto.
- Nunca sondar no caminho do menu (spec 005 FR-005); matriz na partida do broker, no REFRESH e por TTL.
- `rc/noop` é o discriminador barato: noop 200 + alvo 404 ⇒ método ausente; noop falha ⇒ transporte/daemon.

## (4) Cache e invalidação `[EV]`

- `rc/list`: chave (endpoint, geração de conexão, contrato), vida da sessão; registro é append-only em runtime; invalida em reconexão/restart/troca de endpoint/credencial/contrato.
- `fsinfo`: chave `fs`, TTL 300 s (como `about_cache` e `CapabilityCache`); invalida em `config/create|update|delete`, mount/unmount, REFRESH, reconexão.
- Nunca cachear falha como "unsupported" (guardar `Err` separado de `false`); não persistir em disco entre sessões; single-flight por chave.

## (5) Opções

A só `rc/list` + tabela de métodos (menor slice) · B duas camadas `rc/list` × `fsinfo` (matriz tri-state) · C lazy por superfície (viola "nunca sondar no menu" sem prefetch) · D matriz estática por versão (mente por backend) · E reativa por erro (o primeiro clique falha - estado atual).
Recomendação: **B**, entregue como **A** primeiro, com **D** como fallback quando a sonda falhar; **E** não substitui A.

## (6) Riscos `[EV]`

- **Casing `Features` vs `features`**: o parser do app (`http_client.rs:706-717`) procura `"features"` minúsculo; o daemon 1.76.1 devolve `"Features"`. Todo gate de `fsinfo` lê `false` no upstream (falha fechada, mas mente por omissão). As fixtures de teste usam minúsculo. Shape do fork `[NV]`. Correção: aceitar ambos e capturar fixture real.
- Fork/upstream divergem; `fsinfo` instancia backend; sonda falha ≠ nada suportado; 404 ambíguo (classificar pelo corpo JSON); `rc/list` expõe métodos perigosos (presença nunca habilita UI); versão antiga; cache obsoleto sem geração.

## (7) Fontes

| # | Título | URL | Data |
|---|---|---|---|
| S1 | RC docs (`rc/list`, `operations/fsinfo`, `rc/noop`) | https://rclone.org/rc/ | acesso 2026-12-20 |
| S2 | Changelog v1.76.1 (`AuthRequired` em fsinfo, CVE-2026-41179) | https://rclone.org/changelog/ | v1.76.1 de 2026-12-09 |
| S3 | `fs/rc/registry.go` | https://raw.githubusercontent.com/rclone/rclone/master/fs/rc/registry.go | master 2026-12-20 |
| S4 | `fs/rc/rcserver/rcserver.go` | https://raw.githubusercontent.com/rclone/rclone/master/fs/rc/rcserver/rcserver.go | master 2026-12-20 |
| S5 | `fs/operations/operations.go`, `fs/features.go` | https://raw.githubusercontent.com/rclone/rclone/master/fs/operations/operations.go | master 2026-12-20 |
| S6 | Overview (features/hash por backend) | https://rclone.org/overview/ | acesso 2026-12-20 |
| S7 | Medição local: rclone v1.76.1 (`rc/list` loopback, `operations/fsinfo fs=/tmp`, 404 efêmero) | binário local | 2026-12-20 |
| S8 | `rc-capabilities/intake.md` | repo | 2026-12-20 |
| S9 | feature-scan `research.md`/`sources/rclone-capabilities.md` | repo | 2026-12-20 |
| S10 | Cloud probe (sem `vfs/file-status` no stock) | `docs/media/cloud-probe/01-probe.html` | 2026-12-16 |
| S11 | Repo (read-only): `http_client.rs`, `broker.rs`, fixtures | repo local | 2026-12-20 |
| S12 | Advisory GHSA-jfwf-28xr-xw6q | https://github.com/rclone/rclone/security/advisories/GHSA-jfwf-28xr-xw6q | `[NV]` |
| S13 | Issue #8779 | https://github.com/rclone/rclone/issues/8779 | `[NV]` |
