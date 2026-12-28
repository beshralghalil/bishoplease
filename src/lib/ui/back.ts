import * as api from '../api';
import type { Desk } from '../desk.svelte';

/** What the back button of a phone does: closes what is open, then goes back a page, then leaves. */
export function goBack(desk: Desk) {
  const menu = document.querySelector<HTMLElement>(
    '[popover=auto]:popover-open, [popover=""]:popover-open',
  );
  if (menu) return menu.hidePopover();
  const dialogs = document.querySelectorAll<HTMLDialogElement>('dialog[open]');
  const dialog = dialogs[dialogs.length - 1];
  if (dialog) {
    const back = dialog.querySelector<HTMLElement>('[data-back]');
    return back ? back.click() : dialog.close();
  }
  if (desk.demo.isOn) return desk.demo.stop();
  if (desk.replay.isOn) return desk.replay.stop();
  if (desk.page === 'home') return void api.leave();
  desk.leave();
}
