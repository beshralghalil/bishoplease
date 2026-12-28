import * as api from '../api';
import type { Desk } from '../desk.svelte';

/** What the back button of a phone does: closes what is open, then goes home, then leaves. */
export function goBack(desk: Desk) {
  const menu = document.querySelector<HTMLElement>(
    '[popover=auto]:popover-open, [popover=""]:popover-open',
  );
  if (menu) return menu.hidePopover();
  const dialogs = document.querySelectorAll<HTMLDialogElement>('dialog[open]');
  if (dialogs.length) return dialogs[dialogs.length - 1]!.close();
  if (desk.demo.isOn) return desk.demo.stop();
  if (desk.page === 'home') return void api.leave();
  desk.go(desk.page === 'course' || desk.page === 'train' ? 'learn' : 'home');
}
