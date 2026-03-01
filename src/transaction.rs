#[derive(Debug)]
pub struct Transaction {
    pub transaction_type: TransactionType,
    pub client_id: u16,
    pub transaction_id: u32,
    pub amount: Option<f64>,
    pub status: TransactionStatus,
}

#[derive(Debug, PartialEq)]
pub enum TransactionType {
    Deposit,
    Withdrawal,
    Dispute,
    Resolve,
    Chargeback,
}

#[derive(Debug, PartialEq)]
pub enum TransactionStatus {
    Created,
    Rejected,
    Processed,
    Disputed,
    Resolved,
    ChargedBack,
}
