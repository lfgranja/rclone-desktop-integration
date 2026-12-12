# Concept: Racionalizar por superfície, sem reescrever por estética

- **Slug**: shell-plugin-languages
- **Created**: 2026-12-12
- **Recommended option**: A — Manter Python (GNOME) e C++ (Dolphin) e registrar o racional por superfície

## Options

### Option A — Manter as linguagens por loader e registrar o racional

- **Sketch**: nenhuma linha de plugin muda de linguagem. Um artefato curto (nota no `shell_integration`/AGENTS ou ADR) registra, por superfície: qual loader a carrega, por que Python (GNOME) e C++ (Dolphin) são os caminhos suportados hoje, o que os bloqueia em Rust (bindings/ABI/instalação), e quais gatilhos reabrem a decisão.
- **Appetite**: small
- **Trade-offs**: responde à pergunta com evidência e custo quase zero; mantém 3 linguagens e a assimetria de entrega (embutido vs payload), cujos custos já estão pagos e testados.
- **Rabbit holes**: nenhum técnico; o risco é o documento apodrecer — mitigado datando gatilhos de revisão (binding mantido, export cxx-qt suportado).
- **O que a derruba**: surgir binding Rust mantido p/ Nautilus-4 + `InfoProvider` provado, ou export de plugin Qt/KF suportado no cxx-qt.

### Option B — Unificar shells em Rust nativo

- **Sketch**: GNOME vira 3 `cdylib` FFI próprios (um por ABI) instalados em diretório de sistema; Dolphin vira plugin via cxx-qt com shim de exportação. O núcleo Rust continua dono das decisões; só a casca muda de linguagem.
- **Appetite**: large
- **Trade-offs**: uma linguagem só no papel; na prática três ABIs novas, instalação privilegiada no GNOME (quebra o modelo embutido por usuário das specs 003–005), exceção a `forbid(unsafe_code)`, e o export de factory do cxx-qt está declarado não suportado pelo mantenedor (workaround de version-script experimental).
- **Rabbit holes**: `InfoProvider` async via FFI sem exemplar; lifetime de `GObject` através de panic-boundary; revalidar 9 labs e contratos pinados; quebra de ABI a cada geração de manager.
- **O que a derruba**: já está derrubada hoje na evidência (CL-02/CL-03/CL-05); só um spike com load real mudaria o placar.

### Option C — Eliminar C++ via servicemenus e manter Python

- **Sketch**: Dolphin perde o plugin C++ e ganha servicemenus `.desktop` chamando um helper (pode ser binário Rust) com os paths selecionados; GNOME fica como está.
- **Appetite**: medium
- **Trade-offs**: elimina o build Qt/KF6 e a proveniência `[NV]` do `.so`; em troca perde emblemas (servicemenu não pinta) e gating dinâmico (itens fixos sempre visíveis, checagem só pós-clique) — regressão direta contra a spec 005 entregue.
- **Rabbit holes**: helper precisa revalidar raiz/estado sem o cache do broker no caminho; UX de erro pós-clique; paridade quebrada entre managers.
- **O que a derruba**: o requisito de emblemas dinâmicos (CL-06) — servicemenu não tem callback de pintura.

### Option D — Migrar GNOME para C nativo (`lib*-extension`)

- **Sketch**: trocar o `.py` único por três extensões C nos loaders nativos; Dolphin segue C++.
- **Appetite**: large
- **Trade-offs**: sai de Python para C **e continua com três linguagens** (Rust+C++, agora +C puro por manager), com instalação em diretório de sistema — o pior dos dois mundos contra o racional.
- **Rabbit holes**: três codebases C distintas (assinaturas divergem), sem ganho de unificação.
- **O que a derruba**: não resolve a pergunta do operador (continua multi-linguagem) e quebra a entrega por usuário.

## Recommendation

**Option A.** A pergunta do operador tem resposta técnica curta — cada loader impõe sua linguagem suportada hoje — e o valor recuperável está em registrá-la, não em reescrever ~1k linhas finas trocando-as por FFI artesanal sem binding. B/C/D pagam custo alto (ou regressão) por pureza de stack que os próprios ecossistemas não oferecem.

## Fora do shape:

- Reescrita de qualquer superfície em outra linguagem (admissível só como spike futuro com load real provado).
- Mudança de mecanismo de entrega (embutido/payload) e de predicados pinados.
- Servicemenus/scripts como substitutos de emblemas.

## Assumptions to Validate

- Os loaders atuais (python3-nautilus/nemo-python/python3-caja; Qt6/KF6 plugins) seguem os únicos caminhos suportados por usuário nas versões correntes — registrado com datas das fontes e gatilhos de revisão.
- O custo de manutenção do split permanece o medido (plugins finos; decisões no Rust) — se labs/contratos crescerem desproporcionalmente, reabrir com esse número, não com estética.
