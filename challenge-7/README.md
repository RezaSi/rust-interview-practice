[View the Scoreboard](SCOREBOARD.md)

# Challenge 7: Bank Account with Error Handling

## Problem Statement

Implement a bank account that reports every failure as a typed error instead of a panic or a magic value, and that several threads can use at the same time.

Two things are different from the Go version of this challenge, on purpose:

- **Money is stored in cents, as `u64`.** Floating point can't represent most decimal amounts exactly (`0.1 + 0.2 != 0.3`), which is why real financial code uses integers. A nice side effect: an amount can't be negative, so Go's `NegativeAmountError` simply doesn't exist here. The type system rules that mistake out.
- **The account is shared, not mutated through `&mut`.** Every method takes `&self`, and the balance lives in a `Mutex`. That makes `transfer` interesting: it has to lock two accounts without deadlocking.

## Types and Function Signatures

```rust
pub const MAX_TRANSACTION: u64 = 1_000_000; // $10,000.00

pub enum AccountError {
    EmptyId,
    EmptyOwner,
    InitialBalanceBelowMinimum { initial_balance: u64, min_balance: u64 },
    InsufficientFunds { balance: u64, requested: u64, min_balance: u64 },
    ExceedsLimit { amount: u64, limit: u64 },
    SameAccount,
}

impl fmt::Display for AccountError { /* you write this */ }
impl std::error::Error for AccountError {}

pub struct BankAccount { /* id, owner, min_balance, balance: Mutex<u64> */ }

impl BankAccount {
    pub fn new(id: &str, owner: &str, initial_balance: u64, min_balance: u64) -> Result<Self, AccountError>
    pub fn id(&self) -> &str          // provided
    pub fn owner(&self) -> &str       // provided
    pub fn min_balance(&self) -> u64  // provided
    pub fn balance(&self) -> u64
    pub fn deposit(&self, amount: u64) -> Result<(), AccountError>
    pub fn withdraw(&self, amount: u64) -> Result<(), AccountError>
    pub fn transfer(&self, amount: u64, to: &BankAccount) -> Result<(), AccountError>
}
```

## Requirements

1. **Opening an account:** `new` rejects an empty id (`EmptyId`), an empty owner (`EmptyOwner`), and an initial balance below the minimum balance (`InitialBalanceBelowMinimum`). An initial balance equal to the minimum is fine.
2. **Limits:** a deposit, withdrawal or transfer larger than `MAX_TRANSACTION` fails with `ExceedsLimit`. Check the limit before anything else. Zero is a valid amount.
3. **Minimum balance:** a withdrawal or transfer that would leave less than `min_balance` in the account fails with `InsufficientFunds`, carrying the balance before the operation, the requested amount and the minimum.
4. **Transfers** move money from `self` to `to`, all or nothing: if the transfer fails, neither balance changes. A transfer to the same account (same id) fails with `SameAccount`. Account ids are unique.
5. **No partial updates:** a failed operation never changes a balance.
6. **Thread safety:** any method can be called from many threads at once, including transfers in opposite directions between the same two accounts. That must not deadlock.
7. **Error messages:** `Display` writes amounts as dollars with two decimals:

| Error | Message |
|-------|---------|
| `EmptyId` | `account id must not be empty` |
| `EmptyOwner` | `account owner must not be empty` |
| `InitialBalanceBelowMinimum { 5000, 10000 }` | `initial balance 50.00 is below the minimum balance of 100.00` |
| `InsufficientFunds { 100000, 95005, 10000 }` | `insufficient funds: balance 1000.00, requested 950.05, minimum balance 100.00` |
| `ExceedsLimit { 1000001, 1000000 }` | `amount 10000.01 exceeds the transaction limit of 10000.00` |
| `SameAccount` | `cannot transfer money from an account to itself` |

## Sample Usage

```rust
let alice = BankAccount::new("ACC001", "Alice", 100_000, 10_000)?; // $1,000.00, minimum $100.00
let bob = BankAccount::new("ACC002", "Bob", 50_000, 5_000)?;

alice.deposit(20_000)?;          // $1,200.00
alice.withdraw(5_000)?;          // $1,150.00
alice.transfer(30_000, &bob)?;   // Alice $850.00, Bob $800.00

match alice.withdraw(80_000) {
    Err(AccountError::InsufficientFunds { balance, requested, .. }) => {
        println!("only {balance} cents, can't take {requested}");
    }
    other => println!("{other:?}"),
}
```

## Instructions

- **Fork** the repository.
- **Clone** your fork to your local machine.
- **Run** `./create_submission.sh 7` from the repository root. It copies the starter code to `challenge-7/submissions/<your-username>/solution.rs`.
- **Implement** everything marked with `todo!()`.
- **Test** your solution locally.
- **Commit** and **push** your `solution.rs` to your fork.
- **Create** a pull request to submit your solution.

## Testing Your Solution Locally

From inside your submission folder:

```bash
cd challenge-7/submissions/<your-username>
cargo test
```

Or from the `challenge-7/` directory:

```bash
./run_tests.sh <your-username>
```

The deadlock tests give up after a few seconds, so a deadlocking solution fails instead of hanging.
