# Research: file-tools

**Pergunta decisória**: qual recorte entrega valor real de manutenção de arquivos com risco proporcional, dado o que o app já tem?

**Eixos** (`sources/`):

- `rc-endpoints.md`: os 7 métodos existem no fork; formas reais capturadas (check sem `match`, hashsum como array, size com `sizeless`, copyurl exige `remote`, cleanup/publiclink recusados no backend local com 500, fsinfo anuncia `PublicLink`/`CleanUp`).
- `repo-surface.md`: só `publiclink` (criar, via broker) existe; revogar (`unlink`) não existe; `check`, `hashsum`, `size`, `copyurl`, `cleanup` não têm superfície; o plumbing de jobs/relatórios (transferências, quota, cópia async) é reaproveitável.
- `upstream-docs.md`: semântica primária - check/hashsum/size são read-only; copyurl **sobrescreve** destino; cleanup é **destrutivo e irreversível** (lixeira/versões) e varia por backend; publiclink expõe sem expiração por padrão e `unlink` revoga.

**Síntese**: o maior valor com menor risco está nas três ferramentas read-only (verificar, hashear, medir) mais a revogação do link público que o app cria mas não consegue revogar. copyurl e cleanup são de risco médio/alto e podem ser uma fatia seguinte com confirmações próprias.
