# Hints for Bank Account with Error Handling

## Hint 1: Validate, Then Build
`new` is a chain of early returns: `if id.is_empty() { return Err(AccountError::EmptyId); }` and so on. Only build the struct once every check has passed, with the balance wrapped in `Mutex::new(initial_balance)`.

## Hint 2: Reading a Value Behind a Mutex
`self.balance.lock()` returns a `Result` (it fails only if another thread panicked while holding the lock), and unwrapping it gives a `MutexGuard<u64>`. The guard dereferences to the value: `*guard` reads it, `*guard += amount` changes it. The lock is released when the guard goes out of scope.

## Hint 3: One Helper Per Rule
The limit check is the same in three methods. A small function `fn check_limit(amount: u64) -> Result<(), AccountError>` lets each method start with `check_limit(amount)?;`. The `?` returns the error to the caller if there is one.

## Hint 4: Subtracting Without Underflow
With unsigned numbers, `balance - amount` panics when `amount` is larger (in debug builds). `balance.checked_sub(amount)` returns `None` instead. Combine it with the minimum balance check and turn the `None` into `InsufficientFunds` with `ok_or(...)`.

## Hint 5: Formatting Cents
`95_005 / 100` is `950` and `95_005 % 100` is `5`. To print `5` as `05`, use a width and a fill character: `format!("{}.{:02}", cents / 100, cents % 100)`. A small wrapper type with its own `Display` impl keeps the error messages readable.

## Hint 6: Why Transfers Deadlock
If `transfer` locks `self` first and `to` second, then "A to B" and "B to A" running at the same time can each grab their first lock and wait forever for the second. The fix is to always lock the two accounts in the same global order, for example by id, no matter which one is the source.

## Hint 7: Locking in Order
```rust
if self.id == to.id {
    return Err(AccountError::SameAccount); // locking the same mutex twice would hang
}
let (mut from_balance, mut to_balance) = if self.id < to.id {
    let from = self.balance.lock().unwrap();
    (from, to.balance.lock().unwrap())
} else {
    let other = to.balance.lock().unwrap();
    (self.balance.lock().unwrap(), other)
};
// check the funds, then update both guards
```
