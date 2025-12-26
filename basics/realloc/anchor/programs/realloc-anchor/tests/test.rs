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
pub fn test_alloc_and_realloc() {
    let mut svm = LiteSVM::new();

    let payer = Keypair::new();
    let message_account = Keypair::new();

    svm.airdrop(&payer.pubkey(), LAMPORTS_PER_SOL * 2)
        .expect("failed to airdrop");

    let program_id = Pubkey::from_str("7KZ6qxtpDLmdj2mnwYhDKXJ2RZ9h3UBC2tAK6WUuj5Fa").unwrap();
    let program_bytes = include_bytes!("../../../target/deploy/anchor.so");

    svm.add_program(program_id, program_bytes)
        .expect("failed to load progrm");

    const INITIALISE_IX_DISC: [u8; 8] = [162, 198, 118, 235, 215, 247, 25, 118];
    const UPDATE_IX_DISC: [u8; 8] = [23, 135, 34, 211, 96, 120, 107, 9];

    // 1.  initialise message account
    let message = "Hi there";
    let message_bytes = message.as_bytes();

    let mut initialise_ix_data = vec![];
    initialise_ix_data.extend_from_slice(&INITIALISE_IX_DISC);
    initialise_ix_data.extend_from_slice(&(message_bytes.len() as u32).to_le_bytes());
    initialise_ix_data.extend_from_slice(&message_bytes);

    let account_space = 8 + 4 + message_bytes.len();

    let ix = Instruction {
        program_id,
        accounts: vec![
            AccountMeta::new(payer.pubkey(), true),
            AccountMeta::new(message_account.pubkey(), true),
            AccountMeta::new_readonly(program::id(), false),
        ],
        data: initialise_ix_data,
    };

    let tx = Transaction::new_signed_with_payer(
        &[ix],
        Some(&payer.pubkey()),
        &[&payer, &message_account],
        svm.latest_blockhash(),
    );

    let result = svm.send_transaction(tx);
    assert!(result.is_ok());

    let account_data = svm
        .get_account(&message_account.pubkey())
        .expect("failed to get account");

    assert_eq!(account_data.data.len(), account_space as usize);

    // 1. update message account
    let message = "Hi there, I am using";
    let message_bytes = message.as_bytes();

    let mut update_ix_data = vec![];
    update_ix_data.extend_from_slice(&UPDATE_IX_DISC);
    update_ix_data.extend_from_slice(&(message_bytes.len() as u32).to_le_bytes());
    update_ix_data.extend_from_slice(&message_bytes);

    let account_space = 8 + 4 + message_bytes.len();

    let ix = Instruction {
        program_id,
        accounts: vec![
            AccountMeta::new(payer.pubkey(), true),
            AccountMeta::new(message_account.pubkey(), true),
            AccountMeta::new_readonly(program::id(), false),
        ],
        data: update_ix_data,
    };

    let tx = Transaction::new_signed_with_payer(
        &[ix],
        Some(&payer.pubkey()),
        &[&payer, &message_account],
        svm.latest_blockhash(),
    );

    let result = svm.send_transaction(tx);
    assert!(result.is_ok());

    let account_data = svm
        .get_account(&message_account.pubkey())
        .expect("failed to get account");

    assert_eq!(account_data.data.len(), account_space as usize);
}
