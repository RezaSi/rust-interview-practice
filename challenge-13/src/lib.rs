use std::fmt;

use rusqlite::Connection;

/// The table every store uses. Run it when the store is created.
pub const SCHEMA: &str = "
    CREATE TABLE IF NOT EXISTS products (
        id          INTEGER PRIMARY KEY AUTOINCREMENT,
        name        TEXT    NOT NULL,
        price_cents INTEGER NOT NULL CHECK (price_cents >= 0),
        quantity    INTEGER NOT NULL CHECK (quantity >= 0),
        category    TEXT    NOT NULL
    );
";

/// A product that hasn't been stored yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewProduct {
    pub name: String,
    pub price_cents: i64,
    pub quantity: i64,
    pub category: String,
}

/// A stored product.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Product {
    pub id: i64,
    pub name: String,
    pub price_cents: i64,
    pub quantity: i64,
    pub category: String,
}

/// Everything the store can fail with.
#[derive(Debug)]
pub enum StoreError {
    /// No product has this id.
    NotFound(i64),
    /// SQLite reported an error, for example a violated constraint.
    Database(rusqlite::Error),
}

impl From<rusqlite::Error> for StoreError {
    fn from(error: rusqlite::Error) -> Self {
        StoreError::Database(error)
    }
}

impl fmt::Display for StoreError {
    fn fmt(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!("describe {self:?}")
    }
}

impl std::error::Error for StoreError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        todo!("expose the cause of {self:?}")
    }
}

/// Products stored in a SQLite database.
pub struct ProductStore {
    conn: Connection,
}

impl ProductStore {
    /// Wraps a connection and makes sure the schema exists.
    pub fn new(conn: Connection) -> Result<Self, StoreError> {
        todo!("create the products table on {conn:?}")
    }

    /// A store backed by a fresh in-memory database.
    pub fn open_in_memory() -> Result<Self, StoreError> {
        Self::new(Connection::open_in_memory()?)
    }

    /// Inserts a product and returns it with its new id.
    pub fn create_product(&self, product: &NewProduct) -> Result<Product, StoreError> {
        todo!("insert {product:?} into {:?}", self.conn)
    }

    /// The product with this id.
    pub fn get_product(&self, id: i64) -> Result<Product, StoreError> {
        todo!("select product {id}")
    }

    /// Overwrites every field of an existing product.
    pub fn update_product(&self, product: &Product) -> Result<(), StoreError> {
        todo!("update {product:?}")
    }

    /// Deletes a product.
    pub fn delete_product(&self, id: i64) -> Result<(), StoreError> {
        todo!("delete product {id}")
    }

    /// All products, or only those in `category`, ordered by id.
    pub fn list_products(&self, category: Option<&str>) -> Result<Vec<Product>, StoreError> {
        todo!("list products in {category:?}")
    }

    /// Sets the quantity of several products in one transaction: either every
    /// update is applied or none is.
    pub fn set_quantities(&mut self, updates: &[(i64, i64)]) -> Result<(), StoreError> {
        todo!("apply {updates:?} in a transaction")
    }
}
