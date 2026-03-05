use std::{collections::HashMap, fmt::Display};

use crate::AccountError;

pub trait AccountActions: Display {
    fn new(id: u16) -> Self;
    fn deposit(&mut self, client: u16, tx: u32, amount: f64) -> Result<(), AccountError>;
    fn withdrawal(&mut self, client: u16, tx: u32, amount: f64) -> Result<(), AccountError>;
    fn dispute(&mut self, client: u16, tx: u32) -> Result<(), AccountError>;
    fn chargeback(&mut self, client: u16, tx: u32) -> Result<(), AccountError>;
    fn resolve(&mut self, client: u16, tx: u32) -> Result<(), AccountError>;
}

#[derive(Debug, Clone)]
pub struct StoredTransaction {
    amount: f64,
    disputed: bool,
}

/// A basic account that stores the account ID, available balance, held balance, total balance, and locked status.
pub struct Account {
    id: u16,

    available: f64,
    held: f64,
    total: f64,
    locked: bool,

    history: HashMap<u32, StoredTransaction>,
}

impl Account {
    /// Checks if the account is locked.
    pub fn is_account_locked(&self, client: u16) -> Result<(), AccountError> {
        if self.locked {
            return Err(AccountError::Locked(format!(
                "Account {} is locked",
                client
            )));
        }
        Ok(())
    }

    /// Checks if the amount is valid.
    pub fn is_amount_valid(&self, client: u16, amount: f64) -> Result<(), AccountError> {
        if amount <= 0.0 {
            return Err(AccountError::InvalidAmount(format!(
                "Client {} has invalid amount: {}",
                client, amount
            )));
        }
        Ok(())
    }

    /// Gets a transaction by client ID and transaction ID.
    pub fn get_transaction(&self, client: u16, tx: u32) -> Result<StoredTransaction, AccountError> {
        let transaction = self
            .history
            .get(&tx)
            .ok_or(AccountError::TransactionNotFound(format!(
                "Client {} transaction {} not found",
                client, tx
            )))?;
        Ok(transaction.clone())
    }

    /// Checks if the amount is sufficient.
    pub fn is_amount_sufficient(&self, amount: f64, client: u16) -> Result<(), AccountError> {
        if amount > self.available {
            return Err(AccountError::InsufficientFunds(format!(
                "Client {} has insufficient funds: {}",
                client, amount
            )));
        }
        Ok(())
    }
}

impl AccountActions for Account {
    fn new(id: u16) -> Self {
        Self {
            id,
            available: 0.0,
            held: 0.0,
            total: 0.0,
            locked: false,
            history: HashMap::new(),
        }
    }

    /// Deposits an amount into the account.
    fn deposit(&mut self, client: u16, tx: u32, amount: f64) -> Result<(), AccountError> {
        self.is_account_locked(client)?;
        self.is_amount_valid(client, amount)?;

        self.available += amount;
        self.total += amount;
        self.history.insert(
            tx,
            StoredTransaction {
                amount,
                disputed: false,
            },
        );
        Ok(())
    }

    /// Withdraws an amount from the account.
    fn withdrawal(&mut self, client: u16, tx: u32, amount: f64) -> Result<(), AccountError> {
        self.is_account_locked(client)?;
        self.is_amount_valid(client, amount)?;
        self.is_amount_sufficient(amount, client)?;

        self.available -= amount;
        self.total -= amount;
        self.history.insert(
            tx,
            StoredTransaction {
                amount,
                disputed: false,
            },
        );
        Ok(())
    }

    /// Disputs a transaction.
    fn dispute(&mut self, client: u16, tx: u32) -> Result<(), AccountError> {
        self.is_account_locked(client)?;
        let transaction = self.get_transaction(client, tx)?;
        if transaction.disputed {
            return Err(AccountError::InvalidTransactionType(format!(
                "Transaction {} is already disputed",
                tx
            )));
        }
        let amount = transaction.amount;
        self.held += amount;
        self.available -= amount;

        // mark as disputed in history
        self.history.insert(
            tx,
            StoredTransaction {
                amount,
                disputed: true,
            },
        );
        Ok(())
    }

