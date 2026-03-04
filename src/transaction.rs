use std::num::{ParseFloatError, ParseIntError};

use csv::StringRecord;

use crate::EngineError;

#[derive(Debug, Clone)]
pub enum Transaction {
    Deposit { client: u16, tx: u32, amount: f64 },
    Withdrawal { client: u16, tx: u32, amount: f64 },
    Chargeback { client: u16, tx: u32 },
    Resolve { client: u16, tx: u32 },
    Dispute { client: u16, tx: u32 },
}

impl TryFrom<StringRecord> for Transaction {
    type Error = EngineError;

    fn try_from(value: StringRecord) -> Result<Self, Self::Error> {
        match &value[0] {
            "deposit" => Ok(Transaction::Deposit {
                client: value[1]
                    .parse()
                    .map_err(|e: ParseIntError| EngineError::ParseIntError(e))?,
                tx: value[2]
                    .parse()
                    .map_err(|e: ParseIntError| EngineError::ParseIntError(e))?,
                amount: value[3]
                    .parse()
                    .map_err(|e: ParseFloatError| EngineError::ParseFloatError(e))?,
            }),
            "withdrawal" => Ok(Transaction::Withdrawal {
                client: value[1]
                    .parse()
                    .map_err(|e: ParseIntError| EngineError::ParseIntError(e))?,
                tx: value[2]
                    .parse()
                    .map_err(|e: ParseIntError| EngineError::ParseIntError(e))?,
                amount: value[3]
                    .parse()
                    .map_err(|e: ParseFloatError| EngineError::ParseFloatError(e))?,
            }),
            "chargeback" => Ok(Transaction::Chargeback {
                client: value[1]
                    .parse()
                    .map_err(|e: ParseIntError| EngineError::ParseIntError(e))?,
                tx: value[2]
                    .parse()
                    .map_err(|e: ParseIntError| EngineError::ParseIntError(e))?,
            }),
            "resolve" => Ok(Transaction::Resolve {
                client: value[1]
                    .parse()
                    .map_err(|e: ParseIntError| EngineError::ParseIntError(e))?,
                tx: value[2]
                    .parse()
                    .map_err(|e: ParseIntError| EngineError::ParseIntError(e))?,
            }),
            "dispute" => Ok(Transaction::Dispute {
                client: value[1]
                    .parse()
                    .map_err(|e: ParseIntError| EngineError::ParseIntError(e))?,
                tx: value[2]
                    .parse()
                    .map_err(|e: ParseIntError| EngineError::ParseIntError(e))?,
            }),
            _ => Err(EngineError::InvalidTransaction(format!(
                "{}",
                value[0].to_string()
            ))),
        }
    }
}
