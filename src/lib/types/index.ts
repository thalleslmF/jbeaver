export interface ConnectionConfig {
  name: string;
  kind: 'Postgres' | 'MySQL' | 'SQLite';
  host?: string;
  port?: number;
  database?: string;
  username?: string;
  password?: string;
  ssl_mode?: 'Disable' | 'Prefer' | 'Require' | 'VerifyCa' | 'VerifyFull';
  file_path?: string;
}

export interface QueryResult {
  columns: ColumnMeta[];
  rows: any[][];
  row_count: number;
  duration_ms: number;
  truncated: boolean;
}

export interface ColumnMeta {
  name: string;
  data_type: string;
  nullable: boolean;
  is_pk: boolean;
  default: string | null;
}

export interface DatabaseNode {
  name: string;
  kind: 'Database' | 'Schema' | 'Table' | 'View' | 'Column';
  children: DatabaseNode[];
}

export interface ColumnInfo {
  name: string;
  data_type: string;
  nullable: boolean;
  is_pk: boolean;
  is_auto_increment: boolean;
  default: string | null;
  comment: string | null;
}

export interface QueryTab {
  id: string;
  title: string;
  sql: string;
  result?: QueryResult;
  loading: boolean;
  error?: string;
}
