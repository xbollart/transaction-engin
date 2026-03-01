use std::{env, process};

fn main() {
    env_logger::init();

    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        log::error!("specify the path to the transactions.csv file");
        process::exit(1);
    }

}
