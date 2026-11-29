<!-- Botón de un atajo: muestra la combinación y captura una nueva al pulsarlo. -->
<script lang="ts">
  import {
    formatShortcut,
    shortcutFromEvent,
    type Shortcut,
  } from "../../shared/shortcuts/shortcut";
  import Keycap from "../../shared/ui/Keycap.svelte";

  interface Props {
    value: Shortcut | null;
    capturing: boolean;
    name: string;
    compact?: boolean;
  }

  let { value = $bindable(), capturing = $bindable(), name, compact = false }: Props = $props();

  const keys = $derived(value ? formatShortcut(value) : []);
  const label = $derived.by(() => {
    if (capturing) return `Esperando la nueva combinación del atajo ${name}`;
    if (value) return `Cambiar atajo ${name}, ahora ${keys.join(" ")}`;
    return `Asignar atajo ${name}`;
  });

  function toggle(event: MouseEvent & { currentTarget: HTMLButtonElement }) {
    capturing = !capturing;
    event.currentTarget.focus();
  }

  function capture(event: KeyboardEvent) {
    if (!capturing) return;
    event.preventDefault();
    event.stopPropagation();
    if (event.key === "Escape") {
      capturing = false;
      return;
    }
    const shortcut = shortcutFromEvent(event);
    if (shortcut) {
      value = shortcut;
      capturing = false;
    }
  }
</script>

<button
  type="button"
  class:capturing
  class:compact
  aria-label={label}
  onclick={toggle}
  onkeydown={capture}
  onblur={() => (capturing = false)}
>
  {#if capturing}
    {compact ? "Presiona…" : "Presiona la combinación…"}
  {:else if value}
    {#each keys as key (key)}
      <Keycap label={key} />
    {/each}
  {:else}
    <span class="unset">Asignar</span>
  {/if}
</button>

<style>
  button {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 4px;
    min-width: 200px;
    height: var(--control-height);
    padding: 0 12px;
    overflow: hidden;
    border: 0;
    border-radius: var(--radius-10);
    background: var(--color-well);
    box-shadow: 0 0 0 1px var(--color-line-10);
    font-size: var(--text-13);
    font-weight: 500;
    cursor: pointer;
  }

  button:hover {
    box-shadow: 0 0 0 1px var(--color-line-28);
  }

  button:active {
    transform: scale(0.97);
  }

  .compact {
    flex: 0 0 88px;
    min-width: 0;
    padding: 0 8px;
  }

  .capturing,
  .capturing:hover {
    box-shadow: 0 0 0 2px var(--color-accent);
    color: var(--color-accent);
  }

  .unset {
    color: var(--color-text-faint);
  }
</style>
