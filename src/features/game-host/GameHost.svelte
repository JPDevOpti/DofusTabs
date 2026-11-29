<!-- Área de juego: pantalla de inicio sin cuentas o panel de la cuenta activa. -->
<script lang="ts">
  import type { Account } from "../../shared/accounts/account";
  import DockedPlaceholder from "./DockedPlaceholder.svelte";
  import EmptyStart from "./EmptyStart.svelte";

  interface Props {
    accounts: readonly Account[];
    activeId: string | null;
  }

  let { accounts, activeId }: Props = $props();

  const activeIndex = $derived(accounts.findIndex((account) => account.id === activeId));
</script>

{#if activeIndex === -1}
  <main class="empty">
    <EmptyStart />
  </main>
{:else}
  <main>
    <DockedPlaceholder
      account={accounts[activeIndex]}
      order={activeIndex + 1}
      total={accounts.length}
    />
  </main>
{/if}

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
