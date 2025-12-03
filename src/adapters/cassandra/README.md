# Cassandra Adapter

Apache Cassandra adapter for the migration tool.

## Features

- CQL-based migrations
- Lightweight transactions (LWT) for locking
- Distributed database support

## Connection String Format

```
cassandra://localhost:9042/keyspace
```

## Supported Operations

- ⚠️ Transactions (Limited - uses LWT)
- ✅ Lightweight transaction locks
- ✅ Schema migrations table
- ✅ Rollback support

## Notes

- Uses Scylla driver (Cassandra-compatible)
- Lightweight transactions (IF NOT EXISTS) for locking
- No traditional ACID transactions
- Requires `cassandra` feature flag

## TODO

- Complete implementation with scylla driver
- Add connection pooling
- Implement CQL execution
