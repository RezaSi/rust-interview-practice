[View the Scoreboard](SCOREBOARD.md)

# Challenge 9: Book Management Service

## Problem Statement

Build the core of a book management API: the data model, a storage layer behind a trait, and a service layer with the business rules.

The Go version of this challenge is a full REST API on `net/http`. Rust's standard library has no HTTP server, and the HTTP part is what the [axum crate track](../crates/axum) is about, so this version stops one layer below it. That's the part where most of the design decisions live anyway: what a handler calls when a request comes in.

The layers:

- **`BookRepository`** is a trait for storage: insert, get, replace, remove, list. `InMemoryBookRepository` implements it with a `BTreeMap`. A database-backed repository could implement the same trait.
- **`BookService<R: BookRepository>`** holds the rules: validation, ISBN uniqueness, search. It works with any repository, which is also what makes it easy to test.

## Types and Function Signatures

```rust
pub struct NewBook { pub title: String, pub author: String, pub published_year: u16, pub isbn: String, pub description: String }
pub struct Book { pub id: u64, /* the same fields as NewBook */ }
// NewBook::into_book(self, id) is provided

pub struct FieldError { pub field: &'static str, pub reason: &'static str }   // Display is provided

pub enum BookError {
    Invalid(Vec<FieldError>),
    NotFound(u64),
    DuplicateIsbn(String),
}

pub trait BookRepository {
    fn all(&self) -> Vec<Book>;
    fn get(&self, id: u64) -> Option<Book>;
    fn insert(&mut self, book: NewBook) -> Book;
    fn replace(&mut self, id: u64, book: NewBook) -> Option<Book>;
    fn remove(&mut self, id: u64) -> Option<Book>;
}

pub struct InMemoryBookRepository { /* books: BTreeMap<u64, Book>, next_id: u64 */ }
impl BookRepository for InMemoryBookRepository { /* you write this */ }

pub fn validate(book: &NewBook) -> Vec<FieldError>

pub struct BookService<R: BookRepository> { /* repository: R */ }
impl<R: BookRepository> BookService<R> {
    pub fn new(repository: R) -> Self                 // provided
    pub fn repository(&self) -> &R                    // provided
    pub fn list(&self) -> Vec<Book>
    pub fn get(&self, id: u64) -> Result<Book, BookError>
    pub fn create(&mut self, book: NewBook) -> Result<Book, BookError>
    pub fn update(&mut self, id: u64, book: NewBook) -> Result<Book, BookError>
    pub fn delete(&mut self, id: u64) -> Result<Book, BookError>
    pub fn search_by_author(&self, query: &str) -> Vec<Book>
    pub fn search_by_title(&self, query: &str) -> Vec<Book>
}
```

## Requirements

**Repository**

1. Ids start at 1 and go up by one with every insert. They're never reused, even after a book is removed.
2. `all` returns books ordered by id. `replace` keeps the id; `replace` and `remove` return `None` for an unknown id.

**Validation** (`validate` returns every problem, in this order)

| Field | Rule | `FieldError` |
|-------|------|--------------|
| `title` | not empty or whitespace only | `{ field: "title", reason: "is required" }` |
| `author` | not empty or whitespace only | `{ field: "author", reason: "is required" }` |
| `isbn` | 10 or 13 digits once hyphens and spaces are removed | `{ field: "isbn", reason: "must have 10 or 13 digits" }` |

(Real ISBN-10s can end in an `X` check digit; this challenge keeps to digits only.)

**Service**

3. `create` and `update` validate first and return `BookError::Invalid` with every problem. Invalid books never reach the repository.
4. ISBNs are unique, comparing digits only: `978-0134190440` and `9780134190440` are the same ISBN. A clash returns `DuplicateIsbn` with the ISBN as the caller wrote it. When updating, a book doesn't clash with itself.
5. `update` checks validation, then uniqueness, then whether the book exists (`NotFound(id)`).
6. `get` and `delete` return `NotFound(id)` for an unknown id. `delete` returns the removed book.
7. Searches are case-insensitive substring matches and return books ordered by id.
8. `BookError` implements `Display` and `std::error::Error`:
   - `Invalid`: `invalid book: title is required; isbn must have 10 or 13 digits` (the field errors joined with `"; "`)
   - `NotFound(7)`: `book 7 not found`
   - `DuplicateIsbn("978-0134190440")`: `a book with ISBN 978-0134190440 already exists`

## Example

```rust
let mut books = BookService::new(InMemoryBookRepository::new());

let gopl = books.create(NewBook {
    title: "The Go Programming Language".into(),
    author: "Alan A. A. Donovan, Brian W. Kernighan".into(),
    published_year: 2015,
    isbn: "978-0134190440".into(),
    description: String::new(),
})?;                                         // Book { id: 1, .. }

books.search_by_author("kernighan");         // [gopl]
books.get(42);                               // Err(BookError::NotFound(42))
```

## Instructions

- **Fork** the repository.
- **Clone** your fork to your local machine.
- **Run** `./create_submission.sh 9` from the repository root. It copies the starter code to `challenge-9/submissions/<your-username>/solution.rs`.
- **Implement** everything marked with `todo!()`.
- **Test** your solution locally.
- **Commit** and **push** your `solution.rs` to your fork.
- **Create** a pull request to submit your solution.

## Testing Your Solution Locally

From inside your submission folder:

```bash
cd challenge-9/submissions/<your-username>
cargo test
```

Or from the `challenge-9/` directory:

```bash
./run_tests.sh <your-username>
```
