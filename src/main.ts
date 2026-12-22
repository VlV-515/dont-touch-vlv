import { mount } from 'svelte';
import App from './App.svelte';
import './app.css';
import { start } from './lib/app.svelte';

// The web view menu only offers "Reload". The code fields keep theirs, to paste.
window.addEventListener('contextmenu', (event) => {
  const field = event.target instanceof HTMLInputElement && event.target.type === 'password';
  if (!field) event.preventDefault();
});

void start();

export default mount(App, { target: document.getElementById('app')! });
