use challenge_9::{
    Book, BookError, BookRepository, BookService, FieldError, InMemoryBookRepository, NewBook,
    validate,
};

fn new_book(title: &str, author: &str, published_year: u16, isbn: &str) -> NewBook {
    NewBook {
        title: title.to_string(),
        author: author.to_string(),
        published_year,
        isbn: isbn.to_string(),
        description: String::new(),
    }
}

fn gopl() -> NewBook {
    new_book(
        "The Go Programming Language",
        "Alan A. A. Donovan, Brian W. Kernighan",
        2015,
        "978-0134190440",
    )
}

fn go_in_action() -> NewBook {
    new_book("Go in Action", "William Kennedy", 2015, "978-1617291784")
}

fn k_and_r() -> NewBook {
    new_book(
        "The C Programming Language",
        "Brian W. Kernighan, Dennis M. Ritchie",
        1988,
        "978-0131103627",
    )
}

fn rust_book() -> NewBook {
    new_book(
        "The Rust Programming Language",
        "Steve Klabnik, Carol Nichols",
        2023,
        "978-1718503106",
    )
}

fn service() -> BookService<InMemoryBookRepository> {
    BookService::new(InMemoryBookRepository::new())
}

fn titles(books: &[Book]) -> Vec<&str> {
    books.iter().map(|b| b.title.as_str()).collect()
}

/// Wraps the in-memory repository and counts the writes that reach it.
#[derive(Default)]
struct CountingRepository {
    inner: InMemoryBookRepository,
    writes: usize,
}

impl BookRepository for CountingRepository {
    fn all(&self) -> Vec<Book> {
        self.inner.all()
    }

    fn get(&self, id: u64) -> Option<Book> {
        self.inner.get(id)
    }

    fn insert(&mut self, book: NewBook) -> Book {
        self.writes += 1;
        self.inner.insert(book)
    }

    fn replace(&mut self, id: u64, book: NewBook) -> Option<Book> {
        self.writes += 1;
        self.inner.replace(id, book)
    }

    fn remove(&mut self, id: u64) -> Option<Book> {
        self.writes += 1;
        self.inner.remove(id)
    }
}

#[test]
fn repository_assigns_increasing_ids() {
    let mut repository = InMemoryBookRepository::new();

    let first = repository.insert(gopl());
    let second = repository.insert(go_in_action());

    assert_eq!(first, gopl().into_book(1));
    assert_eq!(second.id, 2);
    assert_eq!(repository.get(2), Some(go_in_action().into_book(2)));
    assert_eq!(repository.get(3), None);
}

#[test]
fn repository_lists_books_by_id() {
    let mut repository = InMemoryBookRepository::new();
    for book in [k_and_r(), gopl(), rust_book()] {
        repository.insert(book);
    }

    let ids: Vec<u64> = repository.all().iter().map(|b| b.id).collect();

    assert_eq!(ids, [1, 2, 3]);
}

#[test]
fn repository_never_reuses_ids() {
    let mut repository = InMemoryBookRepository::new();
    repository.insert(gopl());
    let removed = repository.insert(go_in_action());

    assert_eq!(repository.remove(removed.id), Some(removed));
    assert_eq!(repository.insert(k_and_r()).id, 3);
}

#[test]
fn repository_replace_and_remove_missing_books() {
    let mut repository = InMemoryBookRepository::new();
    repository.insert(gopl());

    assert_eq!(
        repository.replace(1, rust_book()),
        Some(rust_book().into_book(1))
    );
    assert_eq!(repository.get(1), Some(rust_book().into_book(1)));
    assert_eq!(repository.replace(9, gopl()), None);
    assert_eq!(repository.remove(9), None);
    assert_eq!(repository.all().len(), 1);
}

#[test]
fn new_service_has_no_books() {
    assert!(service().list().is_empty());
}

#[test]
fn create_and_get_a_book() {
    let mut books = service();

    let created = books.create(gopl()).unwrap();

    assert_eq!(created, gopl().into_book(1));
    assert_eq!(books.get(1), Ok(created));
    assert_eq!(books.get(42), Err(BookError::NotFound(42)));
}

#[test]
fn validation_reports_every_problem() {
    let mut book = new_book("  ", "", 2020, "12-34");
    book.description = "No title, no author, bad ISBN".to_string();

    assert_eq!(
        validate(&book),
        [
            FieldError {
                field: "title",
                reason: "is required"
            },
            FieldError {
                field: "author",
                reason: "is required"
            },
            FieldError {
                field: "isbn",
                reason: "must have 10 or 13 digits"
            },
        ]
    );
    assert_eq!(validate(&gopl()), []);
}

