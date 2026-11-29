<!-- Barra superior de la ventana principal: zona de arrastre y controles de ventana. -->
<script lang="ts">
  import {
    closeWindow,
    minimizeWindow,
    toggleMaximizeWindow,
  } from "../../shared/ipc/window-controls";
  import IconButton from "../../shared/ui/IconButton.svelte";
</script>

<header data-tauri-drag-region>
  <span class="title" data-tauri-drag-region>DofusTabs</span>
  <div class="controls">
    <IconButton label="Minimizar" variant="control" onclick={minimizeWindow}>
      <svg
        aria-hidden="true"
        width="12"
        height="12"
        viewBox="0 0 12 12"
        fill="none"
        stroke="currentColor"
        stroke-width="1.25"
        stroke-linecap="round"
      >
        <path d="M2 6h8" />
      </svg>
    </IconButton>
    <IconButton label="Maximizar" variant="control" onclick={toggleMaximizeWindow}>
      <svg
        aria-hidden="true"
        width="12"
        height="12"
        viewBox="0 0 12 12"
        fill="none"
        stroke="currentColor"
        stroke-width="1.25"
      >
        <rect x="2.5" y="2.5" width="7" height="7" rx="1" />
      </svg>
    </IconButton>
    <IconButton label="Cerrar" variant="close" onclick={closeWindow}>
      <svg
        aria-hidden="true"
        width="12"
        height="12"
        viewBox="0 0 12 12"
        fill="none"
        stroke="currentColor"
        stroke-width="1.25"
        stroke-linecap="round"
      >
        <path d="M2.5 2.5l7 7M9.5 2.5l-7 7" />
      </svg>
    </IconButton>
  </div>
</header>

<style>
  header {
    display: flex;
    flex: 0 0 var(--titlebar-height);
    align-items: center;
    justify-content: space-between;
    border-bottom: 1px solid var(--color-line-08);
    background: var(--color-chrome);
  }

  .title {
    padding-left: 12px;
    font-size: var(--text-12);
    font-weight: 600;
    letter-spacing: 0.02em;
    color: var(--color-text-muted);
  }

  .controls {
    display: flex;
    height: var(--titlebar-height);
  }
</style>
