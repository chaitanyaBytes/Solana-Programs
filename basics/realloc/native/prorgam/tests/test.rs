use std::str::FromStr;

use litesvm::LiteSVM;
use realloc_program_native::{
    address_info::AddressInfo, enhanced_address_info::EnhancedAddressInfoExtender,
    work_info::WorkInfo, ReallocInstruction,
};
use solana_sdk::{
    message::{AccountMeta, Instruction},
    native_token::LAMPORTS_PER_SOL,
    pubkey::Pubkey,
    signature::Keypair,
    signer::Signer,
    transaction::Transaction,
};

#[test]
fn test_realloc() {
    let mut svm = LiteSVM::new();

    let program_id = Pubkey::from_str("HG2trFe8Y4UC6YUMnHDUg1gMNBYtiaN8quxPVjk4njW7").unwrap();
    let program_bytes = include_bytes!("../../../../../target/deploy/realloc_program_native.so");

    svm.add_program(program_id, program_bytes).unwrap();

    let payer = Keypair::new();
    svm.airdrop(&payer.pubkey(), LAMPORTS_PER_SOL).unwrap();

    let test_account = Keypair::new();

    let address_info = AddressInfo {
        name: "bablu".to_string(),
        house_number: 123,
        street: "Main St.".to_string(),
        city: "India".to_string(),
    };

    let data = borsh::to_vec(&ReallocInstruction::Create(address_info)).unwrap();

    let ix = Instruction {
        program_id,
        accounts: vec![
            AccountMeta::new(test_account.pubkey(), true),
            AccountMeta::new(payer.pubkey(), true),
            AccountMeta::new(solana_system_interface::program::ID, false),
        ],
        data,
    };

    let tx = Transaction::new_signed_with_payer(
        &[ix],
        Some(&payer.pubkey()),
        &[&payer, &test_account],
        svm.latest_blockhash(),
    );

    assert!(svm.send_transaction(tx).is_ok());

    let data = borsh::to_vec(&ReallocInstruction::ReallocateWithoutZeroInit(
        EnhancedAddressInfoExtender {
            state: "delhi".to_string(),
            zip: 12345,
        },
    ))
    .unwrap();

    let ix = Instruction {
        program_id,
        accounts: vec![
            AccountMeta::new(test_account.pubkey(), false),
            AccountMeta::new(payer.pubkey(), true),
            AccountMeta::new(solana_system_interface::program::ID, false),
        ],
        data,
    };

    let tx = Transaction::new_signed_with_payer(
        &[ix],
        Some(&payer.pubkey()),
        &[&payer],
        svm.latest_blockhash(),
    );

    assert!(svm.send_transaction(tx).is_ok());

    let data = borsh::to_vec(&ReallocInstruction::ReallocateZeroInit(WorkInfo {
        name: "Chaitanya".to_string(),
        position: "Engineer".to_string(),
        company: "Solana Labs".to_string(),
        years_employed: 2,
    }))
    .unwrap();

    let ix = Instruction {
        program_id,
        accounts: vec![AccountMeta::new(test_account.pubkey(), false)],
        data,
    };

    let tx = Transaction::new_signed_with_payer(
        &[ix],
        Some(&payer.pubkey()),
        &[&payer],
        svm.latest_blockhash(),
    );

    assert!(svm.send_transaction(tx).is_ok());
}
