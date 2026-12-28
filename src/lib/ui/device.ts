/** Phones run only what comes with the app, and have no terminal. */
export const isPhone = /android|iphone|ipad/i.test(navigator.userAgent);
