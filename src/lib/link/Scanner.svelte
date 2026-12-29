<script lang="ts">
  import { frameLoop, QRCanvas, rearCamera, type QRCamera } from 'qr/dom.js';
  import { t } from '../language/language.svelte';
  import { notices } from '../ui/notices.svelte';
  import { readLink, type What } from './qr';

  interface Props {
    what?: What;
    onfound: (code: string, address: string) => void;
    onclose: () => void;
  }

  let { what, onfound, onclose }: Props = $props();

  /** The camera is on only as long as its picture is here. */
  function scan(video: HTMLVideoElement) {
    const canvas = new QRCanvas({}, { cropToSquare: false });
    let camera: QRCamera | undefined;
    let stopLoop = () => {};
    let isOver = false;

    const end = () => {
      isOver = true;
      stopLoop();
      camera?.stop();
    };

    async function look() {
      const text = await camera?.readFrame(canvas, true);
      const found = typeof text === 'string' ? readLink(text, what) : undefined;
      if (!found || isOver) return;
      end();
      onfound(found.code, found.address);
    }

    rearCamera(video).then(
      (opened) => {
        camera = opened;
        // The person was faster than the camera.
        if (isOver) camera.stop();
        else stopLoop = frameLoop(() => void look(), video);
      },
      () => {
        if (isOver) return;
        notices.fail(
          t('The camera cannot be used. Allow it in the settings of your phone, or type the code.'),
        );
        onclose();
      },
    );
    return end;
  }
</script>

<video {@attach scan} aria-label={t('Camera')}></video>
<button type="button" onclick={onclose}>{t('Cancel')}</button>

<style>
  video {
    display: block;
    width: 100%;
    max-width: 22rem;
    aspect-ratio: 1;
    margin-bottom: 12px;
    object-fit: cover;
    background: var(--surface);
    border-radius: 8px;
  }
</style>
