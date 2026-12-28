import '@fontsource-variable/atkinson-hyperlegible-next/wght.css';
import '@fontsource-variable/readex-pro/wght.css';
import { mount } from 'svelte';
import App from './App.svelte';
import './app.css';
import './schemes.css';

mount(App, { target: document.body });
