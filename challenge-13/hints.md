# Hints for SQL Database Operations

## Hint 1: Running Statements
`conn.execute_batch(SCHEMA)` runs SQL without parameters. `conn.execute(sql, params)` runs one statement with parameters and returns how many rows it changed. Thanks to `From<rusqlite::Error> for StoreError`, `?` converts SQLite errors for you.

## Hint 2: Binding Parameters
Placeholders are `?1`, `?2`, ... The values go in a separate argument: an array when they all have the same type (`[id]`), or the `rusqlite::params!` macro when they don't (`params![product.name, product.price_cents]`). Never build the SQL with `format!` and user input.

## Hint 3: The New Id
After an `INSERT`, `conn.last_insert_rowid()` returns the id SQLite just assigned.

## Hint 4: Reading Rows
`conn.query_row(sql, params, |row| ...)` runs a query that should return one row. `row.get(0)?` reads a column by index and converts it to the Rust type you ask for. Write that mapping closure once as a function, `fn product_from_row(row: &Row<'_>) -> rusqlite::Result<Product>`, and reuse it.

`query_row` returns `Err(QueryReturnedNoRows)` when nothing matches. The `rusqlite::OptionalExtension` trait adds `.optional()`, which turns that into `Ok(None)`, and `ok_or(StoreError::NotFound(id))` finishes the job.

## Hint 5: Not Found on Update and Delete
An `UPDATE` or `DELETE` that matches nothing isn't an error for SQLite; it just changes zero rows. Check the number `execute` returns.

## Hint 6: Optional Filters in SQL
One query can handle both cases of `list_products`: `WHERE ?1 IS NULL OR category = ?1`. An `Option<&str>` binds as `NULL` when it's `None`. Collect the mapped rows with `query_map(...)?.collect::<Result<Vec<_>, _>>()?`.

## Hint 7: Transactions
```rust
let tx = self.conn.transaction()?;       // needs &mut Connection, hence &mut self
for &(id, quantity) in updates {
    let rows = tx.execute("UPDATE products SET quantity = ?1 WHERE id = ?2", [quantity, id])?;
    if rows == 0 {
        return Err(StoreError::NotFound(id)); // dropping `tx` rolls everything back
    }
}
tx.commit()?;
```
