use std::str::FromStr;

use close_account_native::processor::{CreateUserIx, UserInstruction};
use litesvm::LiteSVM;
use solana_sdk::{
    message::{AccountMeta, Instruction},
    native_token::LAMPORTS_PER_SOL,
    pubkey::Pubkey,
    signature::Keypair,
    signer::Signer,
    transaction::Transaction,
};
use solana_system_interface::program;

#[test]
pub fn test_close_account() {
    let mut svm = LiteSVM::new();

    const PROGRAM_ID: &str = "5ADaPQou3MKP53tRoujp7mapR45E3ofCD9cu6K75V26X";

    let user = Keypair::new();
    svm.airdrop(&user.pubkey(), LAMPORTS_PER_SOL * 2)
        .expect("failed to airdrop");

    let program_id = Pubkey::from_str(PROGRAM_ID).unwrap();
    let program_bytes = include_bytes!("../../../../../target/deploy/close_account_native.so");

    svm.add_program(program_id, program_bytes)
        .expect("failed to load program");

    let (pda, _bump) =
        Pubkey::find_program_address(&[b"user", user.pubkey().as_ref()], &program_id);

    // 1. create account
    let create_ix_data = borsh::to_vec(&UserInstruction::CreateUser(CreateUserIx {
        name: "name".to_string(),
    }))
    .expect("failed to serialize");

    println!("{:?}", create_ix_data);

    let create_ix = Instruction {
        program_id,
        accounts: vec![
            AccountMeta::new(user.pubkey(), true),
            AccountMeta::new(pda, false),
            AccountMeta::new_readonly(program::id(), false),
        ],
        data: create_ix_data,
    };

    let tx = Transaction::new_signed_with_payer(
        &[create_ix],
        Some(&user.pubkey()),
        &[&user],
        svm.latest_blockhash(),
    );

    let result = svm.send_transaction(tx);
    if let Err(e) = &result {
        eprintln!("Transaction failed: {:?}", e);
    }
    let tx_result = result.expect("Transaction should succeed");
    println!("{}", tx_result.pretty_logs());

    // 2. close account ix test
    let close_ix_data = borsh::to_vec(&UserInstruction::CloseUser).expect("failed to serialize");
    let close_ix = Instruction {
        program_id,
        accounts: vec![
            AccountMeta::new(user.pubkey(), true),
            AccountMeta::new(pda, false),
            AccountMeta::new_readonly(program::id(), false),
        ],
        data: close_ix_data,
    };

    let tx = Transaction::new_signed_with_payer(
        &[close_ix],
        Some(&user.pubkey()),
        &[&user],
        svm.latest_blockhash(),
    );

    let result = svm.send_transaction(tx);
    assert!(result.is_ok());

    let logs = result.unwrap().pretty_logs();
    println!("{}", logs);
}
