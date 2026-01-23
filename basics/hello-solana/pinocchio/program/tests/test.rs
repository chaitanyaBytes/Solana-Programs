use std::{str::FromStr, vec};

use litesvm::LiteSVM;
use solana_sdk::{
    message::{Instruction, Message},
    pubkey::Pubkey,
    signature::Keypair,
    signer::Signer,
    transaction::Transaction,
};
#[test]
pub fn test_hello_solana() {
    let mut svm = LiteSVM::new();

    const PROGRAM_ID: &str = "DYRYwyiP5NGmvu43qzykmFvvRn9eVzNRMKZViWugdgN9";

    let payer = Keypair::new();
    svm.airdrop(&payer.pubkey(), 1_000_000_000).unwrap();

    let program_id = Pubkey::from_str(PROGRAM_ID).unwrap();
    let program_bytes = include_bytes!("../../../../../target/deploy/hello_solana_pinocchio.so");
    svm.add_program(&program_id, program_bytes)
        .expect("Error in loading program");

    let ix = Instruction {
        program_id: program_id,
        accounts: vec![],
        data: vec![],
    };

    let message = Message::new(&[ix], Some(&payer.pubkey()));
    let tx = Transaction::new(&[&payer], message, svm.latest_blockhash());

    let tx_result = svm
        .send_transaction(tx)
        .expect("Error in sending transaction");

    println!("{}", tx_result.pretty_logs());
}
