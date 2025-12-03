# MongoDB Adapter

MongoDB adapter for the migration tool.

## Features

- Document-based migration tracking
- Collection-based locking
- NoSQL migration support

## Connection String Format

```
mongodb://user:password@localhost:27017/database
mongodb+srv://cluster.mongodb.net/database  # Atlas
```

## Supported Operations

- ✅ Document-based migration tracking
- ✅ Collection-based locks
- ✅ Schema migrations collection
- ✅ Rollback support

## Notes

- Migrations are stored as documents in `schema_migrations` collection
- Locks use `migration_locks` collection with unique constraints
- JavaScript code execution via `eval` command for migrations
