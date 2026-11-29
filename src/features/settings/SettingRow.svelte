<!-- Fila de una opción: título, descripción y su control a la derecha. -->
<script lang="ts">
  import type { Snippet } from "svelte";

  interface Props {
    title: string;
    description?: string;
    variant?: "switch" | "segmented" | "shortcut";
    children: Snippet;
  }

  let { title, description, variant = "switch", children }: Props = $props();
</script>

<div class="row {variant}">
  <span class="text">
    <span class="title">{title}</span>
    {#if description}
      <span class="description">{description}</span>
    {/if}
  </span>
  {@render children()}
</div>

<style>
  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    min-height: 58px;
    padding: 6px 12px 6px 16px;
  }

  .row:not(:last-child) {
    border-bottom: 1px solid var(--color-line-06);
  }

  .segmented {
    padding-right: 8px;
  }

  .shortcut {
    min-height: 56px;
    padding-right: 6px;
  }

  .text {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .title {
    font-size: var(--text-14);
    font-weight: 500;
  }

  .description {
    font-size: var(--text-12);
    color: var(--color-text-muted);
  }
</style>
