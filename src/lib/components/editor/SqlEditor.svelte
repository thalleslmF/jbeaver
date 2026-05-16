<script lang="ts">
  let { value, onUpdate, onExecute }: {
    value: string;
    onUpdate: (sql: string) => void;
    onExecute: () => void;
  } = $props();

  let textarea: HTMLTextAreaElement | undefined = $state();

  function handleInput(e: Event) {
    const target = e.target as HTMLTextAreaElement;
    onUpdate(target.value);
    autoResize();
  }

  function handleKeydown(e: KeyboardEvent) {
    if (e.ctrlKey && e.key === 'Enter') {
      e.preventDefault();
      onExecute();
    }
  }

  function autoResize() {
    if (textarea) {
      textarea.style.height = 'auto';
      textarea.style.height = Math.min(textarea.scrollHeight, 400) + 'px';
    }
  }
</script>

<textarea
  bind:this={textarea}
  class="sql-editor"
  {value}
  oninput={handleInput}
  onkeydown={handleKeydown}
  spellcheck={false}
  placeholder="Enter SQL query..."
  rows={5}
></textarea>

<style>
  .sql-editor {
    width: 100%;
    padding: 1rem;
    background: var(--bg-primary);
    color: var(--text-primary);
    border: none;
    outline: none;
    resize: vertical;
    font-family: 'JetBrains Mono', 'Fira Code', 'Cascadia Code', monospace;
    font-size: 0.9rem;
    line-height: 1.6;
    tab-size: 2;
    min-height: 150px;
  }

  .sql-editor::placeholder {
    color: var(--text-secondary);
    opacity: 0.5;
  }

  .sql-editor:focus {
    border-left: 3px solid var(--accent);
    padding-left: calc(1rem - 3px);
  }
</style>
