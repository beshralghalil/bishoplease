import { MediaQuery } from 'svelte/reactivity';

/** Phones run only what comes with the app, and have no terminal. */
export const isPhone = /android|iphone|ipad/i.test(navigator.userAgent);

/** The screen of a phone, or a window as narrow as one. The same width as in the styles. */
export const small = new MediaQuery('max-width: 720px');
