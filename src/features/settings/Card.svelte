<!-- Tarjeta que agrupa las filas de una pestaña de configuración. -->
<script lang="ts">
  import type { Snippet } from "svelte";

  let { children }: { children: Snippet } = $props();
</script>

<div>
  {@render children()}
</div>

<style>
  div {
    display: flex;
    flex-direction: column;
    border-radius: var(--radius-12);
    background: var(--color-panel);
    box-shadow: 0 0 0 1px var(--color-line-08);
  }
</style>
