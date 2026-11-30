use std::error::Error;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use challenge_13::{NewProduct, Product, ProductStore, StoreError};
use rusqlite::Connection;

fn new_product(name: &str, price_cents: i64, quantity: i64, category: &str) -> NewProduct {
    NewProduct {
        name: name.to_string(),
        price_cents,
        quantity,
        category: category.to_string(),
    }
}

fn store() -> ProductStore {
    ProductStore::open_in_memory().expect("an in-memory store should open")
}

/// Four products: two Electronics, one Books, one Clothing.
fn stocked_store() -> ProductStore {
    let store = store();
    for product in [
        new_product("Keyboard", 4_999, 10, "Electronics"),
        new_product("Monitor", 19_999, 20, "Electronics"),
        new_product("The Rust Book", 2_999, 30, "Books"),
        new_product("Hoodie", 3_999, 40, "Clothing"),
    ] {
        store.create_product(&product).unwrap();
    }
    store
}

fn names(products: &[Product]) -> Vec<&str> {
    products.iter().map(|p| p.name.as_str()).collect()
}

/// A database file in the temp directory that's removed when dropped.
struct TempDb(PathBuf);

impl TempDb {
    fn new() -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        TempDb(std::env::temp_dir().join(format!("challenge-13-{}-{nanos}.db", std::process::id())))
    }
}

impl Drop for TempDb {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

#[test]
fn create_assigns_ids_and_stores_the_product() {
    let store = store();

    let first = store
        .create_product(&new_product("Keyboard", 4_999, 10, "Electronics"))
        .unwrap();
    let second = store
        .create_product(&new_product("Mouse", 1_999, 5, "Electronics"))
        .unwrap();

    assert_eq!(
        first,
        Product {
            id: first.id,
            name: "Keyboard".to_string(),
            price_cents: 4_999,
            quantity: 10,
            category: "Electronics".to_string(),
        }
    );
    assert!(second.id > first.id, "ids should increase");
    assert_eq!(store.get_product(first.id).unwrap(), first);
}

#[test]
fn free_products_are_allowed() {
    let store = store();
    let sample = store
        .create_product(&new_product("Sticker", 0, 100, "Free"))
        .unwrap();
    assert_eq!(store.get_product(sample.id).unwrap().price_cents, 0);
}

#[test]
fn getting_a_missing_product_is_not_found() {
    let store = store();
    assert!(matches!(
        store.get_product(42),
        Err(StoreError::NotFound(42))
    ));
}

#[test]
fn update_overwrites_the_stored_row() {
    let store = stocked_store();
    let mut monitor = store.get_product(2).unwrap();
    monitor.name = "Monitor 27\"".to_string();
    monitor.price_cents = 17_999;
    monitor.quantity = 15;

    store.update_product(&monitor).unwrap();

    assert_eq!(store.get_product(2).unwrap(), monitor);
    assert_eq!(store.get_product(1).unwrap().name, "Keyboard");
}

#[test]
fn update_of_a_missing_product_is_not_found() {
    let store = stocked_store();
    let ghost = Product {
        id: 99,
        name: "Ghost".to_string(),
        price_cents: 1,
        quantity: 1,
        category: "None".to_string(),
    };

    assert!(matches!(
        store.update_product(&ghost),
        Err(StoreError::NotFound(99))
    ));
}

#[test]
fn delete_removes_the_product() {
    let store = stocked_store();

    store.delete_product(1).unwrap();

    assert!(matches!(store.get_product(1), Err(StoreError::NotFound(1))));
    assert!(matches!(
        store.delete_product(1),
        Err(StoreError::NotFound(1))
    ));
    assert_eq!(store.list_products(None).unwrap().len(), 3);
}

#[test]
fn list_every_product_in_id_order() {
    let store = stocked_store();

    let all = store.list_products(None).unwrap();

    assert_eq!(
        names(&all),
        ["Keyboard", "Monitor", "The Rust Book", "Hoodie"]
    );
}

#[test]
fn list_by_category() {
    let store = stocked_store();

    assert_eq!(
        names(&store.list_products(Some("Electronics")).unwrap()),
        ["Keyboard", "Monitor"]
    );
    assert_eq!(
        names(&store.list_products(Some("Books")).unwrap()),
        ["The Rust Book"]
    );
    assert!(store.list_products(Some("Toys")).unwrap().is_empty());
}

#[test]
fn category_filter_is_safe_from_sql_injection() {
    let store = stocked_store();

    let injected = store.list_products(Some("x' OR '1'='1")).unwrap();

    assert!(
        injected.is_empty(),
        "the category must be bound as a parameter, not pasted into the SQL"
    );
}

#[test]
fn text_with_quotes_round_trips() {
    let store = store();
    let book = new_product(
        "O'Reilly's \"Programming Rust\"",
        5_999,
        3,
        "Books; DROP TABLE products",
    );

    let stored = store.create_product(&book).unwrap();

    assert_eq!(store.get_product(stored.id).unwrap().name, book.name);
    assert_eq!(store.list_products(None).unwrap().len(), 1);
}

#[test]
fn set_quantities_updates_every_product() {
    let mut store = stocked_store();

    store.set_quantities(&[(1, 5), (2, 15), (4, 0)]).unwrap();

    let quantities: Vec<i64> = store
        .list_products(None)
        .unwrap()
        .iter()
        .map(|p| p.quantity)
        .collect();
    assert_eq!(quantities, [5, 15, 30, 0]);
}

#[test]
fn set_quantities_rolls_back_when_a_product_is_missing() {
    let mut store = stocked_store();

    let result = store.set_quantities(&[(1, 5), (99, 15), (2, 1)]);

    assert!(
        matches!(result, Err(StoreError::NotFound(99))),
        "got {result:?}"
    );
    assert_eq!(
        store.get_product(1).unwrap().quantity,
        10,
        "the first update must be rolled back"
    );
    assert_eq!(store.get_product(2).unwrap().quantity, 20);
}

#[test]
fn the_schema_rejects_negative_values() {
    let mut store = stocked_store();

    let created = store.create_product(&new_product("Broken", 100, -1, "Test"));
    assert!(
        matches!(created, Err(StoreError::Database(_))),
        "got {created:?}"
    );

    let result = store.set_quantities(&[(1, 3), (2, -5)]);
    assert!(
        matches!(result, Err(StoreError::Database(_))),
        "got {result:?}"
    );
    assert_eq!(store.get_product(1).unwrap().quantity, 10, "rolled back");
}

#[test]
fn data_survives_reopening_a_database_file() {
    let file = TempDb::new();
    {
        let store = ProductStore::new(Connection::open(&file.0).unwrap()).unwrap();
        store
            .create_product(&new_product("Keyboard", 4_999, 10, "Electronics"))
            .unwrap();
    }

    let reopened = ProductStore::new(Connection::open(&file.0).unwrap()).unwrap();

    assert_eq!(names(&reopened.list_products(None).unwrap()), ["Keyboard"]);
}

#[test]
fn errors_explain_themselves() {
    let not_found = StoreError::NotFound(7);
    assert_eq!(not_found.to_string(), "product 7 not found");
    assert!(not_found.source().is_none());

    let store = store();
    let error = store
        .create_product(&new_product("Broken", -1, 1, "Test"))
        .unwrap_err();
    assert_eq!(error.to_string(), "database error");
    let cause = error
        .source()
        .expect("a database error should expose the SQLite error");
    assert!(cause.downcast_ref::<rusqlite::Error>().is_some());
    assert!(
        cause.to_string().contains("CHECK constraint failed"),
        "got {cause}"
    );
}
