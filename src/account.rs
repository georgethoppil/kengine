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
struct StoredTransaction {
    amount: f64,
    disputed: bool,
}

pub struct Account {
    id: u16,

    available: f64,
    held: f64,
    total: f64,
    locked: bool,

    history: HashMap<u32, StoredTransaction>,
}

impl Account {
    pub fn is_account_locked(&self, client: u16) -> Result<(), AccountError> {
        if self.locked {
            return Err(AccountError::Locked(format!(
                "Account {} is locked",
                client
            )));
        }
        Ok(())
    }

    pub fn is_amount_valid(&self, client: u16, amount: f64) -> Result<(), AccountError> {
        if amount <= 0.0 {
            return Err(AccountError::InvalidAmount(format!(
                "Client {} has invalid amount: {}",
                client, amount
            )));
        }
        Ok(())
    }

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

impl Display for Account {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{},{},{},{},{}",
            self.id, self.available, self.held, self.total, self.locked
        )
    }
}
