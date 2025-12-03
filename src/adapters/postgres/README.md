# PostgreSQL Adapter

PostgreSQL adapter for the migration tool.

## Features

- Full transaction support
- Advisory locks for concurrent migration protection
- Timestamp with timezone support
- Native PostgreSQL wire protocol

## Connection String Format

```
postgresql://user:password@localhost:5432/database
```

## Supported Operations

- ✅ Transactions
- ✅ Advisory locks
- ✅ Schema migrations table
- ✅ Rollback support
