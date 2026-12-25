<script lang="ts" module>
  const ICONS = {
    add: 'M12 5v14M5 12h14',
    back: 'm14 6-6 6 6 6',
    close: 'm6 6 12 12M18 6 6 18',
    copy: 'M9 9h11v11H9zM5 15H4V4h11v1',
    down: 'm6 9 6 6 6-6',
    first: 'M7 6v12m11-12-7 6 7 6',
    flip: 'M8 20V5L4 9m12-5v15l4-4',
    forward: 'm10 6 6 6-6 6',
    last: 'M17 6v12M6 6l7 6-7 6',
    name: 'M4 4h8l8 8-8 8-8-8zM8.5 8.5v.01',
    open: 'M3 6h6l2 2h10v11H3z',
    play: 'M8 5v14l11-7z',
    promote: 'M12 20V5M6 11l6-6 6 6',
    redo: 'M20 9H9a5 5 0 0 0 0 10h4m7-10-4-4m4 4-4 4',
    right: 'm9 6 6 6-6 6',
    settings:
      'M4 7h9m5 0h2M4 17h2m5 0h9M13 7a2.5 2.5 0 1 0 5 0 2.5 2.5 0 1 0-5 0M6 17a2.5 2.5 0 1 0 5 0 2.5 2.5 0 1 0-5 0',
    share: 'M12 15V4M8 8l4-4 4 4M5 13v7h14v-7',
    trash: 'M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13',
    undo: 'M4 9h11a5 5 0 0 1 0 10h-4M4 9l4-4M4 9l4 4',
  };
  export type IconName = keyof typeof ICONS;
</script>

<script lang="ts">
  let { name }: { name: IconName } = $props();
</script>

<svg viewBox="0 0 24 24" aria-hidden="true"><path d={ICONS[name]} /></svg>

<style>
  svg {
    display: block;
    flex: none;
    width: 1.25em;
    height: 1.25em;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>
