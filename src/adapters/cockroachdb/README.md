# CockroachDB Adapter

CockroachDB adapter for the migration tool.

## Features

- PostgreSQL wire protocol compatible
- Distributed SQL database
- Advisory locks support
- Strong consistency guarantees

## Connection String Format

```
postgresql://user:password@localhost:26257/database?sslmode=disable
cockroachdb://user:password@localhost:26257/database
```

## Supported Operations

- ✅ Transactions
- ✅ Advisory locks (PostgreSQL compatible)
- ✅ Schema migrations table
- ✅ Rollback support

## Notes

- Uses PostgreSQL wire protocol
- Compatible with PostgreSQL drivers
- Supports distributed transactions
- Advisory locks work across cluster nodes
