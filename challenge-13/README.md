[View the Scoreboard](SCOREBOARD.md)

# Challenge 13: SQL Database Operations

## Problem Statement

Implement a product inventory on top of SQLite: create, read, update, delete and list products, and update several quantities at once inside a transaction.

This challenge uses the [`rusqlite`](https://docs.rs/rusqlite) crate, the standard synchronous SQLite library for Rust. Its `bundled` feature compiles SQLite into your program, so you don't need anything installed. The first build compiles SQLite's C source and takes a little longer.

The things that matter most, in any language:

- **Parameters, never string formatting.** Values go into the query as `?1`, `?2`, ... and are bound separately, so a category like `x' OR '1'='1` is just text.
- **Transactions.** A batch of updates either all happen or none do.
- **Errors you can act on.** "Not found" is a variant callers can `match`; anything SQLite reports (like a violated constraint) is wrapped with its cause intact.

## Types and Function Signatures

```rust
pub const SCHEMA: &str = "CREATE TABLE IF NOT EXISTS products (...)";   // provided, see below

pub struct NewProduct { pub name: String, pub price_cents: i64, pub quantity: i64, pub category: String }
pub struct Product { pub id: i64, pub name: String, pub price_cents: i64, pub quantity: i64, pub category: String }

pub enum StoreError {
    NotFound(i64),
    Database(rusqlite::Error),
}
// impl From<rusqlite::Error> for StoreError is provided

pub struct ProductStore { /* conn: rusqlite::Connection */ }

impl ProductStore {
    pub fn new(conn: Connection) -> Result<Self, StoreError>
    pub fn open_in_memory() -> Result<Self, StoreError>      // provided
    pub fn create_product(&self, product: &NewProduct) -> Result<Product, StoreError>
    pub fn get_product(&self, id: i64) -> Result<Product, StoreError>
    pub fn update_product(&self, product: &Product) -> Result<(), StoreError>
    pub fn delete_product(&self, id: i64) -> Result<(), StoreError>
    pub fn list_products(&self, category: Option<&str>) -> Result<Vec<Product>, StoreError>
    pub fn set_quantities(&mut self, updates: &[(i64, i64)]) -> Result<(), StoreError>
}
```

The schema, already in the starter code:

```sql
CREATE TABLE IF NOT EXISTS products (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    name        TEXT    NOT NULL,
    price_cents INTEGER NOT NULL CHECK (price_cents >= 0),
    quantity    INTEGER NOT NULL CHECK (quantity >= 0),
    category    TEXT    NOT NULL
);
```

Prices are in cents, like in [challenge 7](../challenge-7).

## Requirements

1. `new` runs `SCHEMA` on the connection, so a store works with a fresh database or an existing file.
2. `create_product` inserts the product and returns it with the id SQLite assigned.
3. `get_product`, `update_product` and `delete_product` return `StoreError::NotFound(id)` when no product has that id. `update_product` overwrites every column.
4. `list_products(None)` returns every product, `list_products(Some(category))` only that category's; both ordered by id. The category must be bound as a parameter.
5. `set_quantities` applies every `(id, quantity)` pair in one transaction. If any id doesn't exist (`NotFound`) or any update fails, nothing is changed.
6. Anything SQLite rejects, such as a negative price or quantity, comes back as `StoreError::Database`.
7. `StoreError` implements `Display` and `std::error::Error`:
   - `NotFound(7)`: `product 7 not found`, with no source
   - `Database(e)`: `database error`, with `e` as its source

## Sample Usage

```rust
let mut store = ProductStore::open_in_memory()?;

let keyboard = store.create_product(&NewProduct {
    name: "Keyboard".into(),
    price_cents: 4_999,
    quantity: 10,
    category: "Electronics".into(),
})?;

let electronics = store.list_products(Some("Electronics"))?;
store.set_quantities(&[(keyboard.id, 8)])?;

match store.get_product(99) {
    Err(StoreError::NotFound(id)) => println!("no product {id}"),
    other => println!("{other:?}"),
}
```

## Instructions

- **Fork** the repository.
- **Clone** your fork to your local machine.
- **Run** `./create_submission.sh 13` from the repository root. It copies the starter code to `challenge-13/submissions/<your-username>/solution.rs`.
- **Implement** everything marked with `todo!()`.
- **Test** your solution locally.
- **Commit** and **push** your `solution.rs` to your fork.
- **Create** a pull request to submit your solution.

## Testing Your Solution Locally

From inside your submission folder:

```bash
cd challenge-13/submissions/<your-username>
cargo test
```

Or from the `challenge-13/` directory:

```bash
./run_tests.sh <your-username>
```
