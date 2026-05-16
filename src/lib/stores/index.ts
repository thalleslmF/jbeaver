import { writable, derived } from 'svelte/store';
import type { ConnectionConfig, QueryTab } from '$lib/types';

// Connection store
export const connections = writable<Map<string, ConnectionConfig>>(new Map());
export const activeConnection = writable<string | null>(null);

// Connection dialog
export const showConnectionDialog = writable(false);
export const editingConnection = writable<ConnectionConfig | null>(null);

// Schema tree
export const schemaTree = writable<any[]>([]);
export const expandedNodes = writable<Set<string>>(new Set());

// Query tabs
export const queryTabs = writable<QueryTab[]>([]);
export const activeTabId = writable<string | null>(null);

export const activeTab = derived(
  [queryTabs, activeTabId],
  ([$tabs, $id]) => $tabs.find(t => t.id === $id) || null
);

// Theme
export const theme = writable<'dark' | 'light'>('dark');

// Sidebar state
export const sidebarView = writable<'connections' | 'schema'>('schema');

function generateId(): string {
  return Math.random().toString(36).substring(2, 9);
}

export function addQueryTab(sql: string = ''): string {
  const id = generateId();
  const tab: QueryTab = {
    id,
    title: `Query ${id.substring(0, 4)}`,
    sql,
    loading: false,
  };
  
  queryTabs.update(tabs => [...tabs, tab]);
  activeTabId.set(id);
  return id;
}

export function removeQueryTab(id: string) {
  queryTabs.update(tabs => {
    const idx = tabs.findIndex(t => t.id === id);
    const newTabs = tabs.filter(t => t.id !== id);
    
    if (activeTabId && id === activeTabId) {
      const newIdx = Math.min(idx, newTabs.length - 1);
      activeTabId.set(newTabs[newIdx]?.id || null);
    }
    
    return newTabs;
  });
}

export function updateTabResult(id: string, result: QueryResult) {
  queryTabs.update(tabs =>
    tabs.map(t => t.id === id ? { ...t, result, loading: false, error: undefined } : t)
  );
}

export function updateTabError(id: string, error: string) {
  queryTabs.update(tabs =>
    tabs.map(t => t.id === id ? { ...t, error, loading: false } : t)
  );
}

export function setTabLoading(id: string, loading: boolean) {
  queryTabs.update(tabs =>
    tabs.map(t => t.id === id ? { ...t, loading } : t)
  );
}
