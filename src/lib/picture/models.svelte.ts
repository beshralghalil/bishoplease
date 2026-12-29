import * as api from '../api';
import { t } from '../language/language.svelte';
import { notices } from '../ui/notices.svelte';
import { tasks } from '../ui/tasks.svelte';

/** Something the app can only read after a download. */
export class PictureModel {
  isInstalled = $state(false);

  constructor(
    readonly id: string,
    readonly title: string,
    readonly about: string,
    readonly has: () => Promise<boolean>,
    readonly get: (onProgress: (done: number) => void) => Promise<void>,
  ) {}

  get task() {
    return tasks.of(this.id);
  }

  async refresh() {
    this.isInstalled = (await notices.attempt(this.has)) ?? false;
  }

  install = async () => {
    await notices.attempt(() => tasks.run(this.id, t(this.title), this.get));
    await this.refresh();
  };
}

export const photos = new PictureModel(
  'photos',
  'Photos of real boards',
  'Works best from above. ChessLens by zeljko1611, MIT. 3 MB.',
  api.hasPhotos,
  api.installPhotos,
);

export const sheets = new PictureModel(
  'sheets',
  'Handwritten scoresheets',
  'Reads most moves, and you check them. By Gerhard Trippen, MIT. 43 MB.',
  api.hasSheets,
  api.installSheets,
);
