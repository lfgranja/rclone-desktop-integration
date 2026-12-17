# Validação de Entrega — platform-installers (deb+rpm, gate por formato)

- **Slug**: `platform-installers`
- **Data**: 2026-12-13
- **Status**: em execução; **R4 não emitido** — nenhuma aprovação é inferida de testes locais.

- **Atualização R4 (2026-12-17)**: **R4 emitido pelo SWE** com ressalvas nomeadas na seção "Aprovação R4 (SWE)" ao final; a linha de Status/Veredito acima é o estado anterior, preservado como histórico.
- **Escopo futuro do R4**: release publica `.deb`+`.rpm` na mesma tag, `.rpm` instala limpo e o plugin Dolphin carrega em Fedora 44 (Qt 6.11) e 45 (Qt 6.12), rerun anexa só o formato ausente (bundles reconstruídos quando qualquer um falta); carregamento em janela Dolphin GUI real por versão e o run real de release em `main` permanecem `[NV]` até lab/run correspondente (evidência parcial em `evidence.md` deste diretório).

## Aprovação R4 (SWE) — 2026-12-17

- **Decisão**: R4 emitido pelo SWE (operador) em 2026-12-17, na entrevista de clarify (opção A do item D8). Autoridade: constituição (gate R4) + `AGENTS.md`.
- **Ressalvas nomeadas (condições em aberto, não bloqueiam esta assinatura)**: release publica `.deb`+`.rpm` na mesma tag; `.rpm` instala limpo; Dolphin em Fedora 44/45 (carga em janela GUI agora `[EV]` neste host Fedora 44; outras máquinas, temas e list view seguem `[NV]`); rerun anexa só o formato ausente; run real de release em `main`.
- **Não inferido**: nenhuma aprovação além do R4 aqui assinado; os itens `[NV]` acima continuam `[NV]` até evidência datada.
