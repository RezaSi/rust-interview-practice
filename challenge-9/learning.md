# Learning Materials for Book Management Service

## Layers

A typical web service has three layers, whatever the language:

1. **Handlers** turn HTTP into function calls and back: parse the path and the JSON body, call the service, pick a status code.
2. **The service** holds the business rules: what's valid, what must be unique, what happens on delete.
3. **The repository** stores and loads data and knows nothing about the rules.

Keeping the layers apart is what lets you test the rules without a database, and swap the database without touching the rules. This challenge builds layers 2 and 3; the axum crate track builds layer 1 on top of the same idea.

## Traits as the Seam Between Layers

The repository is a trait, so the service depends on *behavior*, not on a concrete storage type:

```rust
pub trait BookRepository {
    fn get(&self, id: u64) -> Option<Book>;
    fn insert(&mut self, book: NewBook) -> Book;
    // ...
}
```

There are two ways for the service to hold "some repository":

```rust
// Generic: the concrete type is known at compile time.
pub struct BookService<R: BookRepository> {
    repository: R,
}

// Trait object: the concrete type is decided at runtime.
pub struct DynBookService {
    repository: Box<dyn BookRepository>,
}
```

The generic version is monomorphized: the compiler generates a copy of `BookService` for each repository type you use, and every call is a direct call. The trait object version has one copy of the code and calls through a vtable. Generics are the default in Rust; trait objects are for when you need to choose at runtime or store mixed types together.

Either way, tests can pass their own implementation. The tests for this challenge use a `CountingRepository` that wraps the in-memory one and counts writes, to prove that invalid books never reach storage. In Go you'd write the same fake against an interface.

## Input Types and Stored Types

`NewBook` and `Book` look almost identical, and that's deliberate. A book that hasn't been stored yet has no id, so `NewBook` doesn't have the field at all. Nobody can create a book with a made-up id, or forget to assign one. Making invalid states impossible to represent is one of the most useful habits in Rust.

You can take the idea further and validate *by construction*:

```rust
pub struct Isbn(String);

impl TryFrom<&str> for Isbn {
    type Error = FieldError;

    fn try_from(raw: &str) -> Result<Self, Self::Error> {
        let digits: String = raw.chars().filter(|c| c.is_ascii_digit()).collect();
        // check length, return Err(...) if wrong
        Ok(Isbn(digits))
    }
}
```

Once an `Isbn` exists, it's known to be valid; functions that take one don't need to check again. This is often summed up as "parse, don't validate".

## Collecting Validation Errors

Returning the first problem is simpler; returning all of them is friendlier. A form that tells you about one error per submit is frustrating. The pattern is plain:

```rust
let mut errors = Vec::new();
if title.trim().is_empty() {
    errors.push(FieldError { field: "title", reason: "is required" });
}
// more rules...
if errors.is_empty() { Ok(()) } else { Err(BookError::Invalid(errors)) }
```

`&'static str` for the field names and reasons keeps `FieldError` cheap: no allocation, and the messages are fixed text anyway.

## Choosing a Map

`BTreeMap` keeps its keys sorted, so listing books by id is just iterating it. `HashMap` would be slightly faster for lookups but iterates in random order, so you'd have to sort on every listing. With sequential `u64` ids, a `BTreeMap` is the simpler choice.

## Owned Results

The repository returns `Book`, not `&Book`. A real database returns fresh rows anyway, and returning owned values keeps the trait free of lifetimes: `fn get(&self, id: u64) -> Option<&Book>` would tie every result to a borrow of the repository, which gets awkward as soon as the repository lives behind a lock. The cost is a clone per result, which is fine at this scale.

## From Here to a Web Server

A web server handles requests on many threads, and `create` needs `&mut self`. The usual approach is to share the service behind a lock:

```rust
type SharedBooks = Arc<Mutex<BookService<InMemoryBookRepository>>>;

// in an axum handler, with serde's Serialize derived for Book:
async fn get_book(
    State(books): State<SharedBooks>,
    Path(id): Path<u64>,
) -> Result<Json<Book>, StatusCode> {
    books.lock().unwrap().get(id).map(Json).map_err(|_| StatusCode::NOT_FOUND)
}
```

With a real database, the repository usually takes `&self` and the connection pool handles concurrency instead, and the trait methods become `async`.

## Coming from Go

If you solved this challenge in the Go track:

- **Interfaces vs traits:** a Go type satisfies `BookRepository` implicitly, just by having the methods. A Rust type has to say `impl BookRepository for InMemoryBookRepository`. Slightly more typing, but you can't satisfy an interface by accident, and the compiler points at the exact method you got wrong.
- **Pointers into storage:** Go's repository often returns `*Book` pointing into its map, so callers can modify stored data without going through the service. Returning owned copies closes that hole.
- **Ids:** the Go version uses UUID strings from `github.com/google/uuid`. A `u64` counter keeps this challenge dependency-free; the `uuid` crate exists when you need real UUIDs.
- **Errors:** Go uses sentinel errors (`ErrBookNotFound`) checked with `errors.Is`, and the handler maps them to status codes. In Rust the enum carries the details, and a `match` maps each variant to a status code. The compiler tells you when you forget one.
- **JSON:** Go's struct tags (`json:"published_year"`) become serde attributes. The serde crate track covers them.

## Further Reading

- [The Rust Book: Traits: Defining Shared Behavior](https://doc.rust-lang.org/book/ch10-02-traits.html)
- [The Rust Book: Using Trait Objects That Allow for Values of Different Types](https://doc.rust-lang.org/book/ch18-02-trait-objects.html)
- [`std::collections::BTreeMap`](https://doc.rust-lang.org/std/collections/struct.BTreeMap.html)
- [Parse, don't validate](https://lexi-lambda.github.io/blog/2019/11/05/parse-don-t-validate/), the article that named the idea
