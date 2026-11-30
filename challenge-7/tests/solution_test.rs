use std::error::Error;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Barrier};
use std::thread;
use std::time::Duration;

use challenge_7::{AccountError, BankAccount, MAX_TRANSACTION};

/// $1,000.00 with a $100.00 minimum.
fn alice() -> BankAccount {
    BankAccount::new("ACC001", "Alice", 100_000, 10_000).unwrap()
}

/// $500.00 with a $50.00 minimum.
fn bob() -> BankAccount {
    BankAccount::new("ACC002", "Bob", 50_000, 5_000).unwrap()
}

/// Runs `f` on another thread and fails the test if it doesn't finish in time,
/// so a deadlock shows up as a failure instead of a test run that never ends.
fn finishes_within<T: Send + 'static>(seconds: u64, f: impl FnOnce() -> T + Send + 'static) -> T {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let _ = tx.send(f());
    });
    match rx.recv_timeout(Duration::from_secs(seconds)) {
        Ok(value) => value,
        Err(RecvTimeoutError::Timeout) => {
            panic!("didn't finish within {seconds}s, most likely a deadlock")
        }
        Err(RecvTimeoutError::Disconnected) => panic!("the operation panicked"),
    }
}

#[test]
fn opens_an_account() {
    let account = BankAccount::new("ACC001", "Alice", 100_000, 10_000).unwrap();

    assert_eq!(account.id(), "ACC001");
    assert_eq!(account.owner(), "Alice");
    assert_eq!(account.balance(), 100_000);
    assert_eq!(account.min_balance(), 10_000);
}

#[test]
fn empty_id_or_owner_is_rejected() {
    assert_eq!(
        BankAccount::new("", "Alice", 100_000, 10_000).unwrap_err(),
        AccountError::EmptyId
    );
    assert_eq!(
        BankAccount::new("ACC001", "", 100_000, 10_000).unwrap_err(),
        AccountError::EmptyOwner
    );
}

#[test]
fn initial_balance_must_cover_the_minimum() {
    assert_eq!(
        BankAccount::new("ACC001", "Alice", 5_000, 10_000).unwrap_err(),
        AccountError::InitialBalanceBelowMinimum {
            initial_balance: 5_000,
            min_balance: 10_000
        }
    );

    let exactly_the_minimum = BankAccount::new("ACC001", "Alice", 10_000, 10_000).unwrap();
    assert_eq!(exactly_the_minimum.balance(), 10_000);
}

#[test]
fn deposit_adds_to_the_balance() {
    let account = alice();

    account.deposit(50_000).unwrap();
    account.deposit(0).unwrap();
    account.deposit(1).unwrap();

    assert_eq!(account.balance(), 150_001);
}

#[test]
fn deposit_over_the_limit_is_rejected() {
    let account = alice();

    assert_eq!(
        account.deposit(MAX_TRANSACTION + 1),
        Err(AccountError::ExceedsLimit {
            amount: MAX_TRANSACTION + 1,
            limit: MAX_TRANSACTION
        })
    );
    assert_eq!(
        account.balance(),
        100_000,
        "a rejected deposit must not change the balance"
    );

    account.deposit(MAX_TRANSACTION).unwrap();
    assert_eq!(account.balance(), 100_000 + MAX_TRANSACTION);
}

#[test]
fn withdraw_takes_money_out() {
    let account = alice();

    account.withdraw(20_000).unwrap();
    assert_eq!(account.balance(), 80_000);

    account.withdraw(70_000).unwrap();
    assert_eq!(
        account.balance(),
        10_000,
        "withdrawing down to exactly the minimum is allowed"
    );

    account.withdraw(0).unwrap();
    assert_eq!(account.balance(), 10_000);
}

#[test]
fn withdraw_below_the_minimum_is_rejected() {
    let account = alice();

    assert_eq!(
        account.withdraw(95_000),
        Err(AccountError::InsufficientFunds {
            balance: 100_000,
            requested: 95_000,
            min_balance: 10_000
        })
    );
    assert_eq!(account.balance(), 100_000);

    assert!(matches!(
        account.withdraw(500_000),
        Err(AccountError::InsufficientFunds { .. })
    ));
}

