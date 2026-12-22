# Research: verified-gaps

**Pergunta decisória**: das quatro frentes não verificadas, quais são acionáveis agora com risco proporcional e quais exigem gatilho?

**Eixos** (`sources/`):

- `android-status.md`: o gatilho C3 **não** está satisfeito (exige trabalho Go no fork: VFS sem mount nativo ou método RC de status independente). A parte pequena seria coluna `observed_at`/`stale` + resumo localizado, mas sem a fonte de status não há valor. Bloqueio: capacidade do fork, não autorização.
- `dolphin-coverage.md`: a visualização em lista **já tem `[EV]`**; o registro (`AGENTS.md`, tabela da mídia) está desatualizado. Temas/outro DE ficam em defer até o plugin sair de spike.
- `test-gaps.md`: 5 lacunas concretas - 4 de esforço S (validador 018, validadores e componente 021/022, e2e do controle de banda) num PR, 1 M (painel de ferramentas) num segundo.
- `e2e-warm-server.md`: o menor fix seguro é subir o `webServer.timeout` (uma linha, mesmo comando do CI); servir o build muda a semântica do gate e iria pelo funil.

**Síntese**: o 80/20 está no lote barato de testes + o timeout do e2e + a correção do registro do Dolphin. Android está bloqueado por capacidade externa; temas do Dolphin dependem de empacotamento.