    /// Charges back a transaction.
    fn chargeback(&mut self, client: u16, tx: u32) -> Result<(), AccountError> {
        self.is_account_locked(client)?;
        let transaction = self.get_transaction(client, tx)?;
        if !transaction.disputed {
            return Err(AccountError::InvalidTransactionType(format!(
                "Transaction {} is not under dispute",
                tx
            )));
        }
        let amount = transaction.amount;
        self.held -= amount;
        self.total -= amount;
        self.locked = true;

        // clear disputed flag in history
        self.history.insert(
            tx,
            StoredTransaction {
                amount,
                disputed: false,
            },
        );

        Ok(())
    }

    /// Resolves a transaction.
    fn resolve(&mut self, client: u16, tx: u32) -> Result<(), AccountError> {
        self.is_account_locked(client)?;
        let transaction = self.get_transaction(client, tx)?;
        if !transaction.disputed {
            return Err(AccountError::InvalidTransactionType(format!(
                "Transaction {} is not under dispute",
                tx
            )));
        }
        let amount = transaction.amount;
        self.held -= amount;
        self.available += amount;

        // clear disputed flag in history
        self.history.insert(
            tx,
            StoredTransaction {
                amount,
                disputed: false,
            },
        );

        Ok(())
    }
}

/// Displays the account in CSV format.
impl Display for Account {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{},{},{},{},{}",
            self.id, self.available, self.held, self.total, self.locked
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn new_account(id: u16) -> Account {
        Account::new(id)
    }

    // ── Deposit ──

    #[test]
    fn deposit_increases_available_and_total() {
        let mut acc = new_account(1);
        acc.deposit(1, 1, 100.0).unwrap();
        assert_eq!(acc.to_string(), "1,100,0,100,false");
    }

    #[test]
    fn multiple_deposits_accumulate() {
        let mut acc = new_account(1);
        acc.deposit(1, 1, 50.0).unwrap();
        acc.deposit(1, 2, 30.0).unwrap();
        assert_eq!(acc.to_string(), "1,80,0,80,false");
    }

    #[test]
    fn deposit_with_zero_amount_fails() {
        let mut acc = new_account(1);
        let result = acc.deposit(1, 1, 0.0);
        assert!(result.is_err());
    }

    #[test]
    fn deposit_with_negative_amount_fails() {
        let mut acc = new_account(1);
        let result = acc.deposit(1, 1, -5.0);
        assert!(result.is_err());
    }

    // ── Withdrawal ──

    #[test]
    fn withdrawal_decreases_available_and_total() {
        let mut acc = new_account(1);
        acc.deposit(1, 1, 100.0).unwrap();
        acc.withdrawal(1, 2, 40.0).unwrap();
        assert_eq!(acc.to_string(), "1,60,0,60,false");
    }

    #[test]
    fn withdrawal_with_insufficient_funds_fails() {
        let mut acc = new_account(1);
        acc.deposit(1, 1, 50.0).unwrap();
        let result = acc.withdrawal(1, 2, 100.0);
        assert!(result.is_err());
        // balance should be unchanged
        assert_eq!(acc.to_string(), "1,50,0,50,false");
    }

    #[test]
    fn withdrawal_with_zero_amount_fails() {
        let mut acc = new_account(1);
        acc.deposit(1, 1, 100.0).unwrap();
        let result = acc.withdrawal(1, 2, 0.0);
        assert!(result.is_err());
    }

    // ── Dispute ──

    #[test]
    fn dispute_moves_funds_to_held() {
        let mut acc = new_account(1);
        acc.deposit(1, 1, 100.0).unwrap();
        acc.dispute(1, 1).unwrap();
        assert_eq!(acc.to_string(), "1,0,100,100,false");
    }

    #[test]
    fn dispute_on_nonexistent_tx_fails() {
        let mut acc = new_account(1);
        let result = acc.dispute(1, 999);
        assert!(result.is_err());
    }

    #[test]
    fn dispute_on_already_disputed_tx_fails() {
        let mut acc = new_account(1);
        acc.deposit(1, 1, 100.0).unwrap();
        acc.dispute(1, 1).unwrap();
        let result = acc.dispute(1, 1);
        assert!(result.is_err());
        // balances should be unchanged from after first dispute
        assert_eq!(acc.to_string(), "1,0,100,100,false");
    }

    // ── Resolve ──

