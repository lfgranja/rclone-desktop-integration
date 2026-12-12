# Idea Research: Python/C++ obrigatórios nos plugins de shell?

- **Slug**: shell-plugin-languages
- **Created**: 2026-12-12
- **Evidence confidence (overall)**: high — contratos de loader/ABI primários nos dois ecossistemas; negativos de bindings escopados declarados

## Camada por eixo (pergunta + destino dos NCs)

Pergunta decisória: **que evidência separa `go` de `kill`/`needs-clarification`?** Critério: se algum caminho Rust (ou sem-plugin) cobrir emblemas+ações nas duas famílias com ABI mantida e entrega por usuário preservada, há `go` para unificar; se cada família só admite seu mecanismo nativo, o veredito é manter+documentar. 4 eixos, 1 subagente cada, síntese do orquestrador.

| Eixo | NC-1 (Rust viável?) | NC-2 (objetivo/custo) | NC-3 (sem plugin?) |
|---|---|---|---|
| `gnome-rust` | respondida com fonte (não p/ Nautilus 4) | — | respondida (scripts ≠ emblemas) |
| `kde-cpp` | respondida com fonte (não hoje) | — | respondida (servicemenus ≠ emblemas/gating) |
| `repo-inventory` | local respondido | custo local respondido; objetivo segue ao decide | local respondido |
| `no-plugin-alternatives` | — | — | respondida com fonte **[NV] runtime** |

### Registro de claims (só as carregáveis)

