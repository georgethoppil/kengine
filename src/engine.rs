use std::{collections::HashMap, fs::File};

use crate::{AccountActions, EngineError, Transaction};

/// The main engine that processes transactions and manages accounts.
pub struct KEngine<A: AccountActions> {
    accounts: HashMap<u16, A>,
}

impl<A: AccountActions> KEngine<A> {
    pub fn new() -> Self {
        Self {
            accounts: HashMap::new(),
        }
    }

    /// Processes a CSV file containing transactions and updates the accounts.
    pub fn process_csv(&mut self, file_path: &str) -> Result<(), EngineError> {
        let file = File::open(file_path)?;
        let mut reader = csv::ReaderBuilder::new()
            .trim(csv::Trim::All)
            .from_reader(file);
        for result in reader.records() {
            let record = result?;
            let transaction = match Transaction::try_from(record) {
                Ok(transaction) => transaction,
                Err(e) => {
                    eprintln!("{}", e);
                    continue;
                }
            };
            match transaction {
                Transaction::Deposit { client, tx, amount } => {
                    if let Err(e) = self
                        .accounts
                        .entry(client)
                        .or_insert(A::new(client))
                        .deposit(client, tx, amount)
                    {
                        eprintln!("Error processing deposit: {}", e);
                    }
                }
                Transaction::Withdrawal { client, tx, amount } => {
                    if let Err(e) = self
                        .accounts
                        .entry(client)
                        .or_insert(A::new(client))
                        .withdrawal(client, tx, amount)
                    {
                        eprintln!("Error processing withdrawal: {}", e);
                    }
                }
                Transaction::Chargeback { client, tx } => {
                    if let Err(e) = self
                        .accounts
                        .entry(client)
                        .or_insert(A::new(client))
                        .chargeback(client, tx)
                    {
                        eprintln!("Error processing chargeback: {}", e);
                    }
                }
                Transaction::Resolve { client, tx } => {
                    if let Err(e) = self
                        .accounts
                        .entry(client)
                        .or_insert(A::new(client))
                        .resolve(client, tx)
                    {
                        eprintln!("Error processing resolve: {}", e);
                    }
                }
                Transaction::Dispute { client, tx } => {
                    if let Err(e) = self
                        .accounts
                        .entry(client)
                        .or_insert(A::new(client))
                        .dispute(client, tx)
                    {
                        eprintln!("Error processing dispute: {}", e);
                    }
                }
            }
        }
        Ok(())
    }

    /// Gets an account by client ID.
    pub fn get_account(&self, client: u16) -> Option<&A> {
        self.accounts.get(&client)
    }

    /// Prints the accounts to the console in CSV format.
    pub fn print_accounts(&self) {
        println!("client, available, held, total, locked");
        for (_, account) in self.accounts.iter() {
            println!("{}", account);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Account;

    fn engine_from_csv(path: &str) -> KEngine<Account> {
        let mut engine = KEngine::<Account>::new();
        engine.process_csv(path).unwrap();
        engine
    }

    #[test]
    fn basic_deposits_and_withdrawals() {
        let engine = engine_from_csv("tests/fixtures/basic.csv");

        // Client 1: deposited 1.0 + 2.0 = 3.0, withdrew 1.5 → available 1.5
        let acc1 = engine.get_account(1).unwrap();
        assert_eq!(acc1.to_string(), "1,1.5,0,1.5,false");

        // Client 2: deposited 2.0, withdrawal of 3.0 fails (insufficient) → available 2.0
        let acc2 = engine.get_account(2).unwrap();
        assert_eq!(acc2.to_string(), "2,2,0,2,false");
    }

    #[test]
    fn dispute_then_resolve_restores_balances() {
        let engine = engine_from_csv("tests/fixtures/dispute_resolve.csv");

        // Deposited 100 + 50, disputed tx 1 (100), then resolved
        // Final: available=150, held=0, total=150
        let acc = engine.get_account(1).unwrap();
        assert_eq!(acc.to_string(), "1,150,0,150,false");
    }

    #[test]
    fn dispute_then_chargeback_locks_account() {
        let engine = engine_from_csv("tests/fixtures/dispute_chargeback.csv");

        // Deposited 100 + 50, disputed tx 1 (100), then chargeback
        // Final: available=50, held=0, total=50, locked=true
        let acc = engine.get_account(1).unwrap();
        assert_eq!(acc.to_string(), "1,50,0,50,true");
    }

    #[test]
    fn locked_account_ignores_further_deposits() {
        let engine = engine_from_csv("tests/fixtures/locked_after_chargeback.csv");

        // Deposited 100, dispute + chargeback → locked
        // Second deposit of 50 should be ignored
        let acc = engine.get_account(1).unwrap();
        assert_eq!(acc.to_string(), "1,0,0,0,true");
    }

    #[test]
    fn multiple_clients_independent() {
        let engine = engine_from_csv("tests/fixtures/multiple_clients.csv");

        let acc1 = engine.get_account(1).unwrap();
        assert_eq!(acc1.to_string(), "1,10,0,10,false");

        let acc2 = engine.get_account(2).unwrap();
        assert_eq!(acc2.to_string(), "2,15,0,15,false");

        // Client 3: deposited 30, disputed, then resolved → back to normal
        let acc3 = engine.get_account(3).unwrap();
        assert_eq!(acc3.to_string(), "3,30,0,30,false");
    }

    #[test]
    fn ignores_invalid_dispute_resolve_chargeback() {
        let engine = engine_from_csv("tests/fixtures/ignore_bad_rows.csv");

        // Deposited 100, dispute/resolve/chargeback on nonexistent tx 999 are ignored
        // Withdrawal of 200 fails (insufficient funds)
        // Final: available=100, held=0, total=100
        let acc = engine.get_account(1).unwrap();
        assert_eq!(acc.to_string(), "1,100,0,100,false");
    }

    #[test]
    fn nonexistent_file_returns_error() {
        let mut engine = KEngine::<Account>::new();
        let result = engine.process_csv("nonexistent.csv");
        assert!(result.is_err());
    }

    #[test]
    fn nonexistent_account_returns_none() {
        let engine = KEngine::<Account>::new();
        assert!(engine.get_account(999).is_none());
    }
}
