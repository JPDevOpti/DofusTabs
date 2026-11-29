<!-- Barra lateral: cuentas abiertas, botón de configuración y botón de versión. -->
<script lang="ts">
  import { tick } from "svelte";
  import type { Account } from "../../shared/accounts/account";
  import { nextInCycle } from "../../shared/accounts/cycle";
  import IconButton from "../../shared/ui/IconButton.svelte";
  import { versionLabel } from "../../shared/version/version-label";
  import AccountTile from "./AccountTile.svelte";

  interface Props {
    accounts: readonly Account[];
    activeId: string | null;
    onselect: (id: string) => void;
    onmove: (id: string, to: number) => void;
    onopensettings: () => void;
    onopenchangelog: () => void;
  }

  let { accounts, activeId, onselect, onmove, onopensettings, onopenchangelog }: Props = $props();

  const version = versionLabel(__APP_VERSION__);

  const DRAG_THRESHOLD = 6;

  const nextId = $derived(nextInCycle(accounts, activeId)?.id);

  let list = $state<HTMLElement>();
  let pressed = $state<{ id: string; y: number } | null>(null);
  let dragging = $state<string | null>(null);
  let dragged = false;

  function press(id: string, event: PointerEvent) {
    if (event.button !== 0) return;
    dragged = false;
    pressed = { id, y: event.clientY };
  }

  function release() {
    pressed = null;
    dragging = null;
  }

  // Arrastre con el puntero
  function drag(event: PointerEvent) {
    if (!pressed || !list) return;
    if (event.buttons === 0) {
      release();
      return;
    }
    if (!dragging && Math.abs(event.clientY - pressed.y) < DRAG_THRESHOLD) return;
    dragging = pressed.id;
    dragged = true;
    const tiles = [...list.querySelectorAll<HTMLElement>("[data-account]")];
    const over = tiles.findIndex((tile) => {
      const box = tile.getBoundingClientRect();
      return event.clientY >= box.top && event.clientY < box.bottom;
    });
    if (over !== -1) onmove(pressed.id, over);
  }

  // Reorden con el teclado
  async function moveWithKeys(id: string, step: number) {
    onmove(id, accounts.findIndex((account) => account.id === id) + step);
    await tick();
    list?.querySelector<HTMLElement>(`[data-account="${id}"]`)?.focus();
  }

  function select(id: string) {
    if (dragged) {
      dragged = false;
      return;
    }
    onselect(id);
  }
</script>

<svelte:window onpointermove={drag} onpointerup={release} />

<aside aria-label="Cuentas abiertas">
  {#if accounts.length === 0}
    <div class="empty">
      <span class="placeholder" aria-hidden="true"></span>
      <span class="empty-label">Sin cuentas</span>
    </div>
  {:else}
    <div class="tiles" bind:this={list}>
      {#each accounts as account, index (account.id)}
        <AccountTile
          {account}
          order={index + 1}
          active={account.id === activeId}
          next={account.id === nextId}
          dragging={account.id === dragging}
          onselect={select}
          onpress={press}
          onmovekey={moveWithKeys}
        />
      {/each}
    </div>
  {/if}

  <div class="footer">
    <IconButton label="Abrir configuración" variant="wide" onclick={onopensettings}>
      <svg
        aria-hidden="true"
        width="20"
        height="20"
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        stroke-width="1.75"
        stroke-linecap="round"
        stroke-linejoin="round"
      >
        <path
          d="M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z"
        /><circle cx="12" cy="12" r="3" />
      </svg>
    </IconButton>
    <button
      type="button"
      class="version"
      aria-label={`Novedades de la ${version}`}
      onclick={onopenchangelog}
    >
      {version}
    </button>
  </div>
</aside>

<style>
  aside {
    display: flex;
    flex: 0 0 var(--sidebar-width);
    flex-direction: column;
    border-right: 1px solid var(--color-line-08);
    background: var(--color-chrome);
  }

  .tiles {
    display: flex;
    flex: 1 1 0;
    flex-direction: column;
    gap: 12px;
    min-height: 0;
    padding: 16px 8px;
    overflow-y: auto;
  }

  /* Sin cuentas */
  .empty {
    display: flex;
    flex: 1 1 0;
    flex-direction: column;
    align-items: center;
    gap: 6px;
    min-height: 0;
    padding: 20px 8px 16px;
  }

  .placeholder {
    display: block;
    width: var(--tile-size);
    height: var(--tile-size);
    border: 1px dashed var(--color-line-22);
    border-radius: var(--radius-12);
  }

  .empty-label {
    font-size: var(--text-11);
    font-weight: 500;
    line-height: 1.3;
    color: var(--color-text-faint);
  }

  /* Pie */
  .footer {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    padding: 8px 8px 10px;
    border-top: 1px solid var(--color-line-08);
  }

  .version {
    width: 64px;
    height: 24px;
    padding: 0;
    border: 0;
    border-radius: var(--radius-6);
    background: transparent;
    font-family: var(--font-mono);
    font-size: var(--text-11);
    font-weight: 500;
    color: var(--color-text-faint);
    cursor: pointer;
  }

  .version:hover {
    background: var(--color-raised);
    color: var(--color-text);
  }

  .version:active {
    transform: scale(0.97);
  }
</style>