| ID | Afirmação carregável | Selo/confiança | Destino |
|---|---|---|---|
| CL-01 | Nautilus/Nemo/Caja têm loader nativo `.so` C (`*_module_initialize/list_types/shutdown`) **além** do loader Python — Python não é o único caminho suportado | `[INF]` alta (premissas `[EV]`, 2 canais GNOME, mesmo upstream) | shape: opção C nativa existe |
| CL-02 | Rust nativo GNOME hoje = `cdylib`+FFI manual por manager (3 ABIs distintas, instalação só em dir de sistema, sem XDG por usuário); crates existentes são Gtk3 (2021–22), sem crate Caja, sem `Nautilus-4.0` gir | `[EV]` high p/ mecanismo+crates; `[EV-mirror]` média escopada p/ ausências (GitHub/crates/docs.rs 2026-12-12) | shape: custo/risco da troca |
| CL-03 | Nenhum exemplar Rust de `InfoProvider` API-4 nas fontes varridas (só `MenuProvider`); a metade async (`handle`/`cancel_update`) é justamente a que o produto usa nos 3 managers | `[EV-mirror]` média, escopado a GitHub/crates/docs.rs 2026-12-12 | decide: teto de feasibility |
| CL-04 | Plugin Dolphin é objeto C++ `QObject` (vtable+`staticMetaObject`+moc, factories KF com construtores C++); loader Qt exige mesma versão Qt e metadados compilados | `[INF]` alta (premissas `[EV]`, 2 famílias KDE + Qt Co.) | shape: fronteira ABI |
| CL-05 | cxx-qt gera subclasses C++ de Rust, mas o mantenedor declara export de plugin Qt genérico **não suportado/não documentado** (`qt_plugin_instance` some do cdylib; workaround = version script, PR experimental); o caso do issue é QML-module — extrapolação p/ loaders KIO `[INF]` médio-alta, com pernas independentes (construtores KF `[NV]`, zero exemplares `[MT]`) | `[EV]` high (KDAB issue #1433) | shape: rota Rust/KDE não suportada hoje |
| CL-06 | Servicemenus (Dolphin) e scripts (Nautilus) executam ações **fixas** pós-clique, sem emblemas e sem gating por estado — a doc KDE manda dinâmico para plugin C++ | `[EV]` high, 2 famílias (KDE+freedesktop/GNOME) | decide: sem-plugin não substitui |
| CL-07 | No repo, Python = 1 arquivo/524 linhas p/ 3 managers (30 testes no gate); C++ = 468 linhas/2 plugins; Rust já é dono de projeção+broker+instalador (decisões); labs somam 1.887 linhas | `[EV]` high (contagens locais repetíveis) | define: custo real é labs/entrega, não lógica |
| CL-08 | O `.so` do Dolphin não tem build em CI/release (`payload-by-path`); proveniência do artefato shipped é `[NV]` — ponto fraco operacional do lado C++, independente de linguagem | `[EV]` high p/ ausência local; proveniência `[NV]` | shape: registrar como dívida, não como argumento de troca |

Não-carregantes (risco nomeado): existência de crate gir fora das fontes varridas; manutenção futura de bindings — se existissem, cai só o item de revisão futura, não o veredito.

## Users & Demand

- Nenhuma demanda externa por "uma linguagem só" foi buscada nem se aplica: o consumidor nomeável é o mantenedor/operador (pergunta dele) e, indiretamente, futuros contribuidores que leem o repo — `[source: repo-inventory §6]` (confidence: medium).
- A dor real observável no repo é manutenção de **três** implementações do mesmo contrato (projeção×3: Rust/Python/C++; protocolo broker×3) e 9 labs (1.887 linhas) — `[source: repo-inventory F-PY-08/F-CPP-07/§4]` (confidence: high).

## Prior Art

- Interno: o split atual é produto de decisões registradas — payload embutido Python (spec 003), PNGs sized (spec 004), broker+menus (spec 005); o núcleo Rust já absorveu todas as decisões, os plugins são consumidores finos (contrato duplicado, lógica não) — `[source: repo-inventory F-CORE-01/02]` (confidence: high).
- Externo: Nextcloud/Dropbox/Insync — referência de broker — usam exatamente C++ (Dolphin) + Python (Nautilus) nos shells, com o cliente em outra linguagem atrás do socket; ninguém nos fetched primários unificou shell em Rust — `[source: broker-shape (spec 005) B1–B5]` (confidence: high).

## Market & Context

- Ecossistemas natives: GNOME mantém dois loaders oficiais (C e Python) e chama os bindings Python de "unstable" (Nemo/Caja); KDE mantém plugins C++ e servicemenus declarativos — as duas arquiteturas **não convergem** para uma terceira linguagem suportada — `[source: gnome-rust §1, kde-cpp §3]` (confidence: high).
- Custo de não fazer nada: a pergunta recorrente ("por que Python/C++?") continua sem resposta escrita no repo; cada leitor paga o custo de re-derivá-la. O split em si custa ~1k linhas de plugin (524 Python + 468 C++, repo-inventory §7) contra 3.666 linhas de Rust decisório só em `libs/infra/src/overlays/` (§7).

## Data & Constraints

- GNOME: 3 ABIs C distintas (`Nautilus-4.x` sem `window`, Nemo Gtk3 com `window`, Caja com vfunc legado), cada `.so` em diretório de sistema; loader Python é o único caminho **por usuário** documentado (`XDG_DATA_HOME`) — `[source: gnome-rust §1/§3]` (confidence: high).
- KDE/Qt: objeto plugin exige layout C++ + `staticMetaObject` + moc + mesma versão Qt; factories KF exigem construtores C++ (`T(QObject*)`, `T(QObject*,KPluginMetaData,QVariantList)`) — `[source: kde-cpp §1]` (confidence: high).
- Repo: `#![forbid(unsafe_code)]` nas crate roots — FFI manual Rust exigiria exceção deliberada nova; predicado de instalado e 57 arquivos são contratos pinados (specs 003/004) — `[source: gnome-rust §4, repo-inventory F-PY-06/F-PY-07]` (confidence: high/medium).
- Assimetria operacional: Python embutido no binário (build quebra sem a árvore); Dolphin por payload sem build em CI/release — `[source: repo-inventory F-PY-05/F-CPP-05]` (confidence: high).

## Evidence Against the Idea

- **Unificar em Rust hoje não fecha**: GNOME exigiria 3 cdylibs FFI próprias (sem binding mantido, `InfoProvider` sem exemplar) e instalação em diretório de sistema, quebrando o modelo embutido/por-usuário; KDE esbarra no export de plugin Qt não suportado pelo cxx-qt (CL-02/CL-05).
- **Sem plugin não cobre o requisito**: servicemenus/scripts são ações fixas pós-clique sem gating e sem emblemas; `.directory`/xattr são estáticos; D-Bus só abre/mostra (CL-06).
- **O custo alegado é menor que o enunciado**: 992 linhas de plugin contra 3.666 de Rust decisório; a manutenção pesada está nos labs (1.887 linhas) e nas duplicações de contrato — trocar de linguagem não elimina os labs, só os reescreve.
- **Risco de regressão silenciosa**: perder sized-PNGs, gating por namespace, `QT_PLUGIN_PATH` e degradação sem loader custaria revalidar os 9 labs e os contratos 003/004/005 pinados.

## Gaps & Open Questions

- NC-2 remanescente ao decide: o objetivo é só registrar o racional ou há compromisso de migração? (pergunta do operador; a evidência de custo local entra aqui).
- `[NV]` não-carregantes: bindings gir fora das fontes varridas; PyO3 dentro do loader Python; runtime Wayland dos plugins (já `[NV]` herdado); proveniência do `.so` Dolphin em release (CL-08).

## Sources

- GNOME: Nautilus API 4.1 (`module_initialize`, `InfoProvider`/`MenuProvider`), manual nautilus-python, `nautilus-module.c`; nemo-python/libnemo, python-caja/libcaja — ver `sources/gnome-rust.md` (policy: confirmed-by-user).
- KDE/Qt: api.kde.org (`KOverlayIconPlugin`, `KAbstractFileItemActionPlugin`, `KPluginFactory`), headers kio (mirror), guia de servicemenus, Qt plugins-howto/QPluginLoader, issue cxx-qt #1433, Qt Bridge README, tutoriais KDE Rust — ver `sources/kde-cpp.md`.
- Repo local: inventário completo com comandos em `sources/repo-inventory.md` §7.
- Sem-plugin: develop/docs.kde.org servicemenus+Dolphin handbook, help.gnome.org scripts/Open-With, specs freedesktop (Desktop Entry, FileManager1) — ver `sources/no-plugin-alternatives.md`.
