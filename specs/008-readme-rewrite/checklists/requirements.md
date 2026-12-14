# Requirements Checklist: readme-rewrite

- [x] Spec em linguagem de usuário, sem detalhe de implementação (README é o artefato; FRs são testáveis por leitura/grep).
- [x] User stories com prioridade e teste independente (P1 instalar/entender, P2 limites, P3 contribuir).
- [x] FRs falsificáveis e numerados (FR-001…FR-010); cada um rastreia para evidência do research (C1–C6) ou primária re-lida no head.
- [x] Critérios de sucesso mensuráveis (SC-001…SC-005): checklist D1–D11, cadeia `main.rs:33-56`, greps de padrões proibidos, links, docs gate.
- [x] Fronteira `[NV]` explícita como restrição (FR-005/FR-007), não como nota de rodapé.
- [x] Clarify registrado (Q1 default EN-primary, Q2 `[NV]` não-carregante, Q3 respondida com fonte).
- [x] Assumptions nomeadas (A1–A3) para revalidação na implementação.
- [x] Sem superlativo como critério ("best/perfect" rejeitado — research C6, disposition item 5).
- [x] Nenhum escopo proibido pelo assess (sem wiki/site, sem mídia, sem twin-translation por default).
