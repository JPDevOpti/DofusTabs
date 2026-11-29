<!-- Área de juego: pantalla de inicio sin cuentas o panel de la cuenta activa, y aviso de su rectángulo. -->
<script lang="ts">
  import type { Account } from "../../shared/accounts/account";
  import type { GameArea } from "../../shared/ipc/accounts";
  import DockedPlaceholder from "./DockedPlaceholder.svelte";
  import EmptyStart from "./EmptyStart.svelte";

  interface Props {
    accounts: readonly Account[];
    activeId: string | null;
    onarea: (area: GameArea) => void;
  }

  let { accounts, activeId, onarea }: Props = $props();

  const activeIndex = $derived(accounts.findIndex((account) => account.id === activeId));

  let host = $state<HTMLElement>();

  // Rectángulo del área dentro de la ventana
  function reportArea() {
    if (!host) return;
    const box = host.getBoundingClientRect();
    onarea({
      x: Math.round(box.left),
      y: Math.round(box.top),
      width: Math.round(box.width),
      height: Math.round(box.height),
    });
  }

  $effect(() => {
    if (!host) return;
    reportArea();
    const observer = new ResizeObserver(reportArea);
    observer.observe(host);
    return () => observer.disconnect();
  });
</script>

<svelte:window onresize={reportArea} />

<main bind:this={host} class:empty={activeIndex === -1}>
  {#if activeIndex === -1}
    <EmptyStart />
  {:else}
    <DockedPlaceholder
      account={accounts[activeIndex]}
      order={activeIndex + 1}
      total={accounts.length}
    />
  {/if}
</main>

<style>
  main {
    display: flex;
    flex: 1 1 0;
    min-width: 0;
    padding: 16px;
    background: var(--color-stage);
  }

  .empty {
    align-items: center;
    justify-content: center;
    padding: 48px;
  }
</style>
