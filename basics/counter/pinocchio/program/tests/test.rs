use std::{str::FromStr, vec};

use counter_program_pinocchio::{CounterAccount, CounterInstruction};
use litesvm::LiteSVM;
use solana_sdk::{
    message::{AccountMeta, Instruction, Message},
    native_token::LAMPORTS_PER_SOL,
    pubkey::Pubkey,
    signature::Keypair,
    signer::Signer,
    transaction::{self, Transaction},
};

#[test]
pub fn test_counter_program() {
    let mut svm = LiteSVM::new();

    const PRORGAM_ID: &str = "3fcUpndRUMUAUqRxjWte3d23y4m1jWj5TmUE2viCKBaH";

    let payer = Keypair::new();

    svm.airdrop(&payer.pubkey(), LAMPORTS_PER_SOL * 2)
        .expect("Failed to aridrop");

    let program_id = Pubkey::from_str(PRORGAM_ID).unwrap();
    let program_bytes = include_bytes!("../../../../../target/deploy/counter_program_pinocchio.so");

    svm.add_program(program_id, program_bytes)
        .expect("Failed to add program");

    // 1. Initialise counter
    let counter_keypair = Keypair::new();
    let inital_value: u64 = 42;

    println!("Testing counter initialization...");

    let mut init_ix_data = Vec::with_capacity(size_of::<CounterInstruction>());
    init_ix_data.push(0);
    init_ix_data.extend_from_slice(&inital_value.to_le_bytes());

    println!("ix data {:?}", init_ix_data);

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
    assert!(result.is_ok(), "Initialise trascation should succeed");

    let logs = result.unwrap().pretty_logs();
    println!("Transaction logs: \n{}", logs);

    let counter_account_data = svm
        .get_account(&counter_keypair.pubkey())
        .expect("Failed to serialize the account data")
        .data;

    let counter_bytes: [u8; 8] = counter_account_data[..8].try_into().unwrap();
    let count = u64::from_le_bytes(counter_bytes);

    assert_eq!(count, 42);

    // 2. Increment the counter
    println!("Testing counter increment...");

    let mut inc_ix_data = Vec::with_capacity(size_of::<CounterInstruction>());
    inc_ix_data.push(1);

    println!("inc ix: {:?}", inc_ix_data);

    let inc_ix = Instruction {
        program_id,
        accounts: vec![AccountMeta::new(counter_keypair.pubkey(), false)],
        data: inc_ix_data,
    };

    let message = Message::new(&[inc_ix], Some(&payer.pubkey()));
    let transaction = Transaction::new(&[&payer], message, svm.latest_blockhash());

    let result = svm.send_transaction(transaction);
    assert!(result.is_ok(), "Increment instruction should succeed");

    let logs = result.unwrap().pretty_logs();
    println!("Transaction logs:\n{}", logs);

    let counter_account_data = svm
        .get_account(&counter_keypair.pubkey())
        .expect("Failed to get account")
        .data;

    let counter_bytes: [u8; 8] = counter_account_data[..8].try_into().unwrap();
    let count = u64::from_le_bytes(counter_bytes);

    assert_eq!(count, 43);
    println!("Counter incremented successfully to: {}", count);
}
