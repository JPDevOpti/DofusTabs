<!-- Interruptor de encendido y apagado sobre una casilla real. -->
<script lang="ts">
  interface Props {
    checked: boolean;
    label: string;
  }

  let { checked = $bindable(), label }: Props = $props();
</script>

<label>
  <input type="checkbox" bind:checked aria-label={label} />
  <span></span>
</label>

<style>
  label {
    position: relative;
    display: inline-flex;
    flex: 0 0 40px;
    align-items: center;
    width: 40px;
    height: var(--control-height);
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

  span {
    position: relative;
    display: block;
    width: 40px;
    height: 24px;
    border-radius: 12px;
    background: var(--color-well);
    box-shadow: 0 0 0 1px var(--color-line-18);
    transition: background-color 140ms;
  }

  span::after {
    content: "";
    position: absolute;
    top: 3px;
    left: 3px;
    width: 18px;
    height: 18px;
    border-radius: 9px;
    background: var(--color-text-faint);
    transition:
      transform 140ms cubic-bezier(0.23, 1, 0.32, 1),
      background-color 140ms;
  }

  input:checked + span {
    background: var(--color-accent);
    box-shadow: none;
  }

  input:checked + span::after {
    transform: translateX(16px);
    background: var(--color-on-accent);
  }

  input:focus-visible + span {
    outline: var(--focus-ring);
    outline-offset: 2px;
  }

  @media (prefers-reduced-motion: reduce) {
    span,
    span::after {
      transition: none;
    }
  }
</style>
