<script>
  let { value = '', open = false } = $props();
  let selected = $state(false);

  function handleClick() {
    if (!open) return;
    selected = !selected;
  }
</script>

<div
  class="board-cell {open ? 'open' : ''} {selected ? 'selected' : ''}"
  onclick={handleClick}
>
  {value}
</div>

<style>
  .board-cell {
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 4vh;
    font-weight: bold;
    color: #000;
    cursor: pointer;
  }
  .selected {
    background: #adf;
    mix-blend-mode: multiply;
  }
</style>