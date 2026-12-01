[View the Scoreboard](SCOREBOARD.md)

# Axum Challenge 3: Validation and Errors

Build a **product catalog API** that checks everything it's given and says exactly what's wrong. A client that sends a bad product should learn about every problem in one response, with the field each one is in, and every kind of failure should get its own status code: a body that can't be read, a product that breaks the rules, a missing product, a duplicate SKU, a body that isn't JSON at all.

## Challenge Requirements

`app()` returns the router, with an empty catalog of its own.

**A valid product** is JSON with these fields:

| Field | Rule |
|-------|------|
| `name` | required, not blank, 2 to 100 characters |
| `description` | required, not blank, 10 to 500 characters |
| `price_cents` | required, greater than 0 |
| `category` | required: `electronics`, `clothing`, `books` or `home` |
| `sku` | required: 2 to 5 capital letters, a dash, then 3 to 6 digits, like `PROD-12345` |
| `in_stock` | optional, `false` when missing |
| `tags` | optional, empty when missing; at most 10 tags, each 2 to 20 characters |

Lengths are counted in characters, not bytes: `"Café"` is four characters long. Prices are whole cents, because floating-point numbers can't represent most amounts of money exactly.

**Routes:**

- `POST /products` creates a product, answering `201` with it. Ids start at 1.
- `PUT /products/{id}` replaces a product with a valid one, answering `200`.
- `GET /products/{id}` returns one product.
- `GET /products` lists products in id order, optionally filtered by `category`, `in_stock`, `min_price_cents` and `max_price_cents` query parameters, which combine.
- `POST /products/bulk` takes a JSON array of 1 to 100 products. Each one is checked and created on its own: the valid ones are created, in order, and the others are reported with their index in the array and what was wrong with them. It always answers `200`, with `success` true only if every product was created.

**Errors.** Every response is JSON in the `ApiResponse` shape, which now has a `details` list for validation errors:

- `400` with `"details"`: the product breaks the rules above. Every problem is listed, each with the `field` it's in and a `message`. A bad tag's field is `tags[<index>]`, as in `tags[1]`; too many tags is `tags`. A `category` filter that isn't a category gets the same treatment.
- `400` without details: the body can't be read as a product at all (broken JSON, a field of the wrong type, not an object), the id isn't a number, a query parameter has the wrong type, or a batch has no products or more than 100.
- `404`: the product doesn't exist.
- `409 Conflict`: another product already has that SKU. In a batch, a duplicate SKU, including one earlier in the same batch, is reported as a failure with an `sku` detail.
- `415 Unsupported Media Type`: the request isn't marked as JSON with `Content-Type: application/json`.

A request that fails changes nothing.

## Types and Function Signatures

```rust
pub struct Product {
    pub id: u64,
    pub name: String,
    pub description: String,
    pub price_cents: u64,
    pub category: Category,
    pub sku: String,
    pub in_stock: bool,
    pub tags: Vec<String>,
}

pub enum Category { Electronics, Clothing, Books, Home }

pub struct FieldError {
    pub field: String,
    pub message: String,
}

pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<String>,
    pub details: Option<Vec<FieldError>>,
}

pub fn app() -> Router;
```

## Request and Response Examples

**POST /products** with `{"name": "é", "price_cents": 0, "tags": ["ok", "x"]}`:

```json
{
  "success": false,
  "error": "validation failed",
  "details": [
    {"field": "name", "message": "must be 2 to 100 characters"},
    {"field": "description", "message": "is required"},
    {"field": "price_cents", "message": "must be greater than 0"},
    {"field": "category", "message": "is required"},
    {"field": "sku", "message": "is required"},
    {"field": "tags[1]", "message": "must be 2 to 20 characters"}
  ]
}
```

**POST /products/bulk** with three products where the second is invalid:

```json
{
  "success": false,
  "data": {
    "created": [{"id": 1, "...": "..."}, {"id": 2, "...": "..."}],
    "failed": [{"index": 1, "details": [{"field": "sku", "message": "..."}]}]
  }
}
```

The messages are up to you; the tests check the fields.

## Testing Requirements

Your solution must pass tests for:

- creating a valid product, with defaults for the optional fields
- reporting every missing field in one response
- measuring lengths in characters, rejecting blank text, prices that aren't positive, unknown categories, malformed SKUs and bad tags
- `400` without details for bodies that can't be read, and `415` for bodies that aren't marked as JSON
- `409` for duplicate SKUs, on create and on update, while a product can keep its own SKU
- updating, getting and listing products, with every filter
- batches that create the valid products and report the rest, batches that fully succeed, and batches of the wrong size

## Instructions

- **Fork** the repository.
- **Clone** your fork to your local machine.
- **Run** `./create_submission.sh crates/axum/challenge-3-validation-errors` from the repository root. It copies the starter code to `crates/axum/challenge-3-validation-errors/submissions/<your-username>/solution.rs`.
- **Implement** `app()` and its handlers.
- **Test** your solution locally.
- **Commit** and **push** your `solution.rs` to your fork.
- **Create** a pull request to submit your solution.

## Testing Your Solution Locally

From inside your submission folder:

```bash
cd crates/axum/challenge-3-validation-errors/submissions/<your-username>
cargo test
```

Or from the challenge's directory:

```bash
./run_tests.sh <your-username>
```

The first build compiles axum and its dependencies, which takes a minute or two. Later runs only recompile your code.
