<script lang="ts">
  import { connections, showConnectionDialog, activeConnection } from '$lib/stores';
  import { invoke } from '@tauri-apps/api/core';
  import type { ConnectionConfig } from '$lib/types';

  let config: ConnectionConfig = $state({
    name: '',
    kind: 'Postgres',
    host: 'localhost',
    port: 5432,
    database: '',
    username: 'postgres',
    password: '',
    ssl_mode: 'Prefer',
  });

  let testResult = $state<string | null>(null);
  let testLoading = $state(false);
  let connecting = $state(false);
  let error = $state<string | null>(null);

  function handleKindChange(kind: string) {
    config.kind = kind as ConnectionConfig['kind'];
    if (kind === 'Postgres') config.port = 5432;
    else if (kind === 'MySQL') config.port = 3306;
    else config.port = undefined;
  }

  async function handleTest() {
    testLoading = true;
    testResult = null;
    error = null;
    try {
      const result = await invoke<string>('test_connection', { config });
      testResult = result;
    } catch (e: any) {
      error = String(e);
    } finally {
      testLoading = false;
    }
  }

  async function handleConnect() {
    if (!config.name) {
      error = 'Connection name is required';
      return;
    }
    connecting = true;
    error = null;
    try {
      await invoke('connect', { config });
      connections.update(m => {
        m.set(config.name, { ...config });
        return new Map(m);
      });
      activeConnection.set(config.name);
      showConnectionDialog.set(false);
    } catch (e: any) {
      error = String(e);
    } finally {
      connecting = false;
    }
  }

  function close() {
    showConnectionDialog.set(false);
  }
</script>

<div class="overlay" onclick={close}>
  <div class="dialog" onclick={(e) => e.stopPropagation()}>
    <div class="dialog-header">
      <h2>New Connection</h2>
      <button class="close-btn" onclick={close}>✕</button>
    </div>

    <div class="dialog-body">
      {#if error}
        <div class="error-msg">{error}</div>
      {/if}

      <div class="field">
        <label>Connection Name</label>
        <input type="text" bind:value={config.name} placeholder="My Database" />
      </div>

      <div class="field">
        <label>Database Type</label>
        <div class="kind-select">
          {#each ['Postgres', 'MySQL', 'SQLite'] as kind}
            <button
              class="kind-btn"
              class:active={config.kind === kind}
              onclick={() => handleKindChange(kind)}
            >
              {#if kind === 'Postgres'}🐘 {:else if kind === 'MySQL'}🐬 {:else}🗃️{/if}
              {kind}
            </button>
          {/each}
        </div>
      </div>

      {#if config.kind !== 'SQLite'}
        <div class="field-row">
          <div class="field flex-3">
            <label>Host</label>
            <input type="text" bind:value={config.host} placeholder="localhost" />
          </div>
          <div class="field flex-1">
            <label>Port</label>
            <input type="number" bind:value={config.port} />
          </div>
        </div>

        <div class="field">
          <label>Database</label>
          <input type="text" bind:value={config.database} placeholder="database name" />
        </div>

        <div class="field-row">
          <div class="field flex-1">
            <label>Username</label>
            <input type="text" bind:value={config.username} placeholder="user" />
          </div>
          <div class="field flex-1">
            <label>Password</label>
            <input type="password" bind:value={config.password} placeholder="password" />
          </div>
        </div>
      {:else}
        <div class="field">
          <label>Database File</label>
          <input type="text" bind:value={config.file_path} placeholder="/path/to/database.db" />
        </div>
      {/if}
    </div>

    <div class="dialog-footer">
      {#if testResult}
        <span class="test-success">✅ {testResult}</span>
      {/if}
      <div class="footer-actions">
        <button class="btn btn-secondary" onclick={handleTest} disabled={testLoading}>
          {testLoading ? 'Testing...' : 'Test Connection'}
        </button>
        <button class="btn btn-primary" onclick={handleConnect} disabled={connecting}>
          {connecting ? 'Connecting...' : 'Connect'}
        </button>
      </div>
    </div>
  </div>
</div>

<style>
  .overlay {
    position: fixed;
    top: 0;
    left: 0;
    right: 0;
    bottom: 0;
    background: rgba(0,0,0,0.6);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 100;
  }

  .dialog {
    background: var(--bg-secondary);
    border-radius: 12px;
    width: 500px;
    max-width: 90vw;
    border: 1px solid var(--border);
    box-shadow: 0 20px 60px rgba(0,0,0,0.5);
  }

  .dialog-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 1rem 1.5rem;
    border-bottom: 1px solid var(--border);
  }

  .dialog-header h2 {
    font-size: 1.1rem;
  }

  .close-btn {
    background: none;
    border: none;
    color: var(--text-secondary);
    font-size: 1.2rem;
    cursor: pointer;
  }

  .dialog-body {
    padding: 1.5rem;
    display: flex;
    flex-direction: column;
    gap: 1rem;
  }

  .field {
    display: flex;
    flex-direction: column;
    gap: 0.3rem;
  }

  .field label {
    font-size: 0.8rem;
    color: var(--text-secondary);
  }

  .field input, .field select {
    padding: 0.5rem 0.75rem;
    background: var(--bg-tertiary);
    border: 1px solid var(--border);
    border-radius: 6px;
    color: var(--text-primary);
    font-size: 0.9rem;
  }

  .field input:focus {
    outline: none;
    border-color: var(--accent);
  }

  .field-row {
    display: flex;
    gap: 1rem;
  }

  .flex-1 { flex: 1; }
  .flex-3 { flex: 3; }

  .kind-select {
    display: flex;
    gap: 0.5rem;
  }

  .kind-btn {
    flex: 1;
    padding: 0.5rem;
    background: var(--bg-tertiary);
    border: 1px solid var(--border);
    border-radius: 6px;
    color: var(--text-primary);
    cursor: pointer;
    font-size: 0.85rem;
    transition: all 0.2s;
  }

  .kind-btn.active {
    background: var(--accent);
    border-color: var(--accent);
    color: white;
  }

  .kind-btn:hover:not(.active) {
    background: var(--bg-primary);
  }

  .test-success {
    font-size: 0.85rem;
    color: var(--success);
  }

  .error-msg {
    background: rgba(239, 68, 68, 0.1);
    border: 1px solid var(--error);
    color: var(--error);
    padding: 0.5rem 0.75rem;
    border-radius: 6px;
    font-size: 0.85rem;
  }

  .dialog-footer {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 1rem 1.5rem;
    border-top: 1px solid var(--border);
  }

  .footer-actions {
    display: flex;
    gap: 0.75rem;
  }

  .btn {
    padding: 0.5rem 1rem;
    border: none;
    border-radius: 6px;
    font-size: 0.85rem;
    font-weight: 500;
    cursor: pointer;
    transition: all 0.2s;
  }

  .btn:disabled {
    opacity: 0.6;
    cursor: not-allowed;
  }

  .btn-primary {
    background: var(--accent);
    color: white;
  }

  .btn-primary:hover:not(:disabled) {
    background: var(--accent-hover);
  }

  .btn-secondary {
    background: var(--bg-tertiary);
    color: var(--text-primary);
  }

  .btn-secondary:hover:not(:disabled) {
    background: var(--border);
  }
</style>
