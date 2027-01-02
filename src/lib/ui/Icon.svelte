<script lang="ts" module>
  const ICONS = {
    add: 'M12 5v14M5 12h14',
    back: 'm14 6-6 6 6 6',
    camera: 'M4 8h4l2-3h4l2 3h4v11H4zM12 10a3 3 0 1 0 0 6 3 3 0 1 0 0-6',
    clock: 'M12 4a8 8 0 1 0 0 16 8 8 0 1 0 0-16M12 8v4l3 2',
    close: 'm6 6 12 12M18 6 6 18',
    compare: 'M4 5h6v14H4zM14 5h6v14h-6z',
    copy: 'M9 9h11v11H9zM5 15H4V4h11v1',
    done: 'm5 12 5 5 9-10',
    down: 'm6 9 6 6 6-6',
    chart: 'M4 20h16M7 16v-4m5 4V5m5 11V9',
    download: 'M12 4v11m-5-5 5 5 5-5M5 20h14',
    engine: 'M7 7h10v10H7zM10 3v4m4-4v4m-4 10v4m4-4v4M3 10h4m-4 4h4m10-4h4m-4 4h4',
    edit: 'M4 20l1-5L16 4l4 4L9 19zM13.5 6.5l4 4',
    first: 'M7 6v12m11-12-7 6 7 6',
    filter: 'M4 6h16M7 12h10M10 18h4',
    flag: 'M6 21V4m0 1c4-2 7 2 12 0v9c-5 2-8-2-12 0',
    flip: 'M8 20V5L4 9m12-5v15l4-4',
    forward: 'm10 6 6 6-6 6',
    home: 'm4 11 8-7 8 7v9h-5v-6H9v6H4z',
    last: 'M17 6v12M6 6l7 6-7 6',
    learn: 'M12 7v13M12 7C10 5 7 4.5 3 5v13c4-.5 7 0 9 2 2-2 5-2.5 9-2V5c-4-.5-7 0-9 2',
    map: 'M4 6h16M4 12h5m0-6v12h11',
    move: 'M12 3v18M3 12h18M9 6l3-3 3 3M9 18l3 3 3-3M6 9l-3 3 3 3M18 9l3 3-3 3',
    moves: 'M4 6h2M4 12h2M4 18h2M10 6h10M10 12h10M10 18h10',
    more: 'M5 11a1 1 0 1 0 0 2 1 1 0 1 0 0-2M12 11a1 1 0 1 0 0 2 1 1 0 1 0 0-2M19 11a1 1 0 1 0 0 2 1 1 0 1 0 0-2',
    name: 'M4 4h8l8 8-8 8-8-8zM8.5 8.5v.01',
    open: 'M3 6h6l2 2h10v11H3z',
    person: 'M12 4a4 4 0 1 0 0 8 4 4 0 1 0 0-8M4 21c0-4.5 3.5-7 8-7s8 2.5 8 7',
    pause: 'M8 5v14M16 5v14',
    phone: 'M7 3h10v18H7zM11 18h2',
    play: 'M8 5v14l11-7z',
    promote: 'M12 20V5M6 11l6-6 6 6',
    redo: 'M20 9H9a5 5 0 0 0 0 10h4m7-10-4-4m4 4-4 4',
    right: 'm9 6 6 6-6 6',
    search: 'M10.5 4a6.5 6.5 0 1 0 0 13 6.5 6.5 0 1 0 0-13M15.5 15.5 20 20',
    settings:
      'M4 7h9m5 0h2M4 17h2m5 0h9M13 7a2.5 2.5 0 1 0 5 0 2.5 2.5 0 1 0-5 0M6 17a2.5 2.5 0 1 0 5 0 2.5 2.5 0 1 0-5 0',
    share: 'M12 15V4M8 8l4-4 4 4M5 13v7h14v-7',
    show: 'M3 12c3-5 6-7 9-7s6 2 9 7c-3 5-6 7-9 7s-6-2-9-7M12 9a3 3 0 1 0 0 6 3 3 0 1 0 0-6',
    skip: 'm6 6 8 6-8 6zM18 6v12',
    sync: 'M19 8a8 8 0 0 0-14 1M5 5v4h4m-4 7a8 8 0 0 0 14-1m0 4v-4h-4',
    trash: 'M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13',
    undo: 'M4 9h11a5 5 0 0 1 0 10h-4M4 9l4-4M4 9l4 4',
  };
  export type IconName = keyof typeof ICONS;
</script>

<script lang="ts">
  const TURNS: IconName[] = ['back', 'forward', 'right', 'undo', 'redo', 'skip'];

  let { name }: { name: IconName } = $props();
</script>

<svg viewBox="0 0 24 24" aria-hidden="true" class={{ turns: TURNS.includes(name) }}>
  <path d={ICONS[name]} />
</svg>

<style>
  /* Arrows point the way you read. What stays left to right, such as a board, has its own `dir`. */
  .turns:dir(rtl) {
    scale: -1 1;
  }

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
