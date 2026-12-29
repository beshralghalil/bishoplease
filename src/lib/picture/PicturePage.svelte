<script lang="ts">
  import MiniBoard from '../board/MiniBoard.svelte';
  import { getDesk } from '../desk.svelte';
  import { speakPosition } from '../moves/notation';
  import Icon from '../ui/Icon.svelte';
  import Tabs from '../ui/Tabs.svelte';
  import CornerHandles from './CornerHandles.svelte';
  import ModelRow from './ModelRow.svelte';
  import { photos } from './models.svelte';
  import PictureButtons from './PictureButtons.svelte';
  import PictureFrame from './PictureFrame.svelte';
  import { picture, type PictureKind } from './picture.svelte';
  import SheetReader from './SheetReader.svelte';

  const desk = getDesk();

  const KINDS: { id: PictureKind; label: string }[] = [
    { id: 'screen', label: 'Screenshot' },
    { id: 'photo', label: 'Real board' },
    { id: 'sheet', label: 'Scoresheet' },
  ];
  const ABOUT = {
    screen: 'A screenshot or a drawn board, such as from a website or a book.',
    photo: 'A photo of a board, best from above.',
  };
  const isPhoto = $derived(picture.kind === 'photo');
</script>

<main class="page">
  <header>
    <button type="button" class="leave" onclick={desk.leave}>
      <span class="on-phone"><Icon name="back" /></span><span class="words">Back</span>
    </button>
    <h1>Read a picture</h1>
  </header>
  <Tabs
    label="Kind of picture"
    tabs={KINDS}
    controls="picture"
    isCompact
    bind:value={picture.kind}
  />
  <div class="content" id="picture" role="tabpanel" aria-labelledby="tab-{picture.kind}">
    {#if picture.kind === 'sheet'}
      <SheetReader />
    {:else}
      {#if isPhoto && !photos.isInstalled}
        <ul><ModelRow model={photos} /></ul>
      {/if}
      <PictureButtons isNext={!picture.shown} onpicture={picture.open} />
      {#if picture.shown}
        {const canvas = $derived(picture.shown)}
        <PictureFrame picture={canvas}>
          {#snippet handles()}
            <CornerHandles
              bind:corners={picture.corners}
              width={canvas.width}
              height={canvas.height}
              onmoved={() => (!isPhoto || picture.found) && picture.read()}
            />
          {/snippet}
          <section class="panel" aria-label="What was read">
            {#if picture.found}
              {const found = $derived(picture.found)}
              <MiniBoard fen={found.placement} orientation="white" marked={found.unsure} />
              <p class="visually-hidden">{speakPosition(found.placement)}</p>
              <p role="status">
                {found.unsure.length
                  ? 'Check the marked squares.'
                  : 'Drag the corners onto the board if this is wrong.'}
              </p>
              <div class="row">
                <button type="button" onclick={picture.turn}>
                  {isPhoto ? 'Turn' : 'Turn around'}
                </button>
                <button type="button" class="primary" onclick={() => desk.correct(found.placement)}>
                  Use this position
                </button>
              </div>
            {:else if picture.isReading}
              <p role="status">Reading…</p>
            {:else if isPhoto}
              <p>Drag the corners onto the outermost squares, without the frame.</p>
              <button
                type="button"
                class="primary"
                disabled={!photos.isInstalled}
                onclick={picture.read}
              >
                Read the board
              </button>
            {:else}
              <p role="status">No board found. Drag the corners onto the corners of the board.</p>
            {/if}
          </section>
        </PictureFrame>
      {:else}
        <p class="muted">{ABOUT[picture.kind]}</p>
      {/if}
    {/if}
  </div>
</main>

<style>
  header {
    display: flex;
    flex-direction: row-reverse;
    gap: 12px;
    align-items: baseline;
    justify-content: space-between;
  }

  .content {
    display: grid;
    gap: 20px;
    padding-top: 20px;
  }

  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  section {
    display: grid;
    gap: 14px;
    padding: 16px;
  }

  @media (max-width: 720px) {
    header {
      flex-direction: row;
      align-items: center;
      justify-content: start;
    }

    .leave {
      min-width: 44px;
      min-height: 44px;
      padding: 10px;
      background: none;
      border: 0;
    }
  }
</style>
