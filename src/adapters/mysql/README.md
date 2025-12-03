# MySQL Adapter

MySQL adapter for the migration tool.

## Features

- Transaction support
- Named locks for concurrent migration protection
- Standard MySQL timestamp handling

## Connection String Format

```
mysql://user:password@localhost:3306/database
```

## Supported Operations

- ✅ Transactions
- ✅ Named locks (GET_LOCK/RELEASE_LOCK)
- ✅ Schema migrations table
- ✅ Rollback support
