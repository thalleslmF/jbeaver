<script lang="ts">
  import type { DatabaseNode } from '$lib/types';

  let { node, depth, getIcon, toggleNode, isExpanded }: {
    node: DatabaseNode;
    depth: number;
    getIcon: (n: DatabaseNode) => string;
    toggleNode: (name: string) => void;
    isExpanded: (name: string) => boolean;
  } = $props();

  const hasChildren = node.children && node.children.length > 0;
  const expanded = $derived(isExpanded(node.name));
  const paddingLeft = depth * 16 + 8;
</script>

<div class="tree-node">
  <button
    class="node-row"
    style="padding-left: {paddingLeft}px"
    onclick={() => hasChildren && toggleNode(node.name)}
  >
    <span class="chevron" class:expanded={hasChildren && expanded}>
      {#if hasChildren}
        ▶
      {/if}
    </span>
    <span class="node-icon">{getIcon(node)}</span>
    <span class="node-name">{node.name}</span>
    <span class="node-kind">{node.kind}</span>
  </button>

  {#if hasChildren && expanded}
    <div class="children">
      {#each node.children as child}
        <svelte:self {node} {depth} {getIcon} {toggleNode} {isExpanded} node={child} depth={depth + 1} />
      {/each}
    </div>
  {/if}
</div>

<style>
  .node-row {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 4px 8px;
    background: none;
    border: none;
    color: var(--text-primary);
    cursor: pointer;
    font-size: 0.85rem;
    text-align: left;
    white-space: nowrap;
    transition: background 0.15s;
  }

  .node-row:hover {
    background: var(--bg-tertiary);
  }

  .chevron {
    width: 12px;
    font-size: 0.65rem;
    transition: transform 0.15s;
    color: var(--text-secondary);
  }

  .chevron.expanded {
    transform: rotate(90deg);
  }

  .node-icon {
    font-size: 0.9rem;
  }

  .node-name {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .node-kind {
    font-size: 0.7rem;
    color: var(--text-secondary);
    background: var(--bg-tertiary);
    padding: 1px 4px;
    border-radius: 3px;
  }

  .children {
    /* nested children handled by svelte:self */
  }
</style>