#[test]
fn the_limit_is_checked_before_the_balance() {
    let account = alice();

    assert_eq!(
        account.withdraw(MAX_TRANSACTION + 1),
        Err(AccountError::ExceedsLimit {
            amount: MAX_TRANSACTION + 1,
            limit: MAX_TRANSACTION
        })
    );
    assert_eq!(account.balance(), 100_000);
}

#[test]
fn transfer_moves_money_between_accounts() {
    let (from, to) = (alice(), bob());

    from.transfer(30_000, &to).unwrap();

    assert_eq!(from.balance(), 70_000);
    assert_eq!(to.balance(), 80_000);
}

#[test]
fn failed_transfer_changes_neither_account() {
    let (from, to) = (alice(), bob());

    assert_eq!(
        from.transfer(95_000, &to),
        Err(AccountError::InsufficientFunds {
            balance: 100_000,
            requested: 95_000,
            min_balance: 10_000
        })
    );
    assert!(matches!(
        from.transfer(MAX_TRANSACTION + 1, &to),
        Err(AccountError::ExceedsLimit { .. })
    ));

    assert_eq!(from.balance(), 100_000);
    assert_eq!(to.balance(), 50_000);
}

#[test]
fn transfer_to_the_same_account_is_rejected() {
    let account = Arc::new(alice());
    let same = Arc::clone(&account);

    let result = finishes_within(5, move || same.transfer(10_000, &same));

    assert_eq!(result, Err(AccountError::SameAccount));
    assert_eq!(account.balance(), 100_000);
}

#[test]
fn errors_have_readable_messages() {
    let cases = [
        (AccountError::EmptyId, "account id must not be empty"),
        (AccountError::EmptyOwner, "account owner must not be empty"),
        (
            AccountError::InitialBalanceBelowMinimum {
                initial_balance: 5_000,
                min_balance: 10_000,
            },
            "initial balance 50.00 is below the minimum balance of 100.00",
        ),
        (
            AccountError::InsufficientFunds {
                balance: 100_000,
                requested: 95_005,
                min_balance: 10_000,
            },
            "insufficient funds: balance 1000.00, requested 950.05, minimum balance 100.00",
        ),
        (
            AccountError::ExceedsLimit {
                amount: 1_000_001,
                limit: 1_000_000,
            },
            "amount 10000.01 exceeds the transaction limit of 10000.00",
        ),
        (
            AccountError::SameAccount,
            "cannot transfer money from an account to itself",
        ),
    ];

    for (error, message) in cases {
        assert_eq!(error.to_string(), message);
    }
}

#[test]
fn errors_work_with_the_question_mark_operator() {
    fn pay_rent(account: &BankAccount) -> Result<u64, Box<dyn Error>> {
        account.withdraw(120_000)?;
        Ok(account.balance())
    }

    let error = pay_rent(&alice()).unwrap_err();

    assert_eq!(
        error.to_string(),
        "insufficient funds: balance 1000.00, requested 1200.00, minimum balance 100.00"
    );
    assert!(error.downcast_ref::<AccountError>().is_some());
}

#[test]
fn concurrent_deposits_and_withdrawals_add_up() {
    let account = alice();
    let threads = 8;
    let start = Barrier::new(threads);

    thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                start.wait();
                for _ in 0..200 {
                    account.deposit(100).unwrap();
                    account.withdraw(50).unwrap();
                }
            });
        }
    });

    assert_eq!(account.balance(), 100_000 + 8 * 200 * 50);
}

#[test]
fn opposite_transfers_do_not_deadlock() {
    let a = Arc::new(BankAccount::new("A", "Ann", 10_000_000, 0).unwrap());
    let b = Arc::new(BankAccount::new("B", "Ben", 10_000_000, 0).unwrap());
    let (a2, b2) = (Arc::clone(&a), Arc::clone(&b));

    finishes_within(20, move || {
        let start = Barrier::new(2);
        thread::scope(|scope| {
            scope.spawn(|| {
                start.wait();
                for _ in 0..2_000 {
                    a2.transfer(10, &b2).unwrap();
                }
            });
            scope.spawn(|| {
                start.wait();
                for _ in 0..2_000 {
                    b2.transfer(7, &a2).unwrap();
                }
            });
        });
    });

    assert_eq!(a.balance(), 10_000_000 - 2_000 * 10 + 2_000 * 7);
    assert_eq!(b.balance(), 10_000_000 + 2_000 * 10 - 2_000 * 7);
}
