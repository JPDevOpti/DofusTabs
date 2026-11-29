<!-- Tecla de un atajo, dibujada como una tecla física. -->
<script lang="ts">
  let { label }: { label: string } = $props();
</script>

<kbd>{label}</kbd>

<style>
  kbd {
    padding: 4px 8px;
    border-radius: var(--radius-6);
    background: var(--color-raised);
    box-shadow:
      inset 0 -1px 0 var(--color-key-shade),
      0 0 0 1px var(--color-line-10);
    font-family: var(--font-mono);
    font-size: var(--text-12);
    font-weight: 500;
    color: var(--color-text);
    white-space: nowrap;
  }
</style>
