# Hints for Validation and Errors

## Hint 1: Two Types for One Product
Deserialize the body into an input type where every field is an `Option`, and validate that into a separate type whose fields are all present and checked. With `Option` fields, a missing `name` is just one more problem to report, not a deserialization error that stops everything else. Take `price_cents` as an `i64`, so that `-500` is a validation problem rather than a type error.

## Hint 2: Collect, Don't Return
Validate every field before deciding anything: push each problem onto a `Vec<FieldError>`, and only at the end return `Ok(product)` if the list is empty. A small helper for text fields, checking presence, blankness and length in one place, keeps it short. `text.chars().count()` counts characters; `text.len()` counts bytes.

## Hint 3: One Error Type for Every Status
An enum with a variant per kind of failure, such as `Malformed(String)`, `Invalid(Vec<FieldError>)`, `NotFound`, `Conflict(String)` and `NotJson(String)`, with an `IntoResponse` impl that picks the status code and builds the JSON body. Handlers return `Result<Response, ApiError>` and use `?`.

## Hint 4: Your Own `Json` Extractor
`Json<T>` rejects bodies before your handler runs, in plain text. A wrapper type with its own `FromRequest` impl can call `Json::<T>::from_request(request, state).await` and turn each `JsonRejection` into your error type: `JsonRejection::MissingJsonContentType` into a `415`, everything else into a `400`. Use it in every handler that takes a body.

## Hint 5: Checking SKUs Without a Regex
`sku.split_once('-')` gives the letters and the digits. Then check each part's length, and its bytes with `is_ascii_uppercase` and `is_ascii_digit`. For uniqueness, look for another product with the same SKU, and when updating, skip the product being updated.

## Hint 6: Batches
Process the array one product at a time, in order, holding the lock for the whole batch so that a duplicate earlier in the batch counts. For each one, validation problems or a taken SKU go into `failed` with the product's index, anything else is created. Check the batch's size before touching anything.