#[test]
fn isbn_ignores_hyphens_and_spaces() {
    let ten_digits = new_book("The C Programming Language", "K&R", 1988, "0-13-110362-8");
    let with_spaces = new_book("Go in Action", "William Kennedy", 2015, "978 1617291784");
    let letters = new_book("Go in Action", "William Kennedy", 2015, "978-161729178X");
    let too_long = new_book("Go in Action", "William Kennedy", 2015, "978-16172917840");

    assert_eq!(validate(&ten_digits), []);
    assert_eq!(validate(&with_spaces), []);
    assert_eq!(validate(&letters).len(), 1);
    assert_eq!(validate(&too_long).len(), 1);
}

#[test]
fn create_rejects_an_invalid_book() {
    let mut books = service();

    let result = books.create(new_book("", "Somebody", 2001, "978-0134190440"));

    assert_eq!(
        result,
        Err(BookError::Invalid(vec![FieldError {
            field: "title",
            reason: "is required"
        }]))
    );
    assert!(books.list().is_empty());
}

#[test]
fn invalid_books_never_reach_the_repository() {
    let mut books = BookService::new(CountingRepository::default());

    let _ = books.create(new_book("", "", 0, ""));
    let _ = books.update(1, new_book("", "", 0, ""));

    assert_eq!(books.repository().writes, 0);
}

#[test]
fn create_rejects_a_duplicate_isbn() {
    let mut books = service();
    books.create(gopl()).unwrap();

    let same_isbn = new_book("A Different Title", "Someone Else", 2020, "9780134190440");

    assert_eq!(
        books.create(same_isbn),
        Err(BookError::DuplicateIsbn("9780134190440".to_string()))
    );
    assert_eq!(books.list().len(), 1);
}

#[test]
fn update_replaces_the_fields_and_keeps_the_id() {
    let mut books = service();
    books.create(gopl()).unwrap();
    books.create(go_in_action()).unwrap();

    let mut second_edition = go_in_action();
    second_edition.title = "Go in Action, Second Edition".to_string();
    second_edition.published_year = 2023;

    let updated = books.update(2, second_edition.clone()).unwrap();

    assert_eq!(updated, second_edition.into_book(2));
    assert_eq!(books.get(2), Ok(updated));
    assert_eq!(books.get(1), Ok(gopl().into_book(1)));
}

#[test]
fn update_a_missing_book() {
    let mut books = service();

    assert_eq!(books.update(7, gopl()), Err(BookError::NotFound(7)));
}

#[test]
fn update_checks_isbn_uniqueness_against_other_books_only() {
    let mut books = service();
    books.create(gopl()).unwrap();
    books.create(go_in_action()).unwrap();

    let mut renamed = gopl();
    renamed.title = "The Go Programming Language (Paperback)".to_string();
    assert!(
        books.update(1, renamed).is_ok(),
        "a book keeps its own ISBN"
    );

    let stolen_isbn = new_book("Go in Action", "William Kennedy", 2015, "978-0134190440");
    assert_eq!(
        books.update(2, stolen_isbn),
        Err(BookError::DuplicateIsbn("978-0134190440".to_string()))
    );
}

#[test]
fn validation_comes_before_the_existence_check() {
    let mut books = service();

    let result = books.update(7, new_book("", "Somebody", 2001, "978-0134190440"));

    assert!(
        matches!(result, Err(BookError::Invalid(_))),
        "got {result:?}"
    );
}

#[test]
fn delete_returns_the_removed_book() {
    let mut books = service();
    books.create(gopl()).unwrap();
    books.create(rust_book()).unwrap();

    assert_eq!(books.delete(1), Ok(gopl().into_book(1)));
    assert_eq!(books.get(1), Err(BookError::NotFound(1)));
    assert_eq!(titles(&books.list()), ["The Rust Programming Language"]);
    assert_eq!(books.delete(1), Err(BookError::NotFound(1)));
}

#[test]
fn search_by_author_is_a_case_insensitive_substring_match() {
    let mut books = service();
    for book in [gopl(), go_in_action(), k_and_r()] {
        books.create(book).unwrap();
    }

    let found = books.search_by_author("kernighan");

    assert_eq!(
        titles(&found),
        ["The Go Programming Language", "The C Programming Language"]
    );
}

#[test]
fn search_by_title() {
    let mut books = service();
    for book in [gopl(), go_in_action(), k_and_r(), rust_book()] {
        books.create(book).unwrap();
    }

    assert_eq!(
        titles(&books.search_by_title("go")),
        ["The Go Programming Language", "Go in Action"]
    );
    assert!(books.search_by_title("Haskell").is_empty());
}

#[test]
fn errors_have_readable_messages() {
    let invalid = BookError::Invalid(vec![
        FieldError {
            field: "title",
            reason: "is required",
        },
        FieldError {
            field: "isbn",
            reason: "must have 10 or 13 digits",
        },
    ]);

    assert_eq!(
        invalid.to_string(),
        "invalid book: title is required; isbn must have 10 or 13 digits"
    );
    assert_eq!(BookError::NotFound(7).to_string(), "book 7 not found");
    assert_eq!(
        BookError::DuplicateIsbn("978-0134190440".into()).to_string(),
        "a book with ISBN 978-0134190440 already exists"
    );
}
