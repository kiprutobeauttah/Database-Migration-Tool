# SQLite Adapter

SQLite adapter for the migration tool.

## Features

- Transaction support
- File-based locking mechanism
- Lightweight embedded database

## Connection String Format

```
sqlite://path/to/database.db
sqlite::memory:  # For in-memory database
```

## Supported Operations

- ✅ Transactions
- ✅ File-based locks (.migrations.lock)
- ✅ Schema migrations table
- ✅ Rollback support

## Notes

- Uses file-based locking instead of advisory locks
- Lock file: `.migrations.lock` in current directory
