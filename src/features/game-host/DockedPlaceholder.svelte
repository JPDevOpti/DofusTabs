<!-- Panel que marca dónde se acopla la ventana del juego de la cuenta activa. -->
<script lang="ts">
  import type { Account } from "../../shared/accounts/account";

  interface Props {
    account: Account;
    order: number;
    total: number;
  }

  let { account, order, total }: Props = $props();

  const position = $derived(`cuenta ${order} de ${total}`);
</script>

<div class="panel">
  <span class="label">Ventana del juego embebida</span>
  <span class="name">{account.name}</span>
  <span class="detail">{account.className ? `${account.className} · ${position}` : position}</span>
</div>

<style>
  .panel {
    display: flex;
    flex: 1 1 0;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 8px;
    min-width: 0;
    padding: 24px;
    border: 1px dashed var(--color-line-16);
    border-radius: var(--radius-6);
    text-align: center;
  }

  .label {
    font-family: var(--font-mono);
    font-size: var(--text-11);
    font-weight: 500;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--color-text-faint);
  }

  .name {
    font-size: var(--text-28);
    font-weight: 600;
    letter-spacing: -0.01em;
    line-height: 1.2;
  }

  .detail {
    font-size: var(--text-14);
    line-height: 1.5;
    color: var(--color-text-muted);
  }
</style>