    #[test]
    fn resolve_releases_held_funds() {
        let mut acc = new_account(1);
        acc.deposit(1, 1, 100.0).unwrap();
        acc.dispute(1, 1).unwrap();
        acc.resolve(1, 1).unwrap();
        assert_eq!(acc.to_string(), "1,100,0,100,false");
    }

    #[test]
    fn resolve_on_non_disputed_tx_fails() {
        let mut acc = new_account(1);
        acc.deposit(1, 1, 100.0).unwrap();
        let result = acc.resolve(1, 1);
        assert!(result.is_err());
    }

    #[test]
    fn resolve_on_nonexistent_tx_fails() {
        let mut acc = new_account(1);
        let result = acc.resolve(1, 999);
        assert!(result.is_err());
    }

    // ── Chargeback ──

    #[test]
    fn chargeback_decreases_held_and_total_and_locks() {
        let mut acc = new_account(1);
        acc.deposit(1, 1, 100.0).unwrap();
        acc.dispute(1, 1).unwrap();
        acc.chargeback(1, 1).unwrap();
        assert_eq!(acc.to_string(), "1,0,0,0,true");
    }

    #[test]
    fn chargeback_on_non_disputed_tx_fails() {
        let mut acc = new_account(1);
        acc.deposit(1, 1, 100.0).unwrap();
        let result = acc.chargeback(1, 1);
        assert!(result.is_err());
    }

    #[test]
    fn chargeback_on_nonexistent_tx_fails() {
        let mut acc = new_account(1);
        let result = acc.chargeback(1, 999);
        assert!(result.is_err());
    }

    // ── Locked Account ──

    #[test]
    fn locked_account_rejects_deposit() {
        let mut acc = new_account(1);
        acc.deposit(1, 1, 100.0).unwrap();
        acc.dispute(1, 1).unwrap();
        acc.chargeback(1, 1).unwrap();
        let result = acc.deposit(1, 2, 50.0);
        assert!(result.is_err());
    }

    #[test]
    fn locked_account_rejects_withdrawal() {
        let mut acc = new_account(1);
        acc.deposit(1, 1, 100.0).unwrap();
        acc.deposit(1, 2, 50.0).unwrap();
        acc.dispute(1, 1).unwrap();
        acc.chargeback(1, 1).unwrap();
        let result = acc.withdrawal(1, 3, 10.0);
        assert!(result.is_err());
    }

    #[test]
    fn locked_account_rejects_dispute() {
        let mut acc = new_account(1);
        acc.deposit(1, 1, 100.0).unwrap();
        acc.deposit(1, 2, 50.0).unwrap();
        acc.dispute(1, 1).unwrap();
        acc.chargeback(1, 1).unwrap();
        let result = acc.dispute(1, 2);
        assert!(result.is_err());
    }

    // ── Full Lifecycle ──

    #[test]
    fn full_dispute_resolve_cycle() {
        let mut acc = new_account(1);
        acc.deposit(1, 1, 200.0).unwrap();
        acc.withdrawal(1, 2, 50.0).unwrap();
        assert_eq!(acc.to_string(), "1,150,0,150,false");

        // dispute the deposit
        acc.dispute(1, 1).unwrap();
        assert_eq!(acc.to_string(), "1,-50,200,150,false");

        // resolve the dispute
        acc.resolve(1, 1).unwrap();
        assert_eq!(acc.to_string(), "1,150,0,150,false");
    }

    #[test]
    fn full_dispute_chargeback_cycle() {
        let mut acc = new_account(1);
        acc.deposit(1, 1, 200.0).unwrap();
        acc.withdrawal(1, 2, 50.0).unwrap();
        assert_eq!(acc.to_string(), "1,150,0,150,false");

        // dispute the deposit
        acc.dispute(1, 1).unwrap();
        assert_eq!(acc.to_string(), "1,-50,200,150,false");

        // chargeback
        acc.chargeback(1, 1).unwrap();
        assert_eq!(acc.to_string(), "1,-50,0,-50,true");
    }

    // ── Display Format ──

    #[test]
    fn display_format_is_csv() {
        let mut acc = new_account(2);
        acc.deposit(2, 1, 1.5).unwrap();
        assert_eq!(acc.to_string(), "2,1.5,0,1.5,false");
    }
}
