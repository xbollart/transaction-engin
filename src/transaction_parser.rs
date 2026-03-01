use crate::transaction::{Transaction, TransactionStatus, TransactionType};
use csv::ReaderBuilder;
use std::{error::Error, fs::File, io::BufReader};

pub fn parse_transaction_file(file_path: &String) -> Result<Vec<Transaction>, Box<dyn Error>> {
    let file = File::open(file_path)?;
    let buf = BufReader::new(file);
    let mut rdr = ReaderBuilder::new().flexible(true).from_reader(buf);
    let mut transactions: Vec<Transaction> = vec![];

    for result in rdr.records() {
        let record = result?; // each line may have 3 or 4 fields now
        let type_col = record.get(0).ok_or("missing type column")?.trim();
        let client_col = record.get(1).ok_or("missing client column")?.trim();
        let tx_col = record.get(2).ok_or("missing tx column")?.trim();

        let transaction_type = match type_col.to_lowercase().as_str() {
            "deposit" => TransactionType::Deposit,
            "withdrawal" => TransactionType::Withdrawal,
            "dispute" => TransactionType::Dispute,
            "resolve" => TransactionType::Resolve,
            "chargeback" => TransactionType::Chargeback,
            other => return Err(format!("unknown transaction type: {}", other).into()),
        };

        let client_id: u16 = client_col.parse()?;
        let transaction_id: u32 = tx_col.parse()?;

        let amount: Option<f64> = match transaction_type {
            TransactionType::Deposit | TransactionType::Withdrawal => {
                let amount_col = record
                    .get(3)
                    .ok_or("missing amount for deposit/withdrawal")?
                    .trim();
                Some(amount_col.parse()?)
            }
            TransactionType::Dispute | TransactionType::Resolve | TransactionType::Chargeback => {
                None
            }
        };

        let transaction = Transaction {
            transaction_type,
            client_id,
            transaction_id,
            amount,
            status: TransactionStatus::Created,
        };

        transactions.push(transaction);
    }

    Ok(transactions)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_file_with_missing_amount_should_return_valid_transactions() {
        let file_path = "test_files/missing_amount.csv".to_string();
        let transactions =
            parse_transaction_file(&file_path).expect("Failed to parse transactions");

        assert_eq!(transactions.len(), 3);
        assert_eq!(transactions[0].transaction_type, TransactionType::Deposit);
        assert_eq!(transactions[1].transaction_type, TransactionType::Dispute);
        assert_eq!(transactions[1].amount, None);
        assert_eq!(
            transactions[2].transaction_type,
            TransactionType::Withdrawal
        );
    }

    #[test]
    fn parse_file_with_spaces_should_return_valid_transactions() {
        let file_path = "test_files/spaces.csv".to_string();
        let transactions =
            parse_transaction_file(&file_path).expect("Failed to parse transactions");
        assert_eq!(transactions.len(), 1);
        assert_eq!(transactions[0].transaction_type, TransactionType::Deposit);
        assert_eq!(transactions[0].amount, Some(1.0));
        assert_eq!(transactions[0].client_id, 1);
        assert_eq!(transactions[0].transaction_id, 1);
    }

    #[test]
    fn invalid_transaction_type_should_return_error() {
        let file_path = "test_files/invalid.csv".to_string();
        let result = parse_transaction_file(&file_path);
        assert!(
            result.is_err(),
            "Expected error for invalid transaction type, got Ok: {:?}",
            result
        );
    }
}
