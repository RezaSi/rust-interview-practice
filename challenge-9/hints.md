# Hints for Book Management Service

## Hint 1: Start with the Repository
Get `InMemoryBookRepository` working first; the service tests depend on it. A `BTreeMap<u64, Book>` keeps its keys sorted, so `self.books.values()` already walks the books in id order. Collect cloned values to return them.

## Hint 2: Ids That Never Come Back
Don't derive the next id from the number of books: after a removal, `len() + 1` hands out an id that was used before. Keep `next_id` as a counter that only goes up.

## Hint 3: Replacing in Place
`BTreeMap::get_mut` gives you `Option<&mut Book>`. With `?` you can return `None` early when the id doesn't exist, then overwrite the book through the mutable reference.

## Hint 4: Collect Every Validation Error
Start with an empty `Vec<FieldError>` and push one entry per failed rule, in field order. `str::trim` handles whitespace-only titles. For the ISBN, build a string without `-` and ` `, then check its length and that every character is a digit.

## Hint 5: One Check Function for Create and Update
Both operations do the same thing before touching storage: validate, then make sure no *other* book has the same ISBN digits. Write a private helper that takes the book and an `Option<u64>` with the id to ignore (`None` for create, `Some(id)` for update), and returns `Result<(), BookError>`. Then `create` and `update` start with `self.check(&book, ...)?;`.

## Hint 6: Turning `Option` into `Result`
The repository returns `Option`, the service returns `Result`. `option.ok_or(BookError::NotFound(id))` converts one into the other.

## Hint 7: Searching
Lowercase the query once, then keep the books whose field, lowercased, contains it:

```rust
let query = query.to_lowercase();
self.repository
    .all()
    .into_iter()
    .filter(|book| book.author.to_lowercase().contains(&query))
    .collect()
```

Both searches look like this except for the field, so a helper that takes a closure picking the field avoids writing it twice.
