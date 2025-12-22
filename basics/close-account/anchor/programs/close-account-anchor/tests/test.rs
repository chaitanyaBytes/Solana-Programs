use std::str::FromStr;

use close_account_anchor::state::UserState;
use litesvm::LiteSVM;
use solana_sdk::{
    message::{AccountMeta, Instruction},
    native_token::LAMPORTS_PER_SOL,
    pubkey::Pubkey,
    rent::Rent,
    signature::Keypair,
    signer::Signer,
    sysvar::Sysvar,
    transaction::Transaction,
};
use solana_system_interface::program;

#[test]
pub fn test_account_close() {
    let mut svm = LiteSVM::new();

    const PROGRAM_ID: &str = "6auRTUYHHUZEyU1g5bhVFwcxAcdMzveuPWKsbnWQqbDZ";
    const CLOSE_IX_DISC: [u8; 8] = [86, 219, 138, 140, 236, 24, 118, 200];
    const CREATE_IX_DISC: [u8; 8] = [108, 227, 130, 130, 252, 109, 75, 218];

    let user = Keypair::new();

    svm.airdrop(&user.pubkey(), LAMPORTS_PER_SOL * 2)
        .expect("Failed to aridrop");

    let program_id = Pubkey::from_str(PROGRAM_ID).unwrap();
    let program_bytes = include_bytes!("../../../target/deploy/close_account_anchor.so");

    svm.add_program(program_id, program_bytes)
        .expect("Failed to load program");

    // 1. create account ix
    let (pda, _bump) =
        Pubkey::find_program_address(&[b"user", user.pubkey().as_ref()], &program_id);

    let name = String::from("name");

    let mut create_ix_data = Vec::with_capacity(8 + size_of::<UserState>());
    create_ix_data.extend_from_slice(&CREATE_IX_DISC);

    let name_bytes = name.as_bytes();
    create_ix_data.extend_from_slice(&(name_bytes.len() as u32).to_le_bytes());
    create_ix_data.extend_from_slice(name_bytes);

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
    assert!(result.is_ok());

    let logs = result.unwrap().pretty_logs();
    println!("{}", logs);

    // 2. Close account ix
    let close_ix = Instruction {
        program_id,
        accounts: vec![
            AccountMeta::new(user.pubkey(), true),
            AccountMeta::new(pda, false),
        ],
        data: CLOSE_IX_DISC.into(),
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
