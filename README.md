# Transaction Engine


## How to Run

```bash
# Build
cargo build

# Run
cargo run -- transactions.csv > accounts.csv


# Run with detailed logs locally
RUST_LOG=debug cargo run -- test_files/transactions.csv > accounts.csv

# Run tests
cargo test
```

---

## Assumptions

- Dispute, resolve and chargeback were only applied to deposits. In real life, withdrawals should probably be handled too.
- Withdrawals and deposits are blocked once the account becomes locked. A unit test is covering this case.

---

## Error Handling

---

## Remarks

- I believe I handled all the different use cases with unit tests covering their usage.
- I encapsulated the accounts inside the transaction processor so accounts cannot be edited outside of it.
- To handle large files I'm using a `BufReader`: this structure loads the file by chunks and processes them one after the other to avoid memory overflow.
- I'm using `HashMap` to access accounts and transactions in constant time.
