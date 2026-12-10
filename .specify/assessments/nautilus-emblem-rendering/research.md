# Research — por que o Nautilus não desenhava nossos emblemas (ciclo 093)

- **Data**: 2026-12-10
- **Pergunta decisória (§E.3)**: por que o Nautilus 46/GTK4 não desenha emblemas de `InfoProvider`, e qual formato/localização por usuário o `GtkIconTheme` aceita?
- **Idiomas/fonte**: código-fonte oficial GNOME (primária) + documentação GTK oficial (primária); experimentos locais em container descartável (Ubuntu 24.04, Nautilus 46).

## Mecanismo (fontes primárias)

1. **Nomes tentados**: `nautilus_file_get_emblem_icons()` monta `GThemedIcon`
   com `["emblem-<keyword>", "<keyword>"]` — para `add_emblem("rclone-remote")`,
   tenta `emblem-rclone-remote` e depois `rclone-remote`.
   Fonte: `src/nautilus-file.c` 46.4, linhas 4733–4734
   (https://raw.githubusercontent.com/GNOME/nautilus/46.4/src/nautilus-file.c, acessado 2026-12-10).
2. **Gate de desenho**: `update_emblems()` em `nautilus-grid-cell.c` (e
   `nautilus-name-cell.c` na lista) só anexa a imagem se
   `gtk_icon_theme_has_gicon(theme, icon)` for verdadeiro; senão emite
   `Failed to add emblem … not found in the icon theme` e continua.
   Fonte: `src/nautilus-grid-cell.c` 46.4 e `main`
   (https://raw.githubusercontent.com/GNOME/nautilus/46.4/src/nautilus-grid-cell.c, acessado 2026-12-10).
3. **Lookup por nome/tamanho**: `GtkIconTheme` segue a Icon Theme
   Specification (tema atual → pais → fallback `hicolor`); `has_icon`/
   `has_gicon`/`lookup_icon` são a API pública desse lookup.
   Fontes: https://docs.gtk.org/gtk4/class.IconTheme.html e
   https://specifications.freedesktop.org/icon-theme/0.12 (acessadas 2026-12-10).
4. **API de extensão é suportada**: `Nautilus.FileInfo.add_emblem` e
   `InfoProvider.update_file_info` constam da referência oficial do
   nautilus-python (https://gnome.pages.gitlab.gnome.org/nautilus-python/class-nautilus-python-file-info.html).

## Experimentos (container Ubuntu 24.04 descartável, Xvfb, inspeção visual)

Payload de laboratório = extensão atual **sem** o guard do ciclo 091; projeção ADR 0005 real.

|Estágio|Ícones instalados (HOME temporário)|Resultado observado|
|---|---|---|
|A (layout atual do produto)|SVG em `hicolor/scalable/apps`, sem `index.theme`|Glifo cinza de imagem ausente nos 3 arquivos; 0 px coloridos. Sonda separada: `has_icon("rclone-remote")=True` (tema Adwaita) — nome registrado ≠ lookup desenhável por tamanho.|
|090 (histórico)|A + `scalable/emblems` SVG + `index.theme` do sistema + `gtk-update-icon-cache`|A mesma falha: SVG scalable-only não basta no tema do usuário.|
|C2|PNGs rasterizados (rsvg-convert) 16/22/32/48 em `hicolor/<size>/{emblems,apps}` do usuário (sem index, sem `~/.icons`, sem sistema)|**Emblemas desenhados**: nuvem azul, visto verde e sincronização azuis visíveis; 54/62/50 px das cores dos SVGs.|
|Todos|C2 + `~/.icons` + sistema|Emblemas desenhados (54/62/50 px) — C2 é suficiente; caminhos extras desnecessários.|

## Limitações do conhecimento

- O subconjunto mínimo (quais tamanhos/contextos de C2 são necessários) **não** foi bisseccionado; C2 inteiro é a evidência.
- Temas diferentes de Adwaita (ex.: Yaru) e a view em lista não foram exercitados neste experimento (`name-cell.c` compartilha o mesmo gate no código-fonte).
- A sonda `has_gicon`/`lookup_by_gicon` do estágio C2 falhou por erro de indentação no script de lab; a conclusão de desenho apoia-se na captura inspecionada visualmente + contagem, não na sonda.
