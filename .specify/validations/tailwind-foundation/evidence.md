# Evidência — fundação Tailwind v4 (pós-axe)

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | `npm install -D tailwindcss @tailwindcss/vite` | `tailwindcss ^4.3.5`, `@tailwindcss/vite ^4.3.5` em devDependencies (runtime limpo) | PASS |
| 2–3 | Plugin no `vite.config.ts` + imports theme/utilities em `tokens.css` | Build (`npm run build`) conclui; CSS de saída contém `tailwindcss v4.3.5` e `@layer theme`/`@layer utilities` antes do `:root` de tokens | PASS |
| 4a | `npm run check` | `svelte-check found 0 errors and 0 warnings` | PASS |
| 4b | `npm run test:unit` | `Tests 137 passed (137)` | PASS |
| 4c | E2E subconjunto (axe + status_panel + design_system) | `20 passed` — incluindo axe zero-violações nas duas superfícies, igual ao baseline pré-Tailwind do ciclo 147 | PASS |
| 5 | `bash verify.sh` (raiz) | Registrado no corpo do PR no head exato | — |

**Leitura:** a fundação está ligada de verdade (plugin v4 processa o CSS de produção; layers geradas presentes) **sem mudar uma linha de visual** — preflight deliberadamente fora, nenhum componente usa utilities ainda. É a fatia segura da migração: os ciclos seguintes adotam utilities por componente com o baseline axe/contraste como rede.

**Resíduos `[NV]`/fora de escopo desta fatia:** adoção de utilities por componente, shadcn-svelte (`cn()`) e lucide-svelte (prescritos, ainda não ligados), mapeamento `@theme` de tokens `--ds-*` para a paleta Tailwind, e qualquer mudança visual intencional (nenhuma nesta fatia — provado pelo subconjunto e2e + axe idênticos ao baseline). Nota de higiene registrada pela ACR: a detecção automática de conteúdo gera ~22 utilities não usadas (~1,8KB inertes, nenhum elemento as carrega) mais registrations `@property`; o ciclo de adoção escopará via `@source` ou aceitará explicitamente. A ordem de layers é declarada (`theme, base, components, utilities`) para adopts futuros não inverterem a cascata.
