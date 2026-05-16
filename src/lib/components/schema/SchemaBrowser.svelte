<script lang="ts">
  import { activeConnection, schemaTree, expandedNodes } from '$lib/stores';
  import { invoke } from '@tauri-apps/api/core';
  import type { DatabaseNode } from '$lib/types';

  let nodes = $state<DatabaseNode[]>([]);
  let loading = $state(false);
  let selectedConn = $state<string | null>(null);

  $effect(() => {
    selectedConn = $activeConnection;
    if (selectedConn) {
      loadSchema(selectedConn);
    } else {
      nodes = [];
    }
  });

  async function loadSchema(connName: string) {
    loading = true;
    try {
      const tree = await invoke<DatabaseNode[]>('get_schema_tree', { connName });
      nodes = tree;
    } catch (e) {
      console.error('Failed to load schema:', e);
    } finally {
      loading = false;
    }
  }

  function toggleNode(name: string) {
    expandedNodes.update(s => {
      const newSet = new Set(s);
      if (newSet.has(name)) {
        newSet.delete(name);
      } else {
        newSet.add(name);
      }
      return newSet;
    });
  }

  function getIcon(node: DatabaseNode): string {
    switch (node.kind) {
      case 'Database': return '🗄️';
      case 'Schema': return '📁';
      case 'Table': return '📋';
      case 'View': return '👁️';
      default: return '📄';
    }
  }

  function isExpanded(name: string): boolean {
    let expanded = false;
    expandedNodes.subscribe(s => { expanded = s.has(name); })();
    return expanded;
  }
</script>

<div class="schema-browser">
  {#if !selectedConn}
    <div class="empty-state">
      <p>Connect to a database to browse schema</p>
    </div>
  {:else if loading}
    <div class="loading">Loading schema...</div>
  {:else}
    <div class="tree">
      {#each nodes as node}
        <TreeNode {node} depth={0} {getIcon} {toggleNode} {isExpanded} />
      {/each}
    </div>
  {/if}
</div>

<script lang="ts" context="module">
  import TreeNode from './TreeNode.svelte';
</script>

<style>
  .schema-browser {
    padding: 0.5rem;
  }

  .empty-state {
    padding: 2rem 1rem;
    text-align: center;
    color: var(--text-secondary);
    font-size: 0.85rem;
  }

  .loading {
    padding: 1rem;
    color: var(--text-secondary);
    font-size: 0.85rem;
  }
</style>
