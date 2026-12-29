<script lang="ts">
  import { t } from '../language/language.svelte';
  import { isPhone } from '../ui/device';

  /** What comes with the app. What you download says it on its own page. */
  const PARTS = [
    ...(isPhone
      ? [
          {
            name: t('Stockfish'),
            about: t('The engine, by the Stockfish developers. GPL-3.0.'),
            url: 'https://github.com/official-stockfish/Stockfish',
          },
        ]
      : []),
    {
      name: 'chessground',
      about: t('The board, by Lichess. GPL-3.0 or later.'),
      url: 'https://github.com/lichess-org/chessground',
    },
    {
      name: t('Pieces'),
      about: t(
        'Cburnett by Colin M.L. Burnett and Merida by Armando Hernandez Marroquin, GPL-2.0 or later. Chessnut by Alexis Luengas, Apache-2.0. Fantasy, Celtic and Spatial by Maurizio Monge, MIT. RhosGFX, CC0.',
      ),
      url: 'https://github.com/lichess-org/lila/tree/master/public/piece',
    },
    {
      name: t('Names of openings'),
      about: t('Collected by Lichess. CC0.'),
      url: 'https://github.com/lichess-org/chess-openings',
    },
    {
      name: 'Fenshot',
      about: t('Finds and reads boards in pictures, by Danubian Research. MIT.'),
      url: 'https://github.com/scoriiu/fenshot',
    },
    {
      name: t('Sounds'),
      about: t('Recorded by MattyCauldron, IENBA and JJTaynos. CC0.'),
      url: 'https://freesound.org/people/MattyCauldron/sounds/765866/',
    },
    {
      name: t('Atkinson Hyperlegible Next'),
      about: t('The font, by the Braille Institute. SIL Open Font License 1.1.'),
      url: 'https://github.com/googlefonts/atkinson-hyperlegible-next',
    },
    {
      name: 'Readex Pro',
      about: t('The Arabic letters, by the Readex Pro Project Authors. SIL Open Font License 1.1.'),
      url: 'https://github.com/ThomasJockin/readexpro',
    },
  ];
</script>

<p>
  {t(
    'Bishop, Please is free software. You may use, share and change it under the GPL-3.0 or any later version. It comes without any warranty.',
  )}
</p>
<p class="muted url" dir="auto">https://github.com/beshralghalil/bishoplease</p>
<h3>{t('Made with')}</h3>
<dl>
  {#each PARTS as { name, about, url } (name)}
    <dt>{name}</dt>
    <dd>{about} <span class="muted url" dir="auto">{url}</span></dd>
  {/each}
</dl>
<p class="muted">
  {t(
    'The libraries behind it, and their licences, are listed in Cargo.lock and pnpm-lock.yaml in the source code.',
  )}
</p>

<style>
  h3 {
    margin-block: 16px 4px;
    font-size: 1rem;
  }

  p + p {
    margin-top: 6px;
  }

  dl {
    margin: 0 0 12px;
  }

  dt {
    margin-top: 10px;
    font-weight: 600;
  }

  dd {
    margin: 0;
  }

  .url {
    display: block;
    overflow-wrap: anywhere;
    user-select: text;
  }
</style>
