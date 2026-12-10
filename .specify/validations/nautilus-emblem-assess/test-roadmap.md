# Roteiro — assess emblemas no Nautilus (ciclo 093)

- **Pergunta decisória (§E.3)**: por que o Nautilus 46/GTK4 não desenha emblemas de `InfoProvider`, e qual formato/localização por usuário `GtkIconTheme` aceita?
- **Saída**: `decision.md` com `Verdict: go|no-go` para uma implementação seguinte; nenhum código de produto muda neste ciclo.

| # | Passo | Esperado | Automatizável |
|---|---|---|---|
| 1 | Fontes primárias: `nautilus-grid-cell.c`/`nautilus-file.c` 46.4, docs GTK4 IconTheme, spec freedesktop | mecanismo nomeado com arquivo+linha | sim (web) |
| 2 | Lab sandbox: estágios A (layout atual), histórico-090 (B: +index/cache/emblems SVG), C2 (PNGs sized do usuário), Todos (C2+`~/.icons`+sistema), com sonda `has_icon` onde aplicável | feixe suficiente identificado; `has_icon` isolado não decide o desenho | sim (container) |
| 3 | Screenshot Nautilus 46 com payload sem guard no estágio vencedor | emblemas desenhados e **inspecionados visualmente**, ou ausência registrada | sim (container) |
| 4 | `decision.md` (≤1 página de decisão) + `research.md` com fontes | veredito fundamentado | sim |
