use std::{collections::HashMap, fs::File};

use crate::{AccountActions, EngineError, Transaction};

pub struct KEngine<A: AccountActions> {
    accounts: HashMap<u16, A>,
}

impl<A: AccountActions> KEngine<A> {
    pub fn new() -> Self {
        Self {
            accounts: HashMap::new(),
        }
    }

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

    pub fn print_accounts(&self) {
        println!("client, available, held, total, locked");
        for (_, account) in self.accounts.iter() {
            println!("{}", account);
        }
    }
}
