use std::str::FromStr;

use borsh::BorshDeserialize;
use counter_program_native::{CounterAccount, CounterInstruction};
use litesvm::LiteSVM;
use solana_sdk::{
    message::{AccountMeta, Instruction, Message},
    native_token::LAMPORTS_PER_SOL,
    pubkey::Pubkey,
    signature::Keypair,
    signer::Signer,
    transaction::Transaction,
};

#[test]
pub fn test_counter_program() {
    let mut svm = LiteSVM::new();

    const PRORGAM_ID: &str = "3MWejsmjHWze1m99rWVqDM4wQFWWXcoMh2qNnmZHdyo9";

    let payer = Keypair::new();

    svm.airdrop(&payer.pubkey(), LAMPORTS_PER_SOL * 2)
        .expect("Failed to airdrop");

    let program_id = Pubkey::from_str(PRORGAM_ID).unwrap();
    let program_bytes = include_bytes!("../../../../../target/deploy/counter_program_native.so");

    svm.add_program(program_id, program_bytes)
        .expect("Error in adding program");

    // 1. Initialise the counter
    let counter_keypair = Keypair::new();
    let initial_value: u64 = 42;

    println!("Testing counter initialization...");

    let init_ix_data = borsh::to_vec(&CounterInstruction::InitializeCounter { initial_value })
        .expect("Failed to serialize ix data");

    println!("init ix: {:?}", init_ix_data);

    let init_ix = Instruction::new_with_bytes(
        program_id,
        &init_ix_data[..],
        vec![
            AccountMeta::new(counter_keypair.pubkey(), true),
            AccountMeta::new(payer.pubkey(), true),
            AccountMeta::new_readonly(solana_system_interface::program::id(), false),
        ],
    );

    let message = Message::new(&[init_ix], Some(&payer.pubkey()));

    let transaction =
        Transaction::new(&[&payer, &counter_keypair], message, svm.latest_blockhash());

    let result = svm.send_transaction(transaction);
    assert!(result.is_ok(), "Initialize transaction should succeed");

    let logs = result.unwrap().pretty_logs();
    println!("Transaction logs:\n{}", logs);

    let counter_account = svm
        .get_account(&counter_keypair.pubkey())
        .expect("Failed to fetch account");

    let counter = CounterAccount::try_from_slice(&counter_account.data)
        .expect("Failed to serialize the account data");

    assert_eq!(counter.count, 42);
    println!(
        "Counter initialized successfully with value: {}",
        counter.count
    );

    // 2. Increment the counter
    println!("Testing counter increment...");

    let inc_ix_data =
        borsh::to_vec(&CounterInstruction::IncrementCounter).expect("Failed to serialize ix data");

    println!("inc ix: {:?}", inc_ix_data);

    let inc_ix = Instruction {
        program_id,
        accounts: vec![AccountMeta::new(counter_keypair.pubkey(), false)],
        data: inc_ix_data,
    };

    let message = Message::new(&[inc_ix], Some(&payer.pubkey()));
    let transaction = Transaction::new(&[&payer], message, svm.latest_blockhash());

    let result = svm.send_transaction(transaction);
    assert!(result.is_ok(), "Increment transaction should succeed");

    let logs = result.unwrap().pretty_logs();
    println!("Transaction logs:\n{}", logs);

    let counter_account = svm
        .get_account(&counter_keypair.pubkey())
        .expect("Failed to fetch account");

    let counter = CounterAccount::try_from_slice(&counter_account.data)
        .expect("Failed to serialize the account data");

    assert_eq!(counter.count, initial_value + 1);
    println!("Counter incremented successfully to: {}", counter.count);
}
