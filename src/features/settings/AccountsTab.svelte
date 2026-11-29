<!-- Pestaña Cuentas: orden del ciclo, pertenencia al ciclo, atajo directo y cuenta principal. -->
<script lang="ts">
  import { tick } from "svelte";
  import { classIconUrl } from "../../shared/accounts/class-icons";
  import IconButton from "../../shared/ui/IconButton.svelte";
  import Switch from "../../shared/ui/Switch.svelte";
  import Card from "./Card.svelte";
  import type { AccountSettings } from "./settings-defaults";
  import ShortcutButton from "./ShortcutButton.svelte";

  interface Props {
    accounts: AccountSettings[];
    primaryId: string | null;
  }

  let { accounts = $bindable(), primaryId = $bindable() }: Props = $props();

  let capturing = $state<string | null>(null);
  let dragging = $state<string | null>(null);
  let list = $state<HTMLElement>();

  function setCapturing(id: string, on: boolean) {
    if (on) {
      capturing = id;
    } else if (capturing === id) {
      capturing = null;
    }
  }

  function move(from: number, to: number) {
    if (to < 0 || to >= accounts.length || to === from) return;
    const reordered = [...accounts];
    reordered.splice(to, 0, ...reordered.splice(from, 1));
    accounts = reordered;
  }

  // Arrastre con el puntero
  function drag(event: PointerEvent) {
    if (!dragging || !list) return;
    if (event.buttons === 0) {
      dragging = null;
      return;
    }
    const rows = [...list.querySelectorAll<HTMLElement>("[data-account]")];
    const over = rows.findIndex((row) => {
      const box = row.getBoundingClientRect();
      return event.clientY >= box.top && event.clientY < box.bottom;
    });
    if (over !== -1) {
      move(
        accounts.findIndex((account) => account.id === dragging),
        over,
      );
    }
  }

  // Reorden con el teclado
  async function moveWithKeys(event: KeyboardEvent, index: number) {
    const step = event.key === "ArrowUp" ? -1 : event.key === "ArrowDown" ? 1 : 0;
    if (step === 0) return;
    event.preventDefault();
    const id = accounts[index].id;
    move(index, index + step);
    await tick();
    list?.querySelector<HTMLElement>(`[data-account="${id}"] button`)?.focus();
  }
</script>

<svelte:window onpointermove={drag} onpointerup={() => (dragging = null)} />

<section aria-label="Cuentas">
  <Card>
    <div class="head">
      <span class="head-order">Orden del ciclo</span>
      <span class="head-cycle">En ciclo</span>
      <span class="head-shortcut">Atajo</span>
      <span class="head-primary">Principal</span>
    </div>

    <div bind:this={list}>
      {#each accounts as account, index (account.id)}
        {@const iconUrl = classIconUrl(account.className)}
        <div class="row" class:out={!account.inCycle} data-account={account.id}>
          <IconButton
            label={`Mover ${account.name} en el orden`}
            variant="handle"
            onpointerdown={() => (dragging = account.id)}
            onkeydown={(event) => moveWithKeys(event, index)}
          >
            <svg aria-hidden="true" width="10" height="16" viewBox="0 0 10 16" fill="currentColor">
              <circle cx="2" cy="3" r="1.4" /><circle cx="8" cy="3" r="1.4" /><circle
                cx="2"
                cy="8"
                r="1.4"
              /><circle cx="8" cy="8" r="1.4" /><circle cx="2" cy="13" r="1.4" /><circle
                cx="8"
                cy="13"
                r="1.4"
              />
            </svg>
          </IconButton>
          <span class="face">
            {#if iconUrl}
              <img src={iconUrl} alt="" width="36" height="36" draggable="false" />
            {:else}
              {account.className.slice(0, 2)}
            {/if}
          </span>
          <span class="text">
            <span class="name">{account.name}</span>
            <span class="detail">
              {#if capturing === account.id}
                Esc para cancelar
              {:else}
                {account.inCycle ? index + 1 : "Fuera del ciclo"} · {account.className}
              {/if}
            </span>
          </span>
          <span class="cycle">
            <Switch
              bind:checked={account.inCycle}
              label={`Incluir a ${account.name} en el ciclo`}
            />
          </span>
          <ShortcutButton
            bind:value={account.shortcut}
            bind:capturing={() => capturing === account.id, (on) => setCapturing(account.id, on)}
            name={`directo de ${account.name}`}
            compact
          />
          <label class="primary">
            <input type="radio" name="primary-account" value={account.id} bind:group={primaryId} />
            Principal
          </label>
        </div>
      {:else}
        <p class="none">No hay cuentas abiertas.</p>
      {/each}
    </div>
  </Card>
  <p class="hint">
    Arrastra una cuenta para cambiar su lugar. Las que están fuera del ciclo solo se abren con clic
    o con su atajo.
  </p>
</section>

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  /* Encabezado de columnas */
  .head {
    display: flex;
    align-items: center;
    gap: 12px;
    height: 32px;
    padding: 0 12px 0 8px;
    border-bottom: 1px solid var(--color-line-06);
    font-size: var(--text-11);
    font-weight: 500;
    letter-spacing: 0.04em;
    color: var(--color-text-faint);
  }

  .head-order {
    flex: 1 1 0;
    min-width: 0;
    padding-left: 36px;
  }

  .head-cycle {
    flex: 0 0 48px;
    text-align: center;
  }

  .head-shortcut {
    flex: 0 0 88px;
    text-align: center;
  }

  .head-primary {
    flex: 0 0 88px;
  }

  /* Fila de cuenta */
  .row {
    display: flex;
    align-items: center;
    gap: 12px;
    min-height: 56px;
    padding: 6px 12px 6px 8px;
  }

  .row:not(:last-child) {
    border-bottom: 1px solid var(--color-line-06);
  }

  .face {
    display: flex;
    flex: 0 0 36px;
    align-items: center;
    justify-content: center;
    height: 36px;
    border-radius: var(--radius-9);
    background: var(--color-raised);
    box-shadow: 0 0 0 1px var(--color-line-08);
    font-size: var(--text-13);
    font-weight: 700;
    color: var(--color-text);
  }

  img {
    display: block;
    width: 100%;
    height: 100%;
    border-radius: inherit;
    object-fit: cover;
  }

  .text {
    display: flex;
    flex: 1 1 0;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }

  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: var(--text-14);
    font-weight: 600;
  }

  .detail {
    font-size: var(--text-12);
    color: var(--color-text-muted);
  }

  /* Fuera del ciclo */
  .out .face {
    color: var(--color-text-faint);
  }

  .out img {
    opacity: var(--opacity-dimmed);
  }

  .out .name {
    color: var(--color-text-muted);
  }

  .cycle {
    display: flex;
    flex: 0 0 48px;
    justify-content: center;
  }

  .primary {
    display: flex;
    flex: 0 0 88px;
    align-items: center;
    gap: 8px;
    min-height: var(--control-height);
    font-size: var(--text-13);
    font-weight: 500;
    color: var(--color-text-muted);
    cursor: pointer;
  }

  .primary:has(input:checked) {
    color: var(--color-text);
  }

  .primary input {
    width: 16px;
    height: 16px;
    margin: 0;
    accent-color: var(--color-accent);
  }

  .none,
  .hint {
    margin: 0;
    font-size: var(--text-12);
    line-height: 1.5;
    color: var(--color-text-muted);
  }

  .none {
    padding: 16px;
  }
</style>
