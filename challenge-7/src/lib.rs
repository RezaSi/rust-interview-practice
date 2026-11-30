use std::fmt;
use std::sync::Mutex;

/// The largest amount, in cents, that one deposit, withdrawal or transfer may
/// move: $10,000.00.
pub const MAX_TRANSACTION: u64 = 1_000_000;

/// Everything that can go wrong when opening or using an account.
/// All amounts are in cents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AccountError {
    /// The account id is empty.
    EmptyId,
    /// The owner's name is empty.
    EmptyOwner,
    /// An account can't be opened with less than its minimum balance.
    InitialBalanceBelowMinimum {
        initial_balance: u64,
        min_balance: u64,
    },
    /// The withdrawal or transfer would take the balance below the minimum.
    InsufficientFunds {
        balance: u64,
        requested: u64,
        min_balance: u64,
    },
    /// The amount is larger than `MAX_TRANSACTION`.
    ExceedsLimit { amount: u64, limit: u64 },
    /// A transfer from an account to itself.
    SameAccount,
}

impl fmt::Display for AccountError {
    fn fmt(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!("describe {self:?} in words")
    }
}

impl std::error::Error for AccountError {}

/// A bank account that can be shared between threads.
#[derive(Debug)]
pub struct BankAccount {
    id: String,
    owner: String,
    min_balance: u64,
    balance: Mutex<u64>,
}

impl BankAccount {
    /// Opens an account. All amounts are in cents.
    pub fn new(
        id: &str,
        owner: &str,
        initial_balance: u64,
        min_balance: u64,
    ) -> Result<Self, AccountError> {
        todo!("open {id:?} for {owner:?} with {initial_balance} cents, minimum {min_balance}")
    }

    /// The account's id.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// The owner's name.
    pub fn owner(&self) -> &str {
        &self.owner
    }

    /// The balance the account must never go below, in cents.
    pub fn min_balance(&self) -> u64 {
        self.min_balance
    }

    /// The current balance, in cents.
    pub fn balance(&self) -> u64 {
        todo!("read the balance from {:?}", self.balance)
    }

    /// Adds `amount` cents to the balance.
    pub fn deposit(&self, amount: u64) -> Result<(), AccountError> {
        todo!("deposit {amount} cents into {}", self.id)
    }

    /// Takes `amount` cents out of the balance.
    pub fn withdraw(&self, amount: u64) -> Result<(), AccountError> {
        todo!("withdraw {amount} cents from {}", self.id)
    }

    /// Moves `amount` cents from this account to `to`, all or nothing.
    pub fn transfer(&self, amount: u64, to: &BankAccount) -> Result<(), AccountError> {
        todo!("move {amount} cents from {} to {}", self.id, to.id)
    }
}
