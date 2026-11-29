<!-- Selector de una opción entre varias, sobre botones de radio reales. -->
<script lang="ts" generics="Value extends string">
  interface Props {
    label: string;
    name: string;
    options: readonly { value: Value; label: string }[];
    value: Value;
  }

  let { label, name, options, value = $bindable() }: Props = $props();
</script>

<span class="group" role="radiogroup" aria-label={label}>
  {#each options as option (option.value)}
    <label>
      <input type="radio" {name} value={option.value} bind:group={value} />
      <span>{option.label}</span>
    </label>
  {/each}
</span>

<style>
  .group {
    display: flex;
    gap: 2px;
    padding: 4px;
    border-radius: var(--radius-12);
    background: var(--color-well);
    box-shadow: 0 0 0 1px var(--color-line-10);
  }

  label {
    position: relative;
    display: flex;
    cursor: pointer;
  }

  input {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    margin: 0;
    opacity: 0;
    cursor: pointer;
  }

  label span {
    display: flex;
    align-items: center;
    height: var(--segment-height);
    padding: 0 14px;
    border-radius: var(--radius-8);
    font-size: var(--text-13);
    font-weight: 500;
    color: var(--color-text-muted);
  }

  input:checked + span {
    background: var(--color-raised);
    box-shadow: 0 0 0 1px var(--color-line-10);
    color: var(--color-text);
    font-weight: 600;
  }

  input:focus-visible + span {
    outline: var(--focus-ring);
    outline-offset: 2px;
  }
</style>
