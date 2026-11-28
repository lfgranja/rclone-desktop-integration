# Análise de Consistência: [FEATURE NAME]

**Branch**: `[###-feature-name]` | **Data**: [DATE] | **Spec**: [link para spec.md]

**Input**: Artefatos do ciclo SDD (`spec.md`, `plan.md`, `tasks.md`, checklists e artefatos relacionados)

**Objetivo**: Registrar a verificação de consistência pré-implementação entre especificação, plano e tarefas antes de iniciar a implementação.

## Escopo da Análise

- **Spec revisada**: [path/versão]
- **Plan revisado**: [path/versão]
- **Tasks revisadas**: [path/versão]
- **Checklists revisados**: [paths]
- **Artefatos adicionais**: [research.md, data-model.md, contracts/, etc. ou N/A]

## Verificações de Consistência

### Spec → Plan

- [ ] ANL001 Requisitos funcionais da spec estão refletidos no plano técnico
- [ ] ANL002 Critérios de sucesso e restrições da spec têm estratégia de verificação no plano
- [ ] ANL003 Premissas, dependências e riscos da spec estão tratados ou explicitamente aceitos
- [ ] ANL004 Entidades/contratos citados na spec aparecem no desenho do plano

### Plan → Tasks

- [ ] ANL005 Cada entrega relevante do plano possui tarefas correspondentes
- [ ] ANL006 Dependências e ordem de execução das tarefas são coerentes com o plano
- [ ] ANL007 Tarefas de teste/verificação cobrem os critérios exigidos pelo plano/spec
- [ ] ANL008 Caminhos de arquivos/componentes nas tarefas correspondem à estrutura planejada

### Spec → Tasks (cobertura ponta a ponta)

- [ ] ANL009 Cada requisito funcional prioritário possui cobertura rastreável em tarefas
- [ ] ANL010 Cenários de aceitação críticos possuem verificação explícita
- [ ] ANL011 Casos de borda relevantes não ficaram sem dono/tarefa
- [ ] ANL012 Itens fora de escopo não foram introduzidos silenciosamente nas tarefas

## Achados

| ID | Severidade | Artefato(s) | Descrição | Ação/Recomendação | Status |
|----|------------|-------------|-----------|-------------------|--------|
| F001 | [CRITICAL/HIGH/MEDIUM/LOW] | [spec/plan/tasks] | [inconsistência, lacuna ou ambiguidade] | [ajuste necessário] | [aberto/resolvido/aceito] |

## Decisão de Prontidão

- **Resultado**: [APROVADO / APROVADO COM RESSALVAS / BLOQUEADO]
- **Justificativa**: [resumo objetivo da decisão]
- **Ressalvas/Aceites**: [IDs de achados aceitos, se houver]
- **Ações antes de implementar**: [lista curta ou "nenhuma"]

## Evidência e Notas

- [Links para trechos relevantes, revisões, decisões ou evidências locais]
- [Observações adicionais]
