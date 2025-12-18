use std::str::FromStr;

use anchor::Counter;
use anchor_lang::AnchorDeserialize;
use litesvm::LiteSVM;
use solana_sdk::{
    message::{AccountMeta, Instruction},
    native_token::LAMPORTS_PER_SOL,
    pubkey::Pubkey,
    signature::{Keypair, Signer},
    transaction::Transaction,
};

#[test]
pub fn initialise_and_increment_counter() {
    let mut svm = LiteSVM::new();

    const PROGRAM_ID: &str = "BcGnxCqsW3bnVTsCgEvtXtC2weiyEPKcne8u24kShWjJ";
    const INCREMENT_IX_DISC: [u8; 8] = [11, 18, 104, 9, 104, 174, 59, 33];
    const INITIALIZE_IX_DISC: [u8; 8] = [175, 175, 109, 31, 13, 152, 155, 237];

    let payer = Keypair::new();
    let counter_kp = Keypair::new();

    svm.airdrop(&payer.pubkey(), LAMPORTS_PER_SOL).unwrap();

    let _counter_account_size = std::mem::size_of::<Counter>();

    let program_id = Pubkey::from_str(PROGRAM_ID).unwrap();
    let program_bytes = include_bytes!("../../../target/deploy/anchor.so");

    svm.add_program(program_id, program_bytes)
        .expect("Error in adding program");

    /*
       cannot use this method in anchor programs becuase
       in anchor, state accounst also have a discriminator
       and using this method will ignore that and anchor will reject it
    */

    // let initialize_ix = create_account(
    //     &payer.pubkey(),
    //     &counter_kp.pubkey(),
    //     Rent::default().minimum_balance(counter_account_size),
    //     counter_account_size as u64,
    //     &program_id,
    // );

    let initialize_ix = Instruction {
        program_id,
        accounts: vec![
            AccountMeta::new(payer.pubkey(), true),
            AccountMeta::new(counter_kp.pubkey(), true),
            AccountMeta::new_readonly(solana_system_interface::program::id(), false),
        ],
        data: INITIALIZE_IX_DISC.to_vec(), // the 8-byte discriminator for initialize
    };

    let initialize_tx = Transaction::new_signed_with_payer(
        &[initialize_ix],
        Some(&payer.pubkey()),
        &[&payer, &counter_kp],
        svm.latest_blockhash(),
    );

    assert!(svm.send_transaction(initialize_tx).is_ok());

    let counter_account_data = svm.get_account(&counter_kp.pubkey()).unwrap().data;
    let counter = Counter::try_from_slice(&counter_account_data[8..]).unwrap();
    println!("{:?}", counter);

    let increment_ix = Instruction {
        program_id: program_id,
        accounts: vec![AccountMeta::new(counter_kp.pubkey(), false)],
        data: INCREMENT_IX_DISC.to_vec(),
    };

    let increment_tx = Transaction::new_signed_with_payer(
        &[increment_ix],
        Some(&payer.pubkey()),
        &[payer],
        svm.latest_blockhash(),
    );

    svm.send_transaction(increment_tx).unwrap();

    let counter_account_data = svm.get_account(&counter_kp.pubkey()).unwrap().data;
    let counter = Counter::try_from_slice(&counter_account_data[8..]).unwrap();
    println!("{:?}", counter);

    assert_eq!(counter.count, 1);
}
