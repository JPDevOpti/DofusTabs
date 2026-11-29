<!-- Ventana de configuración: cabecera, pestañas, contenido y pie. -->
<script lang="ts">
  import IconButton from "../../shared/ui/IconButton.svelte";
  import AccountsTab from "./AccountsTab.svelte";
  import BackgroundTab from "./BackgroundTab.svelte";
  import type { Settings } from "./settings-defaults";
  import ShortcutsTab from "./ShortcutsTab.svelte";
  import WindowTab from "./WindowTab.svelte";

  interface Props {
    settings: Settings;
    onreset: () => void;
    onclose: () => void;
  }

  let { settings = $bindable(), onreset, onclose }: Props = $props();

  const TABS = [
    { id: "shortcuts", label: "Atajos" },
    { id: "accounts", label: "Cuentas" },
    { id: "window", label: "Ventana" },
    { id: "background", label: "Segundo plano" },
  ] as const;

  let current = $state<(typeof TABS)[number]["id"]>("shortcuts");
</script>

<div class="panel">
  <header data-tauri-drag-region>
    <h1 data-tauri-drag-region>Configuración</h1>
    <IconButton label="Cerrar configuración" onclick={onclose}>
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

  <nav aria-label="Secciones">
    <div class="tabs">
      {#each TABS as tab (tab.id)}
        <button
          type="button"
          class="tab"
          aria-pressed={current === tab.id}
          onclick={() => (current = tab.id)}
        >
          {tab.label}
        </button>
      {/each}
    </div>
  </nav>

  <div class="content">
    {#if current === "shortcuts"}
      <ShortcutsTab bind:shortcuts={settings.shortcuts} />
    {:else if current === "accounts"}
      <AccountsTab bind:accounts={settings.accounts} bind:primaryId={settings.primaryId} />
    {:else if current === "window"}
      <WindowTab bind:options={settings.window} />
    {:else}
      <BackgroundTab bind:options={settings.background} />
    {/if}
  </div>

  <footer>
    <button type="button" class="reset" onclick={onreset}>Restablecer todo</button>
    <button type="button" class="done" onclick={onclose}>Listo</button>
  </footer>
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

  /* Pestañas */
  nav {
    padding: 0 24px 12px;
  }

  .tabs {
    display: flex;
    gap: 2px;
    padding: 4px;
    border-radius: var(--radius-12);
    background: var(--color-well);
    box-shadow: 0 0 0 1px var(--color-line-10);
  }

  .tab {
    flex: 1 1 0;
    height: var(--segment-height);
    padding: 0 8px;
    border: 0;
    border-radius: var(--radius-8);
    background: transparent;
    font-size: var(--text-13);
    font-weight: 500;
    color: var(--color-text-muted);
    cursor: pointer;
  }

  .tab:hover {
    color: var(--color-text);
  }

  .tab[aria-pressed="true"] {
    background: var(--color-raised);
    box-shadow: 0 0 0 1px var(--color-line-10);
    font-weight: 600;
    color: var(--color-text);
  }

  .content {
    flex: 1 1 0;
    min-height: 0;
    padding: 4px 24px 16px;
    overflow-y: auto;
  }

  /* Pie */
  footer {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    padding: 12px 24px;
    border-top: 1px solid var(--color-line-08);
  }

  footer button {
    height: var(--control-height);
    border: 0;
    border-radius: var(--radius-10);
    font-size: var(--text-14);
    cursor: pointer;
  }

  footer button:active {
    transform: scale(0.97);
  }

  .reset {
    padding: 0 16px;
    background: transparent;
    font-weight: 500;
    color: var(--color-text-muted);
  }

  .reset:hover {
    background: var(--color-raised);
    color: var(--color-text);
  }

  .done {
    padding: 0 24px;
    background: var(--color-accent);
    font-weight: 600;
    color: var(--color-on-accent);
  }

  .done:hover {
    background: var(--color-accent-hover);
  }
</style>
