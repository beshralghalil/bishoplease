<script lang="ts">
  import type { HTMLButtonAttributes } from 'svelte/elements';
  import Icon, { type IconName } from './Icon.svelte';

  interface Props extends HTMLButtonAttributes {
    icon: IconName;
    label: string;
    /** Shown in the tooltip. */
    shortcut?: string;
  }

  let { icon, label, shortcut, ...rest }: Props = $props();
</script>

<button
  type="button"
  class="quiet"
  aria-label={label}
  title={shortcut ? `${label} (${shortcut})` : label}
  {...rest}
>
  <Icon name={icon} />
</button>
