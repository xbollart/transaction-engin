use std::{env, process};
mod account;
mod transaction;
mod transaction_parser;
mod transaction_processor;
use transaction_processor::TransactionProcessor;

fn main() {
    env_logger::init();

    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        log::error!("specify the path to the transactions.csv file");
        process::exit(1);
    }

    let transactions = match transaction_parser::parse_transaction_file(&args[1]) {
        Ok(transactions) => transactions,
        Err(err) => {
            log::error!("error parsing transactions: {}", err);
            process::exit(1);
        }
    };

    let mut processor = TransactionProcessor::new();

    log::info!("processing {} transactions", transactions.len());
    processor.process_transactions(transactions);
    processor.generate_account_status();
    log::info!("output written to stdout");
}
