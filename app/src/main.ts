import { mount } from 'svelte';
import '@fontsource-variable/red-hat-display';
import '@fontsource-variable/red-hat-text';
import './app.css';
import App from './App.svelte';

export default mount(App, { target: document.getElementById('app')! });
