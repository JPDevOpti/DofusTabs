<!-- Botón de solo icono con etiqueta accesible. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import type { HTMLButtonAttributes } from "svelte/elements";

  interface Props extends HTMLButtonAttributes {
    label: string;
    variant?: "ghost" | "wide" | "control" | "close" | "handle";
    children: Snippet;
  }

  let { label, variant = "ghost", children, ...rest }: Props = $props();
</script>

<button type="button" class={variant} aria-label={label} {...rest}>
  {@render children()}
</button>

<style>
  button {
    display: flex;
    flex: none;
    align-items: center;
    justify-content: center;
    width: var(--control-height);
    height: var(--control-height);
    padding: 0;
    border: 0;
    border-radius: var(--radius-10);
    background: transparent;
    color: var(--color-text-muted);
    cursor: pointer;
  }

  button:hover {
    background: var(--color-raised);
    color: var(--color-text);
  }

  .ghost:active {
    transform: scale(0.97);
  }

  .wide {
    width: 64px;
  }

  /* Controles de la barra de título */
  .control,
  .close {
    width: var(--window-control-width);
    height: var(--titlebar-height);
    border-radius: 0;
  }

  .control:hover {
    background: var(--color-line-10);
  }

  .close:hover {
    background: var(--color-danger);
    color: var(--color-on-danger);
  }

  .control:focus-visible,
  .close:focus-visible {
    outline-offset: -2px;
  }

  /* Asa para reordenar */
  .handle {
    width: 24px;
    border-radius: var(--radius-6);
    color: var(--color-text-faint);
    cursor: grab;
    touch-action: none;
  }
</style>
