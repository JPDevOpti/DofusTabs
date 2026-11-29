<!-- Casilla de una cuenta en la barra lateral: icono de clase, insignias y nombre. -->
<script lang="ts">
  import type { Account } from "../../shared/accounts/account";
  import { classIconUrl } from "../../shared/accounts/class-icons";
  import { nameInitials } from "../../shared/accounts/initials";

  interface Props {
    account: Account;
    order: number;
    active: boolean;
    next: boolean;
    dragging: boolean;
    onselect: (id: string) => void;
    onpress: (id: string, event: PointerEvent) => void;
    onmovekey: (id: string, step: number) => void;
  }

  let { account, order, active, next, dragging, onselect, onpress, onmovekey }: Props = $props();

  const iconUrl = $derived(classIconUrl(account.className));

  // Reorden con Alt y las flechas
  function keydown(event: KeyboardEvent) {
    if (!event.altKey) return;
    const step = event.key === "ArrowUp" ? -1 : event.key === "ArrowDown" ? 1 : 0;
    if (step === 0) return;
    event.preventDefault();
    onmovekey(account.id, step);
  }
</script>

<button
  type="button"
  class:active
  class:dragging
  data-account={account.id}
  aria-pressed={active}
  aria-keyshortcuts="Alt+ArrowUp Alt+ArrowDown"
  title="Arrastra para cambiar el orden"
  onclick={() => onselect(account.id)}
  onpointerdown={(event) => onpress(account.id, event)}
  onkeydown={keydown}
>
  <span class="slot">
    <span class="face">
      {#if iconUrl}
        <img src={iconUrl} alt={account.className} width="48" height="48" draggable="false" />
      {:else}
        {nameInitials(account.name)}
      {/if}
    </span>
    <span class="badge order">{order}</span>
    {#if account.primary}
      <span class="badge primary">
        <svg role="img" aria-label="Cuenta principal" width="10" height="10" viewBox="0 0 24 24">
          <path
            d="M12 2.5l2.9 6.1 6.6.9-4.8 4.6 1.2 6.6L12 17.6l-5.9 3.1 1.2-6.6L2.5 9.5l6.6-.9z"
          />
        </svg>
      </span>
    {/if}
    {#if next}
      <span class="badge next">
        <svg
          role="img"
          aria-label="Siguiente en el ciclo"
          width="10"
          height="10"
          viewBox="0 0 24 24"
          fill="none"
          stroke-width="2.5"
          stroke-linecap="round"
          stroke-linejoin="round"
        >
          <path d="M5 12h14M13 6l6 6-6 6" />
        </svg>
      </span>
    {/if}
  </span>
  <span class="name">{account.name}</span>
</button>

<style>
  button {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
    padding: 4px 0;
    border: 0;
    background: transparent;
    cursor: pointer;
    touch-action: none;
    user-select: none;
  }

  button.dragging {
    opacity: 0.6;
    cursor: grabbing;
  }

  button:hover .face {
    filter: brightness(1.25);
  }

  button:active {
    transform: scale(0.97);
  }

  .slot {
    position: relative;
    display: block;
    width: var(--tile-size);
    height: var(--tile-size);
  }

  .face {
    display: flex;
    align-items: center;
    justify-content: center;
    width: var(--tile-size);
    height: var(--tile-size);
    border-radius: var(--radius-12);
    background: var(--color-raised);
    box-shadow: 0 0 0 1px var(--color-line-08);
    font-size: var(--text-16);
    font-weight: 700;
    letter-spacing: -0.01em;
    color: var(--color-text-faint);
  }

  .active .face {
    box-shadow:
      0 0 0 2px var(--color-chrome),
      0 0 0 4px var(--color-accent);
    color: var(--color-text);
  }

  img {
    display: block;
    width: 100%;
    height: 100%;
    border-radius: inherit;
    object-fit: cover;
  }

  /* Insignias */
  .badge {
    position: absolute;
    display: flex;
    align-items: center;
    justify-content: center;
    width: var(--badge-size);
    height: var(--badge-size);
    border-radius: var(--radius-9);
    background: var(--color-chrome);
    box-shadow: 0 0 0 1px var(--color-line-16);
  }

  .order {
    top: -5px;
    left: -5px;
    font-family: var(--font-mono);
    font-size: var(--text-11);
    font-weight: 500;
    font-variant-numeric: tabular-nums;
    color: var(--color-text-muted);
  }

  .primary {
    top: -5px;
    right: -5px;
    box-shadow: 0 0 0 1px var(--color-accent-ring);
    fill: var(--color-accent);
  }

  .next {
    right: -5px;
    bottom: -5px;
    stroke: var(--color-text);
  }

  .name {
    max-width: 68px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: var(--text-11);
    font-weight: 500;
    line-height: 1.3;
    color: var(--color-text-muted);
  }

  .active .name {
    font-weight: 600;
    color: var(--color-text);
  }
</style>
