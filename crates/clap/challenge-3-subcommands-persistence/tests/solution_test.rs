use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use clap_challenge_3::run;

/// A data file in a directory of its own, removed when the test ends.
struct Store {
    dir: PathBuf,
    file: String,
}

impl Store {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let number = NEXT.fetch_add(1, Ordering::SeqCst);
        let dir =
            std::env::temp_dir().join(format!("inventory-test-{}-{number}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("a temporary directory");
        let file = dir.join("inventory.json").to_string_lossy().into_owned();
        Store { dir, file }
    }

    /// Runs `inventory --data <file> <args>`.
    fn run(&self, args: &[&str]) -> Run {
        let mut argv = vec!["inventory", "--data", self.file.as_str()];
        argv.extend_from_slice(args);
        inventory(&argv[1..])
    }

    /// Runs a command that has to succeed, and returns its output.
    fn ok(&self, args: &[&str]) -> String {
        let run = self.run(args);
        assert_eq!(run.code, 0, "inventory {args:?} failed: {}", run.err);
        assert!(
            run.err.is_empty(),
            "inventory {args:?} wrote to stderr: {}",
            run.err
        );
        run.out
    }

    fn contents(&self) -> Option<Vec<u8>> {
        fs::read(&self.file).ok()
    }

    /// Three categories and three products.
    fn sample(&self) {
        for category in ["Electronics", "Kitchen", "Stationery"] {
            self.ok(&["category", "add", category]);
        }
        self.ok(&[
            "product",
            "add",
            "--name",
            "Laptop",
            "--price",
            "999.99",
            "--category",
            "Electronics",
            "--stock",
            "10",
        ]);
        self.ok(&[
            "product",
            "add",
            "--name",
            "Coffee Mug",
            "--price",
            "12.5",
            "--category",
            "Kitchen",
            "--stock",
            "25",
        ]);
        self.ok(&[
            "product",
            "add",
            "--name",
            "Notebook",
            "--price",
            "5",
            "--category",
            "stationery",
            "--stock",
            "100",
        ]);
    }
}

impl Drop for Store {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

struct Run {
    code: i32,
    out: String,
    err: String,
}

fn inventory(args: &[&str]) -> Run {
    let mut argv = vec!["inventory"];
    argv.extend_from_slice(args);
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run(&argv, &mut out, &mut err);
    Run {
        code,
        out: String::from_utf8(out).expect("UTF-8 output"),
        err: String::from_utf8(err).expect("UTF-8 errors"),
    }
}

fn assert_fails(run: &Run, mentions: &str) {
    assert_eq!(
        run.code, 1,
        "a failed command exits with 1 (stderr: {})",
        run.err
    );
    assert!(
        run.err.contains(mentions),
        "stderr should mention {mentions:?}: {}",
        run.err
    );
    assert!(
        run.out.is_empty(),
        "nothing on stdout when a command fails: {}",
        run.out
    );
}

fn assert_usage_error(run: &Run, mentions: &str) {
    assert_eq!(
        run.code, 2,
        "wrong usage exits with 2 (stderr: {})",
        run.err
    );
    assert!(
        run.err.contains(mentions),
        "stderr should mention {mentions:?}: {}",
        run.err
    );
}

const TABLE: &str = "\
ID  NAME        PRICE    CATEGORY     STOCK
1   Laptop      $999.99  Electronics  10
2   Coffee Mug  $12.50   Kitchen      25
3   Notebook    $5.00    Stationery   100
";

#[test]
fn a_missing_file_is_an_empty_inventory() {
    let store = Store::new();
    assert_eq!(store.ok(&["product", "list"]), "No products.\n");
    assert_eq!(store.ok(&["category", "list"]), "No categories.\n");
    assert_eq!(
        store.ok(&["stats"]),
        "Products: 0\nCategories: 0\nUnits in stock: 0\nStock value: $0.00\n"
    );
    assert_eq!(store.contents(), None, "reading doesn't create the file");
}

#[test]
fn what_is_added_is_still_there_next_time() {
    let store = Store::new();
    assert_eq!(
        store.ok(&["category", "add", "Electronics"]),
        "Added category Electronics\n"
    );
    assert_eq!(
        store.ok(&[
            "product",
            "add",
            "--name",
            "Laptop",
            "--price",
            "999.99",
            "--category",
            "Electronics",
            "--stock",
            "10"
        ]),
        "Added product 1: Laptop\n"
    );
    assert!(store.contents().is_some(), "the data file was written");
    let fresh = inventory(&["--data", &store.file, "product", "get", "1"]);
    assert_eq!(fresh.code, 0, "{}", fresh.err);
    assert_eq!(
        fresh.out,
        "ID: 1\nName: Laptop\nPrice: $999.99\nCategory: Electronics\nStock: 10\n"
    );
}

#[test]
fn products_need_a_known_category() {
    let store = Store::new();
    store.ok(&["category", "add", "Kitchen"]);
    let before = store.contents();
    let run = store.run(&[
        "product",
        "add",
        "--name",
        "Lamp",
        "--price",
        "20",
        "--category",
        "Lighting",
    ]);
    assert_fails(&run, "Lighting");
    assert_eq!(
        store.contents(),
        before,
        "a failed command doesn't touch the file"
    );
    let run = store.run(&[
        "product",
        "add",
        "--name",
        "Pan",
        "--price",
        "20",
        "--category",
        "KITCHEN",
    ]);
    assert_eq!(run.code, 0, "categories match ignoring case: {}", run.err);
    assert_eq!(
        store.ok(&["product", "get", "1"]).lines().nth(3),
        Some("Category: Kitchen")
    );
}

#[test]
fn category_names_are_unique_ignoring_case() {
    let store = Store::new();
    store.ok(&["category", "add", "Kitchen"]);
    assert_fails(
        &store.run(&["category", "add", "kitchen"]),
        "already exists",
    );
    store.ok(&["category", "add", "Electronics"]);
    assert_eq!(store.ok(&["category", "list"]), "Electronics\nKitchen\n");
}

#[test]
fn prices_are_read_as_dollars_and_cents() {
    let store = Store::new();
    store.ok(&["category", "add", "Misc"]);
    for (index, (price, shown)) in [
        ("999.99", "$999.99"),
        ("5", "$5.00"),
        ("5.5", "$5.50"),
        ("0.01", "$0.01"),
        ("0", "$0.00"),
    ]
    .into_iter()
    .enumerate()
    {
        store.ok(&[
            "product",
            "add",
            "--name",
            "Thing",
            "--price",
            price,
            "--category",
            "Misc",
        ]);
        let id = (index + 1).to_string();
        let shown_line = format!("Price: {shown}");
        assert_eq!(
            store.ok(&["product", "get", &id]).lines().nth(2),
            Some(shown_line.as_str()),
            "--price {price}"
        );
    }
    for price in [
        "9.999",
        "-1",
        "abc",
        "1e3",
        "",
        "5.",
        ".5",
        "1,000",
        "99999999999999999999",
    ] {
        let run = store.run(&[
            "product",
            "add",
            "--name",
            "Bad",
            "--price",
            price,
            "--category",
            "Misc",
        ]);
        assert_usage_error(&run, "--price");
    }
}

#[test]
fn product_list_is_an_aligned_table() {
    let store = Store::new();
    store.sample();
    assert_eq!(store.ok(&["product", "list"]), TABLE);
}

#[test]
fn product_get_shows_one_product() {
    let store = Store::new();
    store.sample();
    assert_eq!(
        store.ok(&["product", "get", "2"]),
        "ID: 2\nName: Coffee Mug\nPrice: $12.50\nCategory: Kitchen\nStock: 25\n"
    );
    assert_fails(&store.run(&["product", "get", "9"]), "product 9 not found");
    assert_usage_error(
        &store.run(&["product", "get", "two"]),
        "invalid value 'two'",
    );
}

#[test]
fn update_changes_only_the_given_fields() {
    let store = Store::new();
    store.sample();
    assert_eq!(
        store.ok(&["product", "update", "1", "--stock", "7", "--price", "899"]),
        "Updated product 1\n"
    );
    assert_eq!(
        store.ok(&["product", "get", "1"]),
        "ID: 1\nName: Laptop\nPrice: $899.00\nCategory: Electronics\nStock: 7\n"
    );
    assert_usage_error(&store.run(&["product", "update", "1"]), "--name");
    assert_fails(
        &store.run(&["product", "update", "9", "--stock", "1"]),
        "product 9 not found",
    );
    let before = store.contents();
    assert_fails(
        &store.run(&[
            "product",
            "update",
            "1",
            "--name",
            "Renamed",
            "--category",
            "Toys",
        ]),
        "Toys",
    );
    assert_eq!(
        store.contents(),
        before,
        "a rejected update changes nothing, the name included"
    );
}

#[test]
fn delete_removes_a_product_and_ids_are_not_reused() {
    let store = Store::new();
    store.sample();
    assert_eq!(store.ok(&["product", "delete", "3"]), "Deleted product 3\n");
    assert_fails(
        &store.run(&["product", "delete", "3"]),
        "product 3 not found",
    );
    assert_eq!(
        store.ok(&[
            "product",
            "add",
            "--name",
            "Pen",
            "--price",
            "1.25",
            "--category",
            "Stationery"
        ]),
        "Added product 4: Pen\n"
    );
}

#[test]
fn search_by_name_and_category() {
    let store = Store::new();
    store.sample();
    assert_eq!(
        store.ok(&["search", "--name", "LAP"]),
        "ID  NAME    PRICE    CATEGORY     STOCK\n1   Laptop  $999.99  Electronics  10\n"
    );
    assert_eq!(
        store.ok(&["search", "--category", "kitchen"]),
        "ID  NAME        PRICE   CATEGORY  STOCK\n2   Coffee Mug  $12.50  Kitchen   25\n"
    );
    assert_eq!(store.ok(&["search", "--name", "o"]), TABLE);
    assert_eq!(
        store
            .ok(&["search", "--name", "o", "--category", "Stationery"])
            .lines()
            .count(),
        2
    );
    assert_eq!(
        store.ok(&["search", "--name", "tablet"]),
        "No products found.\n"
    );
    assert_usage_error(&store.run(&["search"]), "--name");
}

#[test]
fn stats_add_up() {
    let store = Store::new();
    store.sample();
    // 999.99 * 10 + 12.50 * 25 + 5.00 * 100 = 9999.90 + 312.50 + 500.00
    assert_eq!(
        store.ok(&["stats"]),
        "Products: 3\nCategories: 3\nUnits in stock: 135\nStock value: $10812.40\n"
    );
}

#[test]
fn a_file_that_cannot_be_read_is_reported_and_left_alone() {
    let store = Store::new();
    fs::write(&store.file, "{ this is not json").expect("a broken file");
    for args in [vec!["product", "list"], vec!["category", "add", "Misc"]] {
        assert_fails(&store.run(&args), &store.file);
    }
    assert_eq!(
        store.contents().as_deref(),
        Some(b"{ this is not json".as_slice())
    );
}

#[test]
fn the_data_option_works_after_the_subcommand_too() {
    let store = Store::new();
    let run = inventory(&["category", "add", "Garden", "--data", &store.file]);
    assert_eq!(run.code, 0, "{}", run.err);
    let run = inventory(&["category", "list", "--data", &store.file]);
    assert_eq!(run.out, "Garden\n");
}

#[test]
fn help_shows_the_nested_commands() {
    let run = inventory(&["product", "--help"]);
    assert_eq!(run.code, 0);
    for command in ["add", "list", "get", "update", "delete"] {
        assert!(
            run.out.contains(command),
            "product --help should list {command}:\n{}",
            run.out
        );
    }
    let run = inventory(&["--help"]);
    for command in ["product", "category", "search", "stats", "--data <FILE>"] {
        assert!(
            run.out.contains(command),
            "--help should mention {command}:\n{}",
            run.out
        );
    }
}
