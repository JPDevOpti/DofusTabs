<!-- Ventana de novedades: cabecera y lista de versiones con sus cambios. -->
<script lang="ts">
  import type { Release } from "../../shared/changelog/changelog";
  import IconButton from "../../shared/ui/IconButton.svelte";
  import { versionLabel } from "../../shared/version/version-label";

  interface Props {
    releases: readonly Release[];
    currentVersion: string;
    onclose: () => void;
  }

  let { releases, currentVersion, onclose }: Props = $props();

  // Signo de cada tipo de cambio.
  const MARKS: Record<string, string> = {
    Nuevo: "+",
    Cambios: "~",
    Eliminado: "−",
  };
</script>

<div class="panel">
  <header data-tauri-drag-region>
    <h1 data-tauri-drag-region>Novedades</h1>
    <IconButton label="Cerrar novedades" onclick={onclose}>
      <svg
        aria-hidden="true"
        width="16"
        height="16"
        viewBox="0 0 16 16"
        fill="none"
        stroke="currentColor"
        stroke-width="1.5"
        stroke-linecap="round"
      >
        <path d="M3.5 3.5l9 9M12.5 3.5l-9 9" />
      </svg>
    </IconButton>
  </header>

  <div class="content">
    {#each releases as release (release.version)}
      <article class:current={release.version === currentVersion}>
        <div class="head">
          <h2>{versionLabel(release.version)}</h2>
          {#if release.version === currentVersion}
            <span class="pill">Tu versión</span>
          {/if}
          {#if release.date}
            <span class="date">{release.date}</span>
          {/if}
        </div>

        {#if release.summary}
          <p class="summary">{release.summary}</p>
        {/if}

        {#each release.sections as section (section.title)}
          {@const mark = MARKS[section.title] ?? "·"}
          <section>
            <h3>{section.title}</h3>
            <ul>
              {#each section.items as item (item)}
                <li data-mark={mark}>
                  <span class="mark" aria-hidden="true">{mark}</span>
                  <span>{item}</span>
                </li>
              {/each}
            </ul>
          </section>
        {/each}
      </article>
    {:else}
      <p class="empty">Todavía no hay novedades registradas.</p>
    {/each}
  </div>
</div>

<style>
  .panel {
    display: flex;
    flex-direction: column;
    height: 100%;
    background: var(--color-surface);
    box-shadow: inset 0 0 0 1px var(--color-line-12);
  }

  header {
    display: flex;
    flex: none;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    padding: 12px 12px 8px 24px;
  }

  h1 {
    margin: 0;
    font-size: var(--text-18);
    font-weight: 600;
    letter-spacing: -0.01em;
  }

  .content {
    flex: 1 1 0;
    min-height: 0;
    padding: 0 24px 24px;
    overflow-y: auto;
    scrollbar-width: thin;
    scrollbar-color: var(--color-line-22) transparent;
  }

  /* Versión */
  article {
    padding: 20px 0;
  }

  article + article {
    border-top: 1px solid var(--color-line-08);
  }

  article:first-child {
    padding-top: 8px;
  }

  article:last-child {
    padding-bottom: 0;
  }

  .head {
    display: flex;
    align-items: center;
    gap: 12px;
  }

  h2 {
    margin: 0;
    font-family: var(--font-mono);
    font-size: var(--text-18);
    font-weight: 500;
    line-height: 1.2;
    color: var(--color-text-muted);
  }

  .current h2 {
    font-size: var(--text-28);
    letter-spacing: -0.02em;
    color: var(--color-text);
  }

  .pill {
    padding: 3px 8px;
    border-radius: var(--radius-6);
    background: var(--color-accent);
    font-size: var(--text-11);
    font-weight: 600;
    line-height: 1.3;
    color: var(--color-on-accent);
  }

  .date {
    margin-left: auto;
    font-size: var(--text-12);
    font-weight: 500;
    color: var(--color-text-faint);
  }

  .summary {
    margin: 12px 0 0;
    font-size: var(--text-14);
    line-height: 1.5;
    color: var(--color-text-muted);
    text-wrap: pretty;
  }

  /* Tipo de cambio */
  section {
    margin-top: 20px;
  }

  h3 {
    margin: 0 0 8px;
    font-size: var(--text-11);
    font-weight: 600;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--color-text-faint);
  }

  ul {
    display: flex;
    flex-direction: column;
    gap: 8px;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: grid;
    grid-template-columns: 12px 1fr;
    gap: 12px;
    font-size: var(--text-14);
    line-height: 1.45;
    text-wrap: pretty;
  }

  .mark {
    font-family: var(--font-mono);
    font-weight: 500;
    text-align: center;
    color: var(--color-text-faint);
  }

  li[data-mark="+"] .mark {
    color: var(--color-accent);
  }

  li[data-mark="−"] {
    color: var(--color-text-muted);
  }

  .empty {
    margin: 8px 0 0;
    font-size: var(--text-14);
    color: var(--color-text-muted);
  }
</style>
