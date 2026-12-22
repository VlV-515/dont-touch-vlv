<script lang="ts">
  import { actions } from '../lib/app.svelte';
  import type { ToggleKey } from '../lib/types';

  interface Props {
    key: ToggleKey;
    label: string;
    on: boolean;
    hint?: string;
    error?: string | null;
  }
  const { key, label, on, hint, error }: Props = $props();
</script>

<label class="line">
  <span>
    {label}
    {#if hint}<span class="hint">{hint}</span>{/if}
    {#if error}<span class="hint error" role="alert">{error}</span>{/if}
  </span>
  <input class="switch" type="checkbox" role="switch" checked={on} onchange={(event) => void actions.toggle(key, event.currentTarget.checked)} />
</label>

<style>
  .hint { display: block; }
  .error { color: var(--danger); }
</style>
