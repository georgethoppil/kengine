use std::num::{ParseFloatError, ParseIntError};

use thiserror::Error;

#[derive(Error, Debug)]
pub enum EngineError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("CSV error: {0}")]
    Csv(#[from] csv::Error),
    #[error("Invalid transaction: {0}")]
    InvalidTransaction(String),
    #[error("Parse error: {0}")]
    ParseFloatError(#[from] ParseFloatError),
    #[error("Parse error: {0}")]
    ParseIntError(#[from] ParseIntError),
}

#[derive(Error, Debug)]
pub enum AccountError {
    #[error("Account is locked")]
    Locked(String),
    #[error("Insufficient funds")]
    InsufficientFunds(String),
    #[error("Invalid amount")]
    InvalidAmount(String),
    #[error("Transaction not found")]
    TransactionNotFound(String),
    #[error("Invalid transaction type: {0}")]
    InvalidTransactionType(String),
}
