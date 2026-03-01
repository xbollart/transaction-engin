use crate::account::Account;
use crate::transaction::{Transaction, TransactionStatus, TransactionType};
use std::collections::HashMap;
use std::io;

const ROUNDING_FACTOR: f64 = 10000.0;

pub struct TransactionProcessor {
    account_map: HashMap<u16, Account>,
    transaction_map: HashMap<u32, Transaction>,
}

impl TransactionProcessor {
    pub fn new() -> TransactionProcessor {
        TransactionProcessor {
            account_map: HashMap::new(),
            transaction_map: HashMap::new(),
        }
    }

    pub fn process_transactions(&mut self, transactions: Vec<Transaction>) {
        for mut transaction in transactions {
            let account = self.account_map.entry(transaction.client_id).or_default();

            match transaction.transaction_type {
                TransactionType::Deposit => {
                    if Self::validate_deposit(&mut transaction, account) {
                        Self::process_deposit(&mut transaction, account);
                    }
                    self.transaction_map
                        .insert(transaction.transaction_id, transaction);
                }
                TransactionType::Withdrawal => {
                    if Self::validate_withdrawal(&mut transaction, account) {
                        Self::process_withdrawal(&mut transaction, account);
                    }
                    self.transaction_map
                        .insert(transaction.transaction_id, transaction);
                }
                TransactionType::Dispute => {
                    match self.transaction_map.get_mut(&transaction.transaction_id) {
                        None => transaction.status = TransactionStatus::Rejected,
                        Some(related_transaction) => {
                            if Self::validate_dispute(
                                &mut transaction,
                                related_transaction,
                                account,
                            ) {
                                Self::process_dispute(
                                    &mut transaction,
                                    related_transaction,
                                    account,
                                );
                            }
                        }
                    }
                }
                TransactionType::Resolve => {
                    match self.transaction_map.get_mut(&transaction.transaction_id) {
                        None => transaction.status = TransactionStatus::Rejected,
                        Some(related_transaction) => {
                            if Self::validate_resolve(
                                &mut transaction,
                                related_transaction,
                                account,
                            ) {
                                Self::process_resolve(
                                    &mut transaction,
                                    related_transaction,
                                    account,
                                );
                            }
                        }
                    }
                }
                TransactionType::Chargeback => {
                    match self.transaction_map.get_mut(&transaction.transaction_id) {
                        None => transaction.status = TransactionStatus::Rejected,
                        Some(related_transaction) => {
                            if Self::validate_chargeback(
                                &mut transaction,
                                related_transaction,
                                account,
                            ) {
                                Self::process_chargeback(
                                    &mut transaction,
                                    related_transaction,
                                    account,
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    fn validate_deposit(transaction: &mut Transaction, account: &Account) -> bool {
        if account.locked {
            transaction.status = TransactionStatus::Rejected;
            return false;
        }

        if let Some(amount) = transaction.amount
            && amount <= 0.0
        {
            transaction.status = TransactionStatus::Rejected;
            return false;
        }

        true
    }

    fn process_deposit(transaction: &mut Transaction, account: &mut Account) {
        if let Some(amount) = transaction.amount {
            account.available += amount;
            transaction.status = TransactionStatus::Processed;
        }
    }

    fn validate_withdrawal(transaction: &mut Transaction, account: &Account) -> bool {
        if account.locked {
            transaction.status = TransactionStatus::Rejected;
            return false;
        }

        if let Some(amount) = transaction.amount {
            if amount <= 0.0 {
                transaction.status = TransactionStatus::Rejected;
                return false;
            }
            if amount > account.available {
                transaction.status = TransactionStatus::Rejected;
                return false;
            }
        }

        true
    }

    fn process_withdrawal(transaction: &mut Transaction, account: &mut Account) {
        if let Some(amount) = transaction.amount {
            account.available -= amount;
            transaction.status = TransactionStatus::Processed
        }
    }

    fn validate_dispute(
        transaction: &mut Transaction,
        related_transaction: &mut Transaction,
        account: &Account,
    ) -> bool {
        if transaction.client_id != related_transaction.client_id {
            return false;
        }

        if related_transaction.transaction_type != TransactionType::Deposit
            || related_transaction.status != TransactionStatus::Processed
        {
            transaction.status = TransactionStatus::Rejected;
            return false;
        }

        if let Some(amount) = related_transaction.amount
            && account.available < amount
        {
            return false;
        }

        true
    }

    fn process_dispute(
        transaction: &mut Transaction,
        related_transaction: &mut Transaction,
        account: &mut Account,
    ) {
        if let Some(amount) = related_transaction.amount {
            account.available -= amount;
            account.held += amount;
            transaction.status = TransactionStatus::Processed;
            related_transaction.status = TransactionStatus::Disputed;
        }
    }

    fn validate_resolve(
        transaction: &mut Transaction,
        related_transaction: &mut Transaction,
        _account: &Account,
    ) -> bool {
        if transaction.client_id != related_transaction.client_id {
            return false;
        }

        if related_transaction.transaction_type != TransactionType::Deposit
            || related_transaction.status != TransactionStatus::Disputed
        {
            transaction.status = TransactionStatus::Rejected;
            return false;
        }

        true
    }

    fn process_resolve(
        transaction: &mut Transaction,
        related_transaction: &mut Transaction,
        account: &mut Account,
    ) {
        if let Some(amount) = related_transaction.amount {
            account.available += amount;
            account.held -= amount;
            transaction.status = TransactionStatus::Processed;
            related_transaction.status = TransactionStatus::Resolved;
        }
    }

    fn validate_chargeback(
        transaction: &mut Transaction,
        related_transaction: &mut Transaction,
        _account: &Account,
    ) -> bool {
        if transaction.client_id != related_transaction.client_id {
            return false;
        }

        if related_transaction.transaction_type != TransactionType::Deposit
            || related_transaction.status != TransactionStatus::Disputed
        {
            transaction.status = TransactionStatus::Rejected;
            return false;
        }

        true
    }

    fn process_chargeback(
        transaction: &mut Transaction,
        related_transaction: &mut Transaction,
        account: &mut Account,
    ) {
        if let Some(amount) = related_transaction.amount {
            account.held -= amount;
            transaction.status = TransactionStatus::Processed;
            related_transaction.status = TransactionStatus::ChargedBack;
            account.locked = true
        }
    }

    pub fn generate_account_status(self) {
        let mut wtr = csv::Writer::from_writer(io::stdout());
        let _ = wtr.write_record(["client", "available", "held", "total", "locked"]);
        for (client_id, account) in self.account_map {
            let _ = wtr.write_record(&[
                client_id.to_string(),
                format!(
                    "{}",
                    (account.available * ROUNDING_FACTOR).round() / ROUNDING_FACTOR
                ),
                format!(
                    "{}",
                    (account.held * ROUNDING_FACTOR).round() / ROUNDING_FACTOR
                ),
                format!(
                    "{}",
                    ((account.available + account.held) * ROUNDING_FACTOR).round()
                        / ROUNDING_FACTOR
                ),
                account.locked.to_string(),
            ]);
        }
        wtr.flush().unwrap();
    }
}

#[cfg(test)]
mod tests {
    use std::vec;

    use super::*;

    #[test]
    fn if_transaction_amount_is_positive_deposit_should_be_processed() {
        let mut processor = TransactionProcessor::new();
        let client_id = 1;
        let transaction_id: u32 = 1;
        let transaction = Transaction {
            transaction_type: TransactionType::Deposit,
            client_id: client_id,
            transaction_id: 1,
            amount: Some(100.0),
            status: TransactionStatus::Created,
        };
        processor.process_transactions(vec![transaction]);

        let account = processor.account_map.get(&client_id).unwrap();
        assert_eq!(account.available, 100.0);
        let transaction = processor.transaction_map.get(&transaction_id).unwrap();
        assert_eq!(transaction.status, TransactionStatus::Processed);
        assert_eq!(account.locked, false);
    }

    #[test]
    fn if_transaction_amount_is_negative_deposit_should_not_be_processed() {
        let mut processor = TransactionProcessor::new();
        let client_id = 1;
        let transaction = Transaction {
            transaction_type: TransactionType::Deposit,
            client_id: client_id,
            transaction_id: 1,
            amount: Some(-100.0),
            status: TransactionStatus::Created,
        };
        processor.process_transactions(vec![transaction]);

        let account = processor.account_map.get(&client_id).unwrap();
        assert_eq!(account.available, 0.0);
        let transaction = processor.transaction_map.get(&1).unwrap();
        assert_eq!(transaction.status, TransactionStatus::Rejected);
        assert_eq!(account.locked, false);
    }

    #[test]
    fn if_transaction_amount_is_positive_withdrawal_should_be_processed() {
        let mut processor = TransactionProcessor::new();
        let client_id = 1;
        let transaction1 = Transaction {
            transaction_type: TransactionType::Deposit,
            client_id: client_id,
            transaction_id: 1,
            amount: Some(100.0),
            status: TransactionStatus::Created,
        };
        let transaction2 = Transaction {
            transaction_type: TransactionType::Withdrawal,
            client_id: client_id,
            transaction_id: 2,
            amount: Some(50.0),
            status: TransactionStatus::Created,
        };
        processor.process_transactions(vec![transaction1, transaction2]);

        let account = processor.account_map.get(&client_id).unwrap();
        assert_eq!(account.available, 50.0);
        let transaction1 = processor.transaction_map.get(&1).unwrap();
        assert_eq!(transaction1.status, TransactionStatus::Processed);
        let transaction2 = processor.transaction_map.get(&2).unwrap();
        assert_eq!(transaction2.status, TransactionStatus::Processed);
        assert_eq!(account.locked, false);
    }

    #[test]
    fn if_transaction_amount_is_lower_than_available_withdrawal_should_be_rejected() {
        let mut processor = TransactionProcessor::new();
        let client_id = 1;
        let transaction1 = Transaction {
            transaction_type: TransactionType::Withdrawal,
            client_id: client_id,
            transaction_id: 1,
            amount: Some(-100.0),
            status: TransactionStatus::Created,
        };
        processor.process_transactions(vec![transaction1]);

        let account = processor.account_map.get(&client_id).unwrap();
        assert_eq!(account.available, 0.0);
        let transaction1 = processor.transaction_map.get(&1).unwrap();
        assert_eq!(transaction1.status, TransactionStatus::Rejected);
        assert_eq!(account.locked, false);
    }

    #[test]
    fn if_dispute_client_id_and_transaction_client_id_are_different_dispute_should_be_rejected() {
        let mut processor = TransactionProcessor::new();

        let transaction1 = Transaction {
            transaction_type: TransactionType::Deposit,
            client_id: 1,
            transaction_id: 1,
            amount: Some(100.0),
            status: TransactionStatus::Created,
        };
        let transaction2 = Transaction {
            transaction_type: TransactionType::Dispute,
            client_id: 2,
            transaction_id: 1,
            amount: None,
            status: TransactionStatus::Created,
        };
        processor.process_transactions(vec![transaction1, transaction2]);
        let account = processor.account_map.get(&1).unwrap();
        assert_eq!(account.available, 100.0);
        assert_eq!(account.held, 0.0);
        let transaction1 = processor.transaction_map.get(&1).unwrap();
        assert_eq!(transaction1.status, TransactionStatus::Processed);
        assert_eq!(account.locked, false);
    }

    #[test]
    fn if_dispute_is_not_on_deposit_dispute_should_be_rejected() {
        let mut processor = TransactionProcessor::new();

        let transaction1 = Transaction {
            transaction_type: TransactionType::Deposit,
            client_id: 1,
            transaction_id: 1,
            amount: Some(100.0),
            status: TransactionStatus::Created,
        };
        let transaction2 = Transaction {
            transaction_type: TransactionType::Withdrawal,
            client_id: 1,
            transaction_id: 2,
            amount: Some(50.0),
            status: TransactionStatus::Created,
        };
        let transaction3 = Transaction {
            transaction_type: TransactionType::Dispute,
            client_id: 1,
            transaction_id: 2,
            amount: None,
            status: TransactionStatus::Created,
        };
        processor.process_transactions(vec![transaction1, transaction2, transaction3]);
        let account = processor.account_map.get(&1).unwrap();
        assert_eq!(account.available, 50.0);
        assert_eq!(account.held, 0.0);
        let transaction1 = processor.transaction_map.get(&1).unwrap();
        assert_eq!(transaction1.status, TransactionStatus::Processed);
        let transaction2 = processor.transaction_map.get(&2).unwrap();
        assert_eq!(transaction2.status, TransactionStatus::Processed);
        assert_eq!(account.locked, false);
    }

    #[test]
    fn if_dispute_is_not_on_processed_transaction_dispute_should_be_rejected() {
        let mut processor = TransactionProcessor::new();

        let transaction1 = Transaction {
            transaction_type: TransactionType::Deposit,
            client_id: 1,
            transaction_id: 1,
            amount: Some(-100.0),
            status: TransactionStatus::Created,
        };
        let transaction3 = Transaction {
            transaction_type: TransactionType::Dispute,
            client_id: 1,
            transaction_id: 1,
            amount: None,
            status: TransactionStatus::Created,
        };
        processor.process_transactions(vec![transaction1, transaction3]);
        let account = processor.account_map.get(&1).unwrap();
        assert_eq!(account.available, 0.0);
        assert_eq!(account.held, 0.0);
        let transaction1 = processor.transaction_map.get(&1).unwrap();
        assert_eq!(transaction1.status, TransactionStatus::Rejected);
        assert_eq!(account.locked, false);
    }

    #[test]
    fn if_disputed_amount_is_not_available_dispute_should_be_rejected() {
        let mut processor = TransactionProcessor::new();

        let transaction1 = Transaction {
            transaction_type: TransactionType::Deposit,
            client_id: 1,
            transaction_id: 1,
            amount: Some(100.0),
            status: TransactionStatus::Created,
        };
        let transaction2 = Transaction {
            transaction_type: TransactionType::Withdrawal,
            client_id: 1,
            transaction_id: 2,
            amount: Some(50.0),
            status: TransactionStatus::Created,
        };
        let transaction3 = Transaction {
            transaction_type: TransactionType::Dispute,
            client_id: 1,
            transaction_id: 1,
            amount: None,
            status: TransactionStatus::Created,
        };
        processor.process_transactions(vec![transaction1, transaction2, transaction3]);
        let account = processor.account_map.get(&1).unwrap();
        assert_eq!(account.available, 50.0);
        assert_eq!(account.held, 0.0);
        let transaction1 = processor.transaction_map.get(&1).unwrap();
        assert_eq!(transaction1.status, TransactionStatus::Processed);
        let transaction2 = processor.transaction_map.get(&2).unwrap();
        assert_eq!(transaction2.status, TransactionStatus::Processed);
        assert_eq!(account.locked, false);
    }

    #[test]
    fn if_dispute_is_valid_dispute_should_be_processed() {
        let mut processor = TransactionProcessor::new();

        let transaction1 = Transaction {
            transaction_type: TransactionType::Deposit,
            client_id: 1,
            transaction_id: 1,
            amount: Some(100.0),
            status: TransactionStatus::Created,
        };
        let transaction3 = Transaction {
            transaction_type: TransactionType::Dispute,
            client_id: 1,
            transaction_id: 1,
            amount: None,
            status: TransactionStatus::Created,
        };
        processor.process_transactions(vec![transaction1, transaction3]);
        let account = processor.account_map.get(&1).unwrap();
        assert_eq!(account.available, 0.0);
        assert_eq!(account.held, 100.0);
        let transaction1 = processor.transaction_map.get(&1).unwrap();
        assert_eq!(transaction1.status, TransactionStatus::Disputed);
        assert_eq!(account.locked, false);
    }

    #[test]
    fn if_resolve_client_id_and_transaction_client_id_are_different_resolve_should_be_rejected() {
        let mut processor = TransactionProcessor::new();

        let transaction1 = Transaction {
            transaction_type: TransactionType::Deposit,
            client_id: 1,
            transaction_id: 1,
            amount: Some(100.0),
            status: TransactionStatus::Created,
        };
        let transaction2 = Transaction {
            transaction_type: TransactionType::Dispute,
            client_id: 1,
            transaction_id: 1,
            amount: None,
            status: TransactionStatus::Created,
        };
        let transaction3 = Transaction {
            transaction_type: TransactionType::Resolve,
            client_id: 2,
            transaction_id: 1,
            amount: None,
            status: TransactionStatus::Created,
        };
        processor.process_transactions(vec![transaction1, transaction2, transaction3]);
        let account = processor.account_map.get(&1).unwrap();
        assert_eq!(account.available, 0.0);
        assert_eq!(account.held, 100.0);
        let transaction1 = processor.transaction_map.get(&1).unwrap();
        assert_eq!(transaction1.status, TransactionStatus::Disputed);
        assert_eq!(account.locked, false);
    }

    #[test]
    fn if_resolve_related_transaction_status_is_not_disputed_resolve_should_be_rejected() {
        let mut processor = TransactionProcessor::new();

        let transaction1 = Transaction {
            transaction_type: TransactionType::Deposit,
            client_id: 1,
            transaction_id: 1,
            amount: Some(100.0),
            status: TransactionStatus::Created,
        };

        let transaction3 = Transaction {
            transaction_type: TransactionType::Resolve,
            client_id: 1,
            transaction_id: 1,
            amount: None,
            status: TransactionStatus::Created,
        };
        processor.process_transactions(vec![transaction1, transaction3]);
        let account = processor.account_map.get(&1).unwrap();
        assert_eq!(account.available, 100.0);
        assert_eq!(account.held, 0.0);
        let transaction1 = processor.transaction_map.get(&1).unwrap();
        assert_eq!(transaction1.status, TransactionStatus::Processed);
        assert_eq!(account.locked, false);
    }

    #[test]
    fn if_resolve_is_valid_resolve_should_be_processed() {
        let mut processor = TransactionProcessor::new();

        let transaction1 = Transaction {
            transaction_type: TransactionType::Deposit,
            client_id: 1,
            transaction_id: 1,
            amount: Some(100.0),
            status: TransactionStatus::Created,
        };
        let transaction2 = Transaction {
            transaction_type: TransactionType::Dispute,
            client_id: 1,
            transaction_id: 1,
            amount: None,
            status: TransactionStatus::Created,
        };
        let transaction3 = Transaction {
            transaction_type: TransactionType::Resolve,
            client_id: 1,
            transaction_id: 1,
            amount: None,
            status: TransactionStatus::Created,
        };
        processor.process_transactions(vec![transaction1, transaction2, transaction3]);
        let account = processor.account_map.get(&1).unwrap();
        assert_eq!(account.available, 100.0);
        assert_eq!(account.held, 0.0);
        let transaction1 = processor.transaction_map.get(&1).unwrap();
        assert_eq!(transaction1.status, TransactionStatus::Resolved);
        assert_eq!(account.locked, false);
    }

    #[test]
    fn if_chargeback_client_id_and_transaction_client_id_are_different_chargeback_should_be_rejected()
     {
        let mut processor = TransactionProcessor::new();

        let transaction1 = Transaction {
            transaction_type: TransactionType::Deposit,
            client_id: 1,
            transaction_id: 1,
            amount: Some(100.0),
            status: TransactionStatus::Created,
        };
        let transaction2 = Transaction {
            transaction_type: TransactionType::Dispute,
            client_id: 1,
            transaction_id: 1,
            amount: None,
            status: TransactionStatus::Created,
        };
        let transaction3 = Transaction {
            transaction_type: TransactionType::Chargeback,
            client_id: 2,
            transaction_id: 1,
            amount: None,
            status: TransactionStatus::Created,
        };
        processor.process_transactions(vec![transaction1, transaction2, transaction3]);
        let account = processor.account_map.get(&1).unwrap();
        assert_eq!(account.available, 0.0);
        assert_eq!(account.held, 100.0);
        let transaction1 = processor.transaction_map.get(&1).unwrap();
        assert_eq!(transaction1.status, TransactionStatus::Disputed);
        assert_eq!(account.locked, false);
    }

    #[test]
    fn if_chargeback_related_transaction_status_is_not_disputed_chargeback_should_be_rejected() {
        let mut processor = TransactionProcessor::new();

        let transaction1 = Transaction {
            transaction_type: TransactionType::Deposit,
            client_id: 1,
            transaction_id: 1,
            amount: Some(100.0),
            status: TransactionStatus::Created,
        };

        let transaction3 = Transaction {
            transaction_type: TransactionType::Chargeback,
            client_id: 1,
            transaction_id: 1,
            amount: None,
            status: TransactionStatus::Created,
        };
        processor.process_transactions(vec![transaction1, transaction3]);
        let account = processor.account_map.get(&1).unwrap();
        assert_eq!(account.available, 100.0);
        assert_eq!(account.held, 0.0);
        let transaction1 = processor.transaction_map.get(&1).unwrap();
        assert_eq!(transaction1.status, TransactionStatus::Processed);
        assert_eq!(account.locked, false);
    }

    #[test]
    fn if_chargeback_is_valid_chargeback_should_be_processed() {
        let mut processor = TransactionProcessor::new();

        let transaction1 = Transaction {
            transaction_type: TransactionType::Deposit,
            client_id: 1,
            transaction_id: 1,
            amount: Some(100.0),
            status: TransactionStatus::Created,
        };
        let transaction2 = Transaction {
            transaction_type: TransactionType::Dispute,
            client_id: 1,
            transaction_id: 1,
            amount: None,
            status: TransactionStatus::Created,
        };
        let transaction3 = Transaction {
            transaction_type: TransactionType::Chargeback,
            client_id: 1,
            transaction_id: 1,
            amount: None,
            status: TransactionStatus::Created,
        };
        processor.process_transactions(vec![transaction1, transaction2, transaction3]);
        let account = processor.account_map.get(&1).unwrap();
        assert_eq!(account.available, 0.0);
        assert_eq!(account.held, 0.0);
        let transaction1 = processor.transaction_map.get(&1).unwrap();
        assert_eq!(transaction1.status, TransactionStatus::ChargedBack);
        assert_eq!(account.locked, true);
    }

    #[test]
    fn if_account_is_locked_deposit_should_be_rejected() {
        let mut processor = TransactionProcessor::new();

        let transaction1 = Transaction {
            transaction_type: TransactionType::Deposit,
            client_id: 1,
            transaction_id: 1,
            amount: Some(100.0),
            status: TransactionStatus::Created,
        };
        let transaction2 = Transaction {
            transaction_type: TransactionType::Dispute,
            client_id: 1,
            transaction_id: 1,
            amount: None,
            status: TransactionStatus::Created,
        };
        let transaction3 = Transaction {
            transaction_type: TransactionType::Chargeback,
            client_id: 1,
            transaction_id: 1,
            amount: None,
            status: TransactionStatus::Created,
        };
        let transaction4 = Transaction {
            transaction_type: TransactionType::Deposit,
            client_id: 1,
            transaction_id: 2,
            amount: Some(100.0),
            status: TransactionStatus::Created,
        };
        processor.process_transactions(vec![transaction1, transaction2, transaction3]);
        {
            let account = processor.account_map.get(&1).unwrap();
            assert_eq!(account.available, 0.0);
            assert_eq!(account.held, 0.0);
            let transaction1 = processor.transaction_map.get(&1).unwrap();
            assert_eq!(transaction1.status, TransactionStatus::ChargedBack);
            assert_eq!(account.locked, true);
        }
        processor.process_transactions(vec![transaction4]);
        let account = processor.account_map.get(&1).unwrap();
        let transaction2 = processor.transaction_map.get(&2).unwrap();
        assert_eq!(account.available, 0.0);
        assert_eq!(account.held, 0.0);
        assert_eq!(transaction2.status, TransactionStatus::Rejected);
        assert_eq!(account.locked, true);
    }

    #[test]
    fn if_account_is_locked_withdrawal_should_be_rejected() {
        let mut processor = TransactionProcessor::new();

        let transaction0 = Transaction {
            transaction_type: TransactionType::Deposit,
            client_id: 1,
            transaction_id: 0,
            amount: Some(100.0),
            status: TransactionStatus::Created,
        };

        let transaction1 = Transaction {
            transaction_type: TransactionType::Deposit,
            client_id: 1,
            transaction_id: 1,
            amount: Some(100.0),
            status: TransactionStatus::Created,
        };
        let transaction2 = Transaction {
            transaction_type: TransactionType::Dispute,
            client_id: 1,
            transaction_id: 1,
            amount: None,
            status: TransactionStatus::Created,
        };
        let transaction3 = Transaction {
            transaction_type: TransactionType::Chargeback,
            client_id: 1,
            transaction_id: 1,
            amount: None,
            status: TransactionStatus::Created,
        };
        let transaction4 = Transaction {
            transaction_type: TransactionType::Withdrawal,
            client_id: 1,
            transaction_id: 2,
            amount: Some(100.0),
            status: TransactionStatus::Created,
        };
        processor.process_transactions(vec![
            transaction0,
            transaction1,
            transaction2,
            transaction3,
        ]);
        {
            let account = processor.account_map.get(&1).unwrap();
            assert_eq!(account.available, 100.0);
            assert_eq!(account.held, 0.0);
            let transaction1 = processor.transaction_map.get(&1).unwrap();
            assert_eq!(transaction1.status, TransactionStatus::ChargedBack);
            assert_eq!(account.locked, true);
        }
        processor.process_transactions(vec![transaction4]);
        let account = processor.account_map.get(&1).unwrap();
        let transaction2 = processor.transaction_map.get(&2).unwrap();
        assert_eq!(account.available, 100.0);
        assert_eq!(account.held, 0.0);
        assert_eq!(transaction2.status, TransactionStatus::Rejected);
        assert_eq!(account.locked, true);
    }
}
