use std::str::FromStr;

use litesvm::LiteSVM;
use solana_sdk::{
    message::{Instruction, Message},
    pubkey::Pubkey,
    signature::{Keypair, Signer},
    transaction::Transaction,
};
use solana_system_interface::instruction::transfer;

#[test]
fn create_account() {
    // Create the test environment
    let mut svm = LiteSVM::new();

    // Create a test account
    let user = Keypair::new();

    // Fund the account with SOL
    svm.airdrop(&user.pubkey(), 1_000_000_000).unwrap();

    // Check the balance
    let balance = svm.get_balance(&user.pubkey()).unwrap();
    assert_eq!(balance, 1_000_000_000);

    println!("Account funded with {} SOL", balance as f64 / 1e9);
}

#[test]
fn transfer_sol() {
    let mut svm = LiteSVM::new();

    let alice = Keypair::new();
    let bob = Keypair::new();

    svm.airdrop(&alice.pubkey(), 2_000_000_000).unwrap();

    let transfer_ix = transfer(&alice.pubkey(), &bob.pubkey(), 1_000_000_000);

    let transfer_tx = Transaction::new_signed_with_payer(
        &[transfer_ix],
        Some(&alice.pubkey()),
        &[&alice],
        svm.latest_blockhash(),
    );

    svm.send_transaction(transfer_tx).unwrap();

    assert!(svm.get_balance(&alice.pubkey()).unwrap() < 1_000_000_000);
    assert_eq!(svm.get_balance(&bob.pubkey()).unwrap(), 1_000_000_000);

    println!("Transfer successfull");
}

#[test]
fn hello_solana_test() {
    let mut litesvm = LiteSVM::new();
    const PROGRAM_ID: &str = "FvfkL5kUJyi53qbVb6TYs7ZHDMnYAKzLFzsEKsRVXjFQ";
    const HELLO_IX_DISCRIMINATOR: [u8; 8] = [93, 110, 125, 136, 37, 184, 11, 12];

    let alice = Keypair::new();

    litesvm.airdrop(&alice.pubkey(), 1_000_000_000).unwrap();

    let program_id = Pubkey::from_str(PROGRAM_ID).expect("invalid program id");
    let program_bytes = include_bytes!("../../../target/deploy/anchor.so");

    litesvm
        .add_program(program_id, program_bytes)
        .expect("failed to add program");

    let ix = Instruction {
        program_id: program_id,
        accounts: vec![],
        data: HELLO_IX_DISCRIMINATOR.to_vec(),
    };

    let message = Message::new(&[ix], Some(&alice.pubkey()));

    let tx = Transaction::new(&[&alice], message, litesvm.latest_blockhash());

    let tx_result = litesvm
        .send_transaction(tx)
        .expect("Error in sending transaction");

    let logs = tx_result.clone().logs;
    println!("{}", tx_result.pretty_logs());
    assert_eq!(
        logs[2],
        "Program log: Hello from solana program: FvfkL5kUJyi53qbVb6TYs7ZHDMnYAKzLFzsEKsRVXjFQ"
    )
}
