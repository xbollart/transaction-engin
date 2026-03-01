use std::{env, process};
mod transaction_parser;
mod transaction;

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

}
