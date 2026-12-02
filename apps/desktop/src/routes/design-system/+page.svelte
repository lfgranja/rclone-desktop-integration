<script lang="ts">
  import Icon from '../../lib/design/Icon.svelte';
  import ThemeToggle from '../../lib/design/ThemeToggle.svelte';
  import { STATE_META, STATE_ORDER } from '../../lib/design/states';

  const swatches = [
    { name: 'Brand', cssVar: '--ds-color-brand', note: 'sinal e foco' },
    { name: 'Accent', cssVar: '--ds-color-accent', note: 'fila e atenção' },
    { name: 'Success', cssVar: '--ds-color-success', note: 'local' },
    { name: 'Warning', cssVar: '--ds-color-warning', note: 'parcial' },
    { name: 'Danger', cssVar: '--ds-color-danger', note: 'erro' },
    { name: 'Info', cssVar: '--ds-color-info', note: 'remoto' },
    { name: 'AI', cssVar: '--ds-color-ai', note: 'cache' },
  ];
</script>

<svelte:head>
  <title>Design System — VFS Observatory</title>
</svelte:head>

<div class="guide">
  <a class="ds-skip-link" href="#guide-main">Pular para o conteúdo</a>
  <header class="guide__header">
    <a class="ds-button ds-button--ghost" href="/">
      <Icon name="arrow-right" size={15} />
      Voltar ao observatório
    </a>
    <div class="guide__title">
      <p class="guide__index ds-mono">DS / 002</p>
      <h1>Design System</h1>
      <p>
        O vocabulário visual do VFS Observatory: tokens MDMV, estados canônicos e componentes de
        operação. Tudo abaixo é renderizado pelos mesmos componentes do produto.
      </p>
    </div>
    <ThemeToggle />
  </header>

  <main class="guide__body" id="guide-main" tabindex="-1">
    <section class="guide__section" aria-labelledby="color-title">
      <div class="guide__section-head">
        <h2 id="color-title">Cor com função</h2>
        <p>Nenhum estado depende só da cor: ícone, rótulo e texto acompanham cada tom.</p>
      </div>
      <div class="swatches">
        {#each swatches as swatch (swatch.cssVar)}
          <article class="swatch">
            <span class="swatch__chip" style={`background: var(${swatch.cssVar})`}></span>
            <div>
              <strong>{swatch.name}</strong>
              <span>{swatch.note}</span>
              <code>{swatch.cssVar}</code>
            </div>
          </article>
        {/each}
      </div>
    </section>

    <section class="guide__section" aria-labelledby="type-title">
      <div class="guide__section-head">
        <h2 id="type-title">Tipografia de instrumento</h2>
        <p>Noto Sans para leitura; Noto Sans Mono para paths, contadores e gerações.</p>
      </div>
      <div class="type">
        <p class="type__display">Estado por arquivo, sem ruído.</p>
        <p class="type__h2">Hierarquia com peso, não com caixas.</p>
        <p class="type__body">
          O corpo usa uma medida de 65–75 caracteres para manter a leitura confortável em sessões
          longas de operação.
        </p>
        <p class="type__mono">/mnt/rclone/fotos/IMG_0042.jpg · geração 18</p>
      </div>
    </section>

    <section class="guide__section" aria-labelledby="states-title">
      <div class="guide__section-head">
        <h2 id="states-title">Dez estados canônicos</h2>
        <p>O mesmo vocabulário do painel, dos overlays futuros e do provedor Android.</p>
      </div>
      <ul class="state-grid">
        {#each STATE_ORDER as state (state)}
          {@const meta = STATE_META[state]}
          <li class="state-card" data-tone={meta.tone}>
            <span class="state-card__glyph" aria-hidden="true"><Icon name={meta.icon} size={18} /></span>
            <div class="state-card__copy">
              <span class="ds-badge" data-tone={meta.tone}>{meta.label}</span>
              <strong>{meta.title}</strong>
              <span>{meta.description}</span>
            </div>
          </li>
        {/each}
      </ul>
    </section>

    <section class="guide__section" aria-labelledby="components-title">
      <div class="guide__section-head">
        <h2 id="components-title">Componentes de operação</h2>
        <p>Alvos de 44 px, foco visível e movimento com mola; reduzido sob preferência do sistema.</p>
      </div>

      <div class="components">
        <div class="ds-panel demo">
          <div class="ds-panel__header">
            <h3 class="ds-panel__title"><Icon name="spark" size={16} /> Ações</h3>
          </div>
          <div class="ds-panel__body demo__body">
            <button class="ds-button ds-button--primary" type="button">
              <Icon name="refresh" size={16} />
              Atualizar
              <span class="ds-button__capsule"><Icon name="arrow-right" size={14} /></span>
            </button>
            <button class="ds-button" type="button">Secundário</button>
            <button class="ds-icon-button" type="button" aria-label="Tema">
              <Icon name="sun" size={18} />
            </button>
            <div class="ds-toolbar" role="group" aria-label="Exemplo de filtros">
              <button class="ds-chip" type="button" aria-pressed="true">Todos <span>12</span></button>
              <button class="ds-chip" type="button" aria-pressed="false">Erros <span>1</span></button>
            </div>
          </div>
        </div>

        <div class="ds-panel demo">
          <div class="ds-panel__header">
            <h3 class="ds-panel__title"><Icon name="upload" size={16} /> Progresso</h3>
          </div>
          <div class="ds-panel__body demo__body">
            <div class="demo__progress" data-tone="brand">
              <div class="demo__progress-label">
                <span class="ds-mono">/mnt/rclone/video.mp4</span>
                <span class="ds-mono">75%</span>
              </div>
              <div class="ds-progress" role="progressbar" aria-label="Exemplo" aria-valuemin="0" aria-valuemax="100" aria-valuenow="75">
                <div class="ds-progress__fill" style="--progress: 0.75"></div>
              </div>
            </div>
            <div class="demo__progress" data-tone="warning">
              <div class="demo__progress-label">
                <span class="ds-mono">/mnt/rclone/foto.jpg</span>
                <span class="ds-mono">parcial</span>
              </div>
              <div class="ds-progress" role="progressbar" aria-label="Exemplo parcial" aria-valuemin="0" aria-valuemax="100" aria-valuenow="35">
                <div class="ds-progress__fill" style="--progress: 0.35"></div>
              </div>
            </div>
          </div>
        </div>

        <div class="ds-panel demo">
          <div class="ds-panel__header">
            <h3 class="ds-panel__title"><Icon name="info" size={16} /> Vazio e erro</h3>
          </div>
          <div class="ds-panel__body demo__body">
            <div class="ds-empty demo__empty">
              <span class="ds-empty__mark" aria-hidden="true"><Icon name="cloud-off" size={20} /></span>
              <strong class="ds-empty__title">Nenhum arquivo monitorado</strong>
              <span class="ds-empty__body">Abra com uma lista de paths para começar.</span>
            </div>
          </div>
        </div>
      </div>
    </section>

    <section class="guide__section" aria-labelledby="principles-title">
      <div class="guide__section-head">
        <h2 id="principles-title">Princípios</h2>
      </div>
      <ol class="principles">
        <li><strong>Instrumento, não dashboard.</strong> Cada pixel responde a uma decisão de operação.</li>
        <li><strong>Sinal com redundância.</strong> Cor, ícone e texto dizem a mesma coisa.</li>
        <li><strong>Double-bezel com contenção.</strong> Profundidade por hairline e inset, não por sombra pesada.</li>
        <li><strong>Movimento com massa.</strong> Molas curtas, saída mais rápida que entrada, reduced-motion sempre.</li>
        <li><strong>Local-first.</strong> O estado pertence ao rclone; a interface só o torna legível.</li>
      </ol>
    </section>
  </main>
</div>

<style>
  .guide {
    max-width: 78rem;
    margin: 0 auto;
    padding: var(--ds-space-6) clamp(1rem, 4vw, 3rem) var(--ds-space-16);
  }

  .guide__header {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: start;
    gap: var(--ds-space-6);
    padding-bottom: var(--ds-space-8);
    border-bottom: 1px solid var(--ds-color-border);
  }

  .guide__title {
    display: flex;
    flex-direction: column;
    gap: var(--ds-space-3);
  }

  .guide__index {
    color: var(--ds-color-brand);
    font-size: var(--ds-text-micro);
    font-weight: 700;
    letter-spacing: var(--ds-tracking-micro);
  }

  .guide__title h1 {
    font-size: clamp(2.2rem, 5vw, 3.5rem);
    font-weight: 700;
    letter-spacing: var(--ds-tracking-display);
    line-height: var(--ds-leading-display);
  }

  .guide__title p {
    max-width: 64ch;
    color: var(--ds-color-text-secondary);
  }

  .guide__body {
    display: flex;
    flex-direction: column;
    gap: var(--ds-space-12);
    padding-top: var(--ds-space-8);
  }

  .guide__section {
    display: flex;
    flex-direction: column;
    gap: var(--ds-space-5);
  }

  .guide__section-head {
    display: flex;
    flex-direction: column;
    gap: var(--ds-space-1);
  }

  .guide__section-head h2 {
    font-size: var(--ds-text-h2);
    font-weight: 700;
    letter-spacing: var(--ds-tracking-heading);
  }

  .guide__section-head p {
    color: var(--ds-color-text-secondary);
    font-size: var(--ds-text-small);
  }

  .swatches {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(10rem, 1fr));
    gap: var(--ds-space-3);
  }

  .swatch {
    display: flex;
    align-items: center;
    gap: var(--ds-space-3);
    padding: var(--ds-space-3);
    border: 1px solid var(--ds-color-border);
    border-radius: var(--ds-radius-md);
    background: color-mix(in srgb, var(--ds-color-panel) 60%, transparent);
  }

  .swatch__chip {
    width: 2.5rem;
    height: 2.5rem;
    flex: none;
    border: 1px solid var(--ds-color-border-hairline);
    border-radius: var(--ds-radius-sm);
  }

  .swatch div {
    display: flex;
    min-width: 0;
    flex-direction: column;
    gap: 0.1rem;
  }

  .swatch strong {
    font-size: var(--ds-text-small);
  }

  .swatch span,
  .swatch code {
    color: var(--ds-color-text-muted);
    font-size: var(--ds-text-micro);
  }

  .swatch code {
    overflow-wrap: anywhere;
    color: var(--ds-color-text-muted);
    font-size: 0.625rem;
    line-height: 1.35;
    white-space: normal;
  }

  .type {
    display: flex;
    flex-direction: column;
    gap: var(--ds-space-4);
    padding: var(--ds-space-6);
    border: 1px solid var(--ds-color-border);
    border-radius: var(--ds-radius-lg);
    background: color-mix(in srgb, var(--ds-color-panel) 55%, transparent);
  }

  .type__display {
    font-size: clamp(2rem, 4vw, 3rem);
    font-weight: 700;
    letter-spacing: var(--ds-tracking-display);
    line-height: var(--ds-leading-display);
  }

  .type__h2 {
    font-size: var(--ds-text-h2);
    font-weight: 700;
    letter-spacing: var(--ds-tracking-heading);
  }

  .type__body {
    max-width: 68ch;
    color: var(--ds-color-text-secondary);
  }

  .type__mono {
    color: var(--ds-color-text-muted);
    font-family: var(--ds-font-mono);
    font-size: var(--ds-text-code);
  }

  .state-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(16rem, 1fr));
    gap: var(--ds-space-3);
  }

  .state-card {
    display: flex;
    gap: var(--ds-space-3);
    padding: var(--ds-space-4);
    border: 1px solid var(--ds-color-border);
    border-radius: var(--ds-radius-md);
    background: color-mix(in srgb, var(--ds-color-panel) 55%, transparent);
  }

  .state-card__glyph {
    display: grid;
    width: 2.25rem;
    height: 2.25rem;
    flex: none;
    place-items: center;
    border: 1px solid color-mix(in srgb, var(--tone, var(--ds-color-neutral)) 30%, transparent);
    border-radius: var(--ds-radius-sm);
    background: color-mix(in srgb, var(--tone, var(--ds-color-neutral)) 12%, transparent);
    color: var(--tone, var(--ds-color-neutral));
  }

  .state-card__copy {
    display: flex;
    min-width: 0;
    flex-direction: column;
    gap: 0.2rem;
  }

  .state-card__copy strong {
    font-size: var(--ds-text-small);
  }

  .state-card__copy > span:last-child {
    color: var(--ds-color-text-muted);
    font-size: var(--ds-text-small);
  }

  .components {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(19rem, 1fr));
    gap: var(--ds-space-4);
  }

  .demo__body {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--ds-space-3);
  }

  .demo__progress {
    display: flex;
    width: 100%;
    flex-direction: column;
    gap: var(--ds-space-2);
  }

  .demo__progress-label {
    display: flex;
    justify-content: space-between;
    gap: var(--ds-space-2);
    color: var(--ds-color-text-secondary);
    font-size: var(--ds-text-small);
  }

  .demo__progress-label span:first-child {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .demo__empty {
    width: 100%;
    padding: var(--ds-space-6) var(--ds-space-3);
  }

  .principles {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(17rem, 1fr));
    gap: var(--ds-space-3);
    counter-reset: principle;
  }

  .principles li {
    position: relative;
    padding: var(--ds-space-4) var(--ds-space-4) var(--ds-space-4) 3.25rem;
    border: 1px solid var(--ds-color-border);
    border-radius: var(--ds-radius-md);
    color: var(--ds-color-text-secondary);
    font-size: var(--ds-text-small);
    counter-increment: principle;
  }

  .principles li::before {
    position: absolute;
    top: var(--ds-space-4);
    left: var(--ds-space-4);
    color: var(--ds-color-brand);
    content: counter(principle, decimal-leading-zero);
    font-family: var(--ds-font-mono);
    font-size: var(--ds-text-micro);
    font-weight: 700;
  }

  .principles strong {
    display: block;
    margin-bottom: 0.2rem;
    color: var(--ds-color-text);
  }

  @media (max-width: 760px) {
    .guide__header {
      grid-template-columns: 1fr auto;
    }

    .guide__title {
      grid-column: 1 / -1;
      grid-row: 2;
    }
  }
</style>
