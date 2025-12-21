use std::str::FromStr;

use borsh::BorshDeserialize;
use favourites_program_native::{instructions::FavouriteInstruction, state::Favourites};
use litesvm::LiteSVM;
use solana_program::pubkey::Pubkey as ProgramPubkey;
use solana_sdk::{
    message::{AccountMeta, Instruction, Message},
    native_token::LAMPORTS_PER_SOL,
    pubkey::Pubkey,
    signature::Keypair,
    signer::Signer,
    transaction::Transaction,
};
use solana_system_interface::program;

#[test]
pub fn test_set_and_get_favourites() {
    let mut svm = LiteSVM::new();

    const PROGRAM_ID: &str = "ETF7NPmuMPjSVFiZkVoS5MEwxouXr8E4QG9Rg6CTwZKc";

    let user = Keypair::new();

    svm.airdrop(&user.pubkey(), LAMPORTS_PER_SOL * 2)
        .expect("Failed to airdrop");

    let program_id = Pubkey::from_str(PROGRAM_ID).unwrap();
    let program_bytes = include_bytes!("../../../../../target/deploy/favourites_program_native.so");

    svm.add_program(program_id, program_bytes)
        .expect("Failed to add program");

    let (favourites_pubkey, _bump) =
        Pubkey::find_program_address(&[b"fav", user.pubkey().as_ref()], &program_id);

    // 1. create favourites PDA
    println!("Create PDA to set favourites...");

    let favourites = Favourites {
        user: ProgramPubkey::from_str(&user.pubkey().to_string()).unwrap(),
        number: 10,
        color: "blue".to_string(),
        hobbies: vec!["gym".to_string(), "code".to_string(), "music".to_string()],
    };

    let create_ix_data = borsh::to_vec(&FavouriteInstruction::CreatePda(favourites.clone()))
        .expect("Failed to serialize");

    println!("ix data: {:?}", create_ix_data);

    let create_ix = Instruction {
        program_id,
        accounts: vec![
            AccountMeta::new(user.pubkey(), true),
            AccountMeta::new(favourites_pubkey, false),
            AccountMeta::new_readonly(program::id(), false),
        ],
        data: create_ix_data,
    };

    let message = Message::new(&[create_ix], Some(&user.pubkey()));
    let transaction = Transaction::new(&[&user], message, svm.latest_blockhash());

    let result = svm.send_transaction(transaction);
    assert!(result.is_ok(), "failed to send create ix");

    let logs = result.unwrap().pretty_logs();
    println!("{}", logs);

    let account_data = svm
        .get_account(&favourites_pubkey)
        .expect("failed to fetch account")
        .data;

    let data = Favourites::try_from_slice(&account_data).expect("failed to deserialize");

    assert_eq!(data.number, favourites.number);
    assert_eq!(data.color, favourites.color);
    assert_eq!(data.hobbies, favourites.hobbies);

    // 2. get favourites PDA
    println!("testin get PDA instruction");

    let get_ix_data =
        borsh::to_vec(&FavouriteInstruction::GetPda).expect("failed to serialize ix data");

    println!("ix data: {:?}", get_ix_data);

    let get_ix = Instruction {
        program_id,
        accounts: vec![
            AccountMeta::new(user.pubkey(), true),
            AccountMeta::new(favourites_pubkey, false),
        ],
        data: get_ix_data,
    };

    let transaction = Transaction::new_signed_with_payer(
        &[get_ix],
        Some(&user.pubkey()),
        &[&user],
        svm.latest_blockhash(),
    );

    let result = svm.send_transaction(transaction);

    assert!(result.is_ok());

    println!("successfully sent get pda transaction");
}
