import { mount } from 'svelte';
import Cell from './Cell.svelte';

document.addEventListener('DOMContentLoaded', () => {
  document.querySelectorAll('[data-island="cell"]').forEach((el) => {
    mount(Cell, {
      target: el,
      props: {
        value: el.dataset.value,
        open: el.dataset.open === 'true',
      },
    });
  });
});