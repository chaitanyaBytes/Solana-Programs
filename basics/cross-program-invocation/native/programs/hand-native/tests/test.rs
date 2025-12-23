use std::str::FromStr;

use lever_native::{LeverInstruction, PowerStatus, TogglePowerStatus};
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
pub fn test_cpi() {
    let mut svm = LiteSVM::new();

    let hand_program_id = Pubkey::from_str("2T2G5XekedZETNixUA2uVQjokzV3LYysGmQ2Y8QEbdgp").unwrap();
    let lever_program_id =
        Pubkey::from_str("AXqBzdiAhyAZCp6ZJBGWSfe6YcLQ7KCKmzhNCAPbi7xD").unwrap();

    let hand_program_bytes = include_bytes!("../../../../../../target/deploy/hand_native.so");
    let lever_program_bytes = include_bytes!("../../../../../../target/deploy/lever_native.so");

    svm.add_program(hand_program_id, hand_program_bytes)
        .expect("failed to load program");
    svm.add_program(lever_program_id, lever_program_bytes)
        .expect("failed to load program");

    let user = Keypair::new();
    svm.airdrop(&user.pubkey(), LAMPORTS_PER_SOL * 2)
        .expect("Failed to airdrop");

    let power_account = Keypair::new();

    let initialise_lever_ix_data =
        borsh::to_vec(&LeverInstruction::Initialize(PowerStatus { is_on: true }))
            .expect("failed to serialize");

    let initialize_lever_ix = Instruction {
        program_id: lever_program_id,
        accounts: vec![
            AccountMeta::new(user.pubkey(), true),
            AccountMeta::new(power_account.pubkey(), true),
            AccountMeta::new_readonly(program::id(), false),
        ],
        data: initialise_lever_ix_data,
    };

    let tx = Transaction::new_signed_with_payer(
        &[initialize_lever_ix],
        Some(&user.pubkey()),
        &[&user, &power_account],
        svm.latest_blockhash(),
    );

    assert!(svm.send_transaction(tx).is_ok());

    let ix_data = borsh::to_vec(&LeverInstruction::SwitchPower(TogglePowerStatus {
        name: "bunty".to_string(),
    }))
    .expect("failed to serialize");

    let pull_lever_ix = Instruction {
        program_id: hand_program_id,
        accounts: vec![
            AccountMeta::new(power_account.pubkey(), false),
            AccountMeta::new_readonly(lever_program_id, false),
        ],
        data: ix_data,
    };

    let tx = Transaction::new_signed_with_payer(
        &[pull_lever_ix],
        Some(&user.pubkey()),
        &[&user],
        svm.latest_blockhash(),
    );

    assert!(svm.send_transaction(tx).is_ok());
}
