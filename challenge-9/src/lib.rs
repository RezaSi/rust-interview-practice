use std::collections::BTreeMap;
use std::fmt;

/// The data needed to create or replace a book.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewBook {
    pub title: String,
    pub author: String,
    pub published_year: u16,
    pub isbn: String,
    pub description: String,
}

impl NewBook {
    /// Turns the new book into a stored one with the given id.
    pub fn into_book(self, id: u64) -> Book {
        Book {
            id,
            title: self.title,
            author: self.author,
            published_year: self.published_year,
            isbn: self.isbn,
            description: self.description,
        }
    }
}

/// A stored book.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Book {
    pub id: u64,
    pub title: String,
    pub author: String,
    pub published_year: u16,
    pub isbn: String,
    pub description: String,
}

/// One problem with one field of a book.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldError {
    pub field: &'static str,
    pub reason: &'static str,
}

impl fmt::Display for FieldError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.field, self.reason)
    }
}

/// Everything the service can reject.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BookError {
    /// The book has one or more invalid fields.
    Invalid(Vec<FieldError>),
    /// No book has this id.
    NotFound(u64),
    /// Another book already has this ISBN.
    DuplicateIsbn(String),
}

impl fmt::Display for BookError {
    fn fmt(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!("describe {self:?}")
    }
}

impl std::error::Error for BookError {}

/// Storage for books. Implementations assign ids and never reuse them.
pub trait BookRepository {
    /// All books, ordered by id.
    fn all(&self) -> Vec<Book>;
    /// The book with this id, if there is one.
    fn get(&self, id: u64) -> Option<Book>;
    /// Stores a new book under the next free id and returns it.
    fn insert(&mut self, book: NewBook) -> Book;
    /// Replaces the book with this id, keeping the id. `None` if it doesn't exist.
    fn replace(&mut self, id: u64, book: NewBook) -> Option<Book>;
    /// Removes the book with this id and returns it. `None` if it doesn't exist.
    fn remove(&mut self, id: u64) -> Option<Book>;
}

/// A repository that keeps books in memory.
#[derive(Debug)]
pub struct InMemoryBookRepository {
    books: BTreeMap<u64, Book>,
    next_id: u64,
}

impl InMemoryBookRepository {
    /// Creates an empty repository. The first book gets id 1.
    pub fn new() -> Self {
        Self {
            books: BTreeMap::new(),
            next_id: 1,
        }
    }
}

impl Default for InMemoryBookRepository {
    fn default() -> Self {
        Self::new()
    }
}

impl BookRepository for InMemoryBookRepository {
    fn all(&self) -> Vec<Book> {
        todo!("list the {} stored books", self.books.len())
    }

    fn get(&self, id: u64) -> Option<Book> {
        todo!("find book {id}")
    }

    fn insert(&mut self, book: NewBook) -> Book {
        todo!("store {book:?} as book {}", self.next_id)
    }

    fn replace(&mut self, id: u64, book: NewBook) -> Option<Book> {
        todo!("replace book {id} with {book:?}")
    }

    fn remove(&mut self, id: u64) -> Option<Book> {
        todo!("remove book {id}")
    }
}

/// Returns every problem with `book`, in field order. Empty means valid.
pub fn validate(book: &NewBook) -> Vec<FieldError> {
    todo!("validate {book:?}")
}

/// Business rules on top of any repository.
pub struct BookService<R: BookRepository> {
    repository: R,
}

impl<R: BookRepository> BookService<R> {
    /// Creates a service that stores books in `repository`.
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    /// The repository this service uses.
    pub fn repository(&self) -> &R {
        &self.repository
    }

    /// All books, ordered by id.
    pub fn list(&self) -> Vec<Book> {
        todo!("list every book")
    }

    /// The book with this id.
    pub fn get(&self, id: u64) -> Result<Book, BookError> {
        todo!("get book {id}")
    }

    /// Validates and stores a new book.
    pub fn create(&mut self, book: NewBook) -> Result<Book, BookError> {
        todo!("create {book:?}")
    }

    /// Validates and replaces an existing book.
    pub fn update(&mut self, id: u64, book: NewBook) -> Result<Book, BookError> {
        todo!("update book {id} to {book:?}")
    }

    /// Deletes a book and returns it.
    pub fn delete(&mut self, id: u64) -> Result<Book, BookError> {
        todo!("delete book {id}")
    }

    /// Books whose author contains `query`, ignoring case, ordered by id.
    pub fn search_by_author(&self, query: &str) -> Vec<Book> {
        todo!("search authors for {query:?}")
    }

    /// Books whose title contains `query`, ignoring case, ordered by id.
    pub fn search_by_title(&self, query: &str) -> Vec<Book> {
        todo!("search titles for {query:?}")
    }
}
