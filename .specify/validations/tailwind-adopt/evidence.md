# Evidência — adoção piloto de utilities (Tailwind)

Capturas: Playwright headless, Chromium, viewport 1280×900 full-page, vite dev do worktree na porta 4174 — mesmos parâmetros antes/depois (arquivos locais de trabalho, não versionados por rotina; métrica abaixo é a evidência permanente).

| Passo | Comando/ação | Saída observada | Resultado |
|---|---|---|---|
| 1 | Screenshot "antes" na base (`73a3b6d`) | PNG 1280×2269, 299.789 bytes | PASS |
| 2 | Ponte `@theme inline` em `tokens.css` (cores de estado/superfície, fontes, textos+line-heights, raios ← `--ds-*`) | Slots declarados; com `inline` eles só são emitidos nos pontos de uso — esta fatia exercita spacing/flex/max-width, então a prova pixel-a-pixel cobre esses; a ponte de cor/texto/raio está correta por construção (namespaces válidos, vars existentes), não exercitada na renderização | PASS |
| 3 | Utilities no lugar de 4 regras scoped (`.guide`, `.guide__body`, `.guide__section` ×5, `.guide__section-head` ×5) | Markup com `mx-auto/w-full/max-w-[78rem]/px-[clamp(…)]/pt-6/pb-16`, `flex flex-col gap-12 pt-8`, `gap-5`, `gap-1`; regras removidas | PASS |
| 4 | Screenshot "depois" + `compare -metric AE antes depois` | **0 pixels diferentes**; ambos 299.789 bytes, 1280×2269; inspeção visual direta do depois confere layout íntegro | PASS |
| 5 | `svelte-check` / unit / e2e (axe+design+status) / `verify.sh` | Registrado no corpo do PR no head exato | — |

**Leitura:** a adoção é pixel-idêntica porque os valores são os mesmos (escala de espaçamento padrão do Tailwind = `--ds-space-*`; container via arbitrary values dos mesmos números). A ponte `@theme inline` faz qualquer utility futura (`bg-panel`, `text-sm`, `rounded-lg`…) resolver para os tokens do VFS Observatory nos dois temas, sem duplicar valores.

**Resíduos `[NV]`/fora desta fatia:** utilities nos demais componentes (painéis de operação), shadcn-svelte/`cn()`, lucide-svelte, escopo `@source` das utilities geradas-não-usadas (nota do ciclo 152), tema claro na captura pareada (prova feita no tema padrão dark; a suíte de contraste claro/escuro do gate cobre o tema claro).
