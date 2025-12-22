use std::str::FromStr;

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

    const PROGRAM_ID: &str = "WBwxA7BgHKRvVpxcL1G39N4xiKsQPmWScJUkR6eDMLm";

    let user = Keypair::new();
    svm.airdrop(&user.pubkey(), LAMPORTS_PER_SOL * 2)
        .expect("failed to airdrop");

    let program_id = Pubkey::from_str(PROGRAM_ID).unwrap();
    let program_bytes = include_bytes!("../../../../../target/deploy/close_account_pinocchio.so");
    svm.add_program(program_id, program_bytes)
        .expect("faield to add program");

    let (user_state_pda, _bump) =
        Pubkey::find_program_address(&[b"user", user.pubkey().as_ref()], &program_id);

    // 1. create pda ix
    let name = "name".to_string();
    let name_bytes = name.as_bytes();

    let mut create_ix_data = vec![];
    create_ix_data.push(0);
    create_ix_data.extend_from_slice(name_bytes);

    /*
        This would have been the way if we have used the fixed length instead of dynamic

        let mut data = Vec::new();
        data.push(CREATE_DISCRIMINATOR);
        let mut name = [0u8; User::LEN];
        let name_len = b"Jacob".len().min(User::LEN);
        name[..name_len].copy_from_slice(&b"Jacob"[..name_len]);
        data.extend_from_slice(&name);
    */

    let create_ix = Instruction {
        program_id,
        accounts: vec![
            AccountMeta::new(user.pubkey(), true),
            AccountMeta::new(user_state_pda, false),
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
    let close_ix_data = vec![1];
    let close_ix = Instruction {
        program_id,
        accounts: vec![
            AccountMeta::new(user.pubkey(), true),
            AccountMeta::new(user_state_pda, false),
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
