# KEngine — Toy Payments Engine

A simple transaction processing engine that reads a CSV of transactions, updates client accounts, handles disputes/resolutions/chargebacks, and outputs final account states.

## Usage

```bash
cargo build
cargo run -- transactions.csv > accounts.csv
```

## Input

CSV with columns: `type`, `client`, `tx`, `amount`

Supported transaction types: `deposit`, `withdrawal`, `dispute`, `resolve`, `chargeback`

## Output

CSV with columns: `client`, `available`, `held`, `total`, `locked`

## Design

- **`KEngine<A: AccountActions>`** — Generic engine that can operate on any account type implementing the `AccountActions` trait. Parses CSV records and dispatches to the appropriate account.
- **`Account`** — Concrete implementation of `AccountActions`. Stores balances and transaction history. Uses an internal `StoredTransaction` struct to track amounts and dispute state.
- **`Transaction`** — Input-only enum representing the five transaction types parsed from CSV rows.

### Key Decisions

- **Streaming**: CSV records are processed one at a time via an iterator, not loaded into memory.
- **Dispute state**: Tracked via a `disputed` flag on stored transactions, separate from the input `Transaction` type. The original transaction amount is always preserved.
- **Error handling**: Infrastructure errors (file I/O, corrupt CSV) are fatal. Business logic errors (insufficient funds, invalid disputes) are logged to stderr and skipped.
- **Precision**: Using `f64` for amounts. For a production system, a fixed-point decimal type would be preferred to avoid floating-point rounding.

## Tests

```bash
cargo test
```


