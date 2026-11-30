# Learning Materials for SQL Database Operations

## rusqlite in Five Calls

```rust
use rusqlite::{Connection, OptionalExtension, params};

let conn = Connection::open_in_memory()?;           // or Connection::open("app.db")?

conn.execute_batch("CREATE TABLE users (id INTEGER PRIMARY KEY, name TEXT NOT NULL)")?;

conn.execute("INSERT INTO users (name) VALUES (?1)", ["Ferris"])?;
let id = conn.last_insert_rowid();

let name: Option<String> = conn
    .query_row("SELECT name FROM users WHERE id = ?1", [id], |row| row.get(0))
    .optional()?;                                   // Ok(None) instead of an error when no row matches

let mut statement = conn.prepare("SELECT id, name FROM users ORDER BY id")?;
let users: Vec<(i64, String)> = statement
    .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
    .collect::<Result<_, _>>()?;
```

`row.get(i)` converts the column to whatever type you ask for, through the `FromSql` trait. Parameters work through `ToSql`: integers, floats, strings, `Option<T>` (as `NULL`), byte slices and more. An array works when all parameters have the same type; `params![...]` handles mixed types.

## Parameters and SQL Injection

This is the bug that keeps appearing in breach reports:

```rust
// Never do this.
let sql = format!("SELECT * FROM products WHERE category = '{category}'");
```

With `category = "x' OR '1'='1"`, the query becomes `... WHERE category = 'x' OR '1'='1'`, which matches every row. A crafted value could do much worse. With a placeholder, the SQL text is fixed and the value travels separately; SQLite never parses it as SQL:

```rust
conn.prepare("SELECT * FROM products WHERE category = ?1")?.query_map([category], ...)?;
```

Placeholders work for values only. If you need a dynamic table or column name, choose it from a fixed list in your code; never pass it through from user input.

## Transactions and Drop

`Connection::transaction()` returns a `Transaction` that dereferences to the connection, so you run statements on it the same way. Nothing is visible to others until `commit()`, and if the `Transaction` is dropped without a commit (an early `return`, a `?`, a panic), it rolls back:

```rust
let tx = conn.transaction()?;
tx.execute("UPDATE accounts SET balance = balance - 100 WHERE id = ?1", [from])?;
tx.execute("UPDATE accounts SET balance = balance + 100 WHERE id = ?1", [to])?;
tx.commit()?;
```

That's RAII doing the work of Go's `defer tx.Rollback()`. `transaction()` needs `&mut Connection`, because nothing else may use the connection while a transaction is open. That's why `set_quantities` takes `&mut self`.

## Let the Database Help

`CHECK (quantity >= 0)` in the schema is a second line of defense: even if a bug in the code tries to store a negative quantity, SQLite refuses. The refusal comes back as a `rusqlite::Error`, which this store wraps as `StoreError::Database`. Constraints, `NOT NULL`, foreign keys and unique indexes catch mistakes that are easy to miss in application code.

## Errors

`From<rusqlite::Error> for StoreError` lets `?` convert SQLite errors automatically, while "not found" stays a separate variant a caller can handle:

```rust
match store.get_product(id) {
    Ok(product) => show(product),
    Err(StoreError::NotFound(_)) => respond_404(),
    Err(other) => respond_500(other),
}
```

A web handler typically turns `NotFound` into a 404 and everything else into a 500. That's only possible because the two aren't mixed together in one opaque error.

## Testing with In-Memory Databases

`Connection::open_in_memory()` gives every test its own empty, fast, throwaway database. No setup, no cleanup, no interference between tests running in parallel. It's one of SQLite's best features for testing.

## In Real Projects

- **sqlx** is async and can check your SQL against a real database at compile time. It's the usual choice for async web services with Postgres, MySQL or SQLite.
- **Diesel** and **SeaORM** are ORMs: Diesel generates type-checked queries, SeaORM is async and more dynamic.
- A `rusqlite::Connection` can be moved to another thread but not shared between threads (it's `Send`, not `Sync`). Web servers use a pool, such as [`r2d2_sqlite`](https://docs.rs/r2d2_sqlite) or [`deadpool-sqlite`](https://docs.rs/deadpool-sqlite), or a `Mutex<Connection>` for small apps.
- `prepare_cached` reuses prepared statements across calls, which matters in hot loops.

## Coming from Go

If you solved this challenge in the Go track:

- **database/sql:** Go's `*sql.DB` is a connection pool, safe to share. rusqlite's `Connection` is one connection, and the type system won't let two threads use it at once without a lock or a pool.
- **Scanning:** `rows.Scan(&p.ID, &p.Name)` corresponds to `row.get(0)?`, `row.get(1)?`, with the target type known from the struct field.
- **No rows:** `sql.ErrNoRows` corresponds to `rusqlite::Error::QueryReturnedNoRows`, and `.optional()` turns it into `Ok(None)`.
- **Rollback:** Go's `defer tx.Rollback()` (a no-op after `Commit`) is what dropping a `Transaction` does automatically.
- **Placeholders:** SQLite accepts `?` and `?1`; Postgres drivers in both languages use `$1`.
- **CGO:** Go's `mattn/go-sqlite3` needs CGO. rusqlite with `bundled` compiles the C code through Cargo, so a plain `cargo build` works.

## Further Reading

- [rusqlite documentation](https://docs.rs/rusqlite)
- [SQLite: CREATE TABLE and constraints](https://www.sqlite.org/lang_createtable.html)
- [OWASP: SQL Injection Prevention Cheat Sheet](https://cheatsheetseries.owasp.org/cheatsheets/SQL_Injection_Prevention_Cheat_Sheet.html)
- [sqlx](https://docs.rs/sqlx), for async SQL with compile-time checked queries
