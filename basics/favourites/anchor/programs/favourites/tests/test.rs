use std::{str::FromStr, vec};

use anchor::state::Favourites;
use litesvm::LiteSVM;
use solana_sdk::{
    message::{AccountMeta, Instruction},
    native_token::LAMPORTS_PER_SOL,
    pubkey::Pubkey,
    signature::Keypair,
    signer::Signer,
    transaction::Transaction,
};

#[test]
pub fn test_set_and_get_favourites() {
    let mut svm = LiteSVM::new();

    const PROGRAM_ID: &str = "7xuVqu4pphQRceWQ1ooCsFFdmPmszecEiZkLi8gojvfE";
    const SET_FAV_IX_DISC: [u8; 8] = [211, 137, 87, 135, 161, 224, 187, 120];
    const GET_FAV_IX_DISC: [u8; 8] = [246, 193, 116, 7, 33, 40, 55, 241];

    let user = Keypair::new();

    svm.airdrop(&user.pubkey(), LAMPORTS_PER_SOL * 2)
        .expect("failed to airdrop");

    let program_id = Pubkey::from_str(PROGRAM_ID).unwrap();
    let program_bytes = include_bytes!("../../../target/deploy/anchor.so");

    let (favourite_pda_pubkey, _bump) =
        Pubkey::find_program_address(&[b"fav", user.pubkey().as_ref()], &program_id);

    svm.add_program(program_id, program_bytes)
        .expect("Failed to add program");

    // 1. Set favourites
    println!("Testing set favourites instruction...");

    let fav_number: u64 = 10;
    let fav_colour: String = String::from("blue");
    let fav_hobbies: Vec<String> = vec!["gym".to_string(), "code".to_string(), "music".to_string()];

    let mut set_ix_data = Vec::with_capacity(SET_FAV_IX_DISC.len() + size_of::<Favourites>());
    set_ix_data.extend_from_slice(&SET_FAV_IX_DISC);
    set_ix_data.extend_from_slice(&fav_number.to_le_bytes());

    // Serialize String using borsh format: length (u32) + bytes
    let color_bytes = fav_colour.as_bytes();
    set_ix_data.extend_from_slice(&(color_bytes.len() as u32).to_le_bytes());
    set_ix_data.extend_from_slice(color_bytes);

    // Serialize Vec<String> using borsh format: length (u32) + each String
    set_ix_data.extend_from_slice(&(fav_hobbies.len() as u32).to_le_bytes());
    for hobby in &fav_hobbies {
        let hobby_bytes = hobby.as_bytes();
        set_ix_data.extend_from_slice(&(hobby_bytes.len() as u32).to_le_bytes());
        set_ix_data.extend_from_slice(hobby_bytes);
    }

    let set_ix = Instruction {
        program_id,
        accounts: vec![
            AccountMeta::new(user.pubkey(), true),
            AccountMeta::new(favourite_pda_pubkey, false),
            AccountMeta::new_readonly(solana_system_interface::program::id(), false),
        ],
        data: set_ix_data,
    };

    let transaction = Transaction::new_signed_with_payer(
        &[set_ix],
        Some(&user.pubkey()),
        &[&user],
        svm.latest_blockhash(),
    );

    let result = svm.send_transaction(transaction);
    assert!(result.is_ok(), "Set favourites transaction should succeed");

    println!("Set favourites transaction successful!");

    // 2. Get favourites
    println!("\nTesting get favourites instruction...");

    // get_favourites takes no arguments, just the discriminator
    let get_ix = Instruction {
        program_id,
        accounts: vec![
            AccountMeta::new(user.pubkey(), true),         // user must sign
            AccountMeta::new(favourite_pda_pubkey, false), // favourites PDA (mut)
        ],
        data: GET_FAV_IX_DISC.to_vec(), // Just the discriminator, no additional data
    };

    let get_transaction = Transaction::new_signed_with_payer(
        &[get_ix],
        Some(&user.pubkey()),
        &[&user],
        svm.latest_blockhash(),
    );

    let result = svm.send_transaction(get_transaction);
    assert!(result.is_ok(), "Get favourites transaction should succeed");

    println!("Get favourites transaction successful!");

    // Get transaction logs to see the event
    let tx_result = result.unwrap();
    println!("{}", tx_result.pretty_logs());
}
