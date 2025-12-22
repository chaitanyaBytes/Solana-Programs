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
pub fn test_set_and_get_favourites() {
    let mut svm = LiteSVM::new();

    const PROGRAM_ID: &str = "6L3kGce46dT2HhgHKXrSsTNGS87FwESJFAyo8C8CEhYr";

    let user = Keypair::new();

    svm.airdrop(&user.pubkey(), LAMPORTS_PER_SOL * 2)
        .expect("Failed to airdrop");

    let program_id = Pubkey::from_str(PROGRAM_ID).unwrap();
    let program_bytes =
        include_bytes!("../../../../../target/deploy/favourites_program_pinocchio.so");

    svm.add_program(program_id, program_bytes)
        .expect("failed to add prorgam");

    let (favourites_pubkey, _bump) =
        Pubkey::find_program_address(&[b"fav", user.pubkey().as_ref()], &program_id);

    // 1. Set favourites data
    println!("testing create pda instruction");

    let fav_number: u64 = 10;
    let fav_colour: String = String::from("blue");
    let fav_hobbies: Vec<String> = vec!["gym".to_string(), "code".to_string(), "music".to_string()];

    let mut set_ix_data = Vec::new();
    set_ix_data.push(0);
    set_ix_data.extend_from_slice(&fav_number.to_le_bytes());

    let color_bytes = fav_colour.as_bytes();
    set_ix_data.extend_from_slice(&(color_bytes.len() as u32).to_le_bytes());
    set_ix_data.extend_from_slice(&color_bytes);

    set_ix_data.extend_from_slice(&(fav_hobbies.len() as u32).to_le_bytes());
    for hobby in &fav_hobbies {
        let hobby_bytes = hobby.as_bytes();
        set_ix_data.extend_from_slice(&(hobby_bytes.len() as u32).to_le_bytes());
        set_ix_data.extend_from_slice(hobby_bytes);
    }

    println!("ix data {:?}", set_ix_data);

    let set_ix = Instruction {
        program_id,
        accounts: vec![
            AccountMeta::new(user.pubkey(), true),
            AccountMeta::new(favourites_pubkey, false),
            AccountMeta::new_readonly(program::id(), false),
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

    let logs = result.unwrap().pretty_logs();
    println!("{}", logs);

    println!("Set favourites transaction successful!");

    // 2. Get favourites
    println!("\nTesting get favourites instruction...");

    let get_ix = Instruction {
        program_id,
        accounts: vec![
            AccountMeta::new(user.pubkey(), true),
            AccountMeta::new(favourites_pubkey, false),
        ],
        data: vec![1],
    };

    let transaction = Transaction::new_signed_with_payer(
        &[get_ix],
        Some(&user.pubkey()),
        &[&user],
        svm.latest_blockhash(),
    );

    let result = svm.send_transaction(transaction);
    assert!(result.is_ok());

    let logs = result.unwrap().pretty_logs();
    println!("{}", logs);

    let account_data = svm
        .get_account(&favourites_pubkey)
        .expect("Failed to fetch account")
        .data;

    let user_bytes: [u8; 32] = account_data[..32].try_into().expect("failed to deserialze");
    let user_pubkey = Pubkey::from(user_bytes);
    assert_eq!(user_pubkey, user.pubkey());

    let number_bytes: [u8; 8] = account_data[32..40]
        .try_into()
        .expect("Failed to deserialize");
    let number = u64::from_le_bytes(number_bytes);
    assert_eq!(fav_number, number);

    let color_len_bytes: [u8; 4] = account_data[40..44]
        .try_into()
        .expect("Failed to deserialize");
    let color_len = u32::from_le_bytes(color_len_bytes) as usize;
    let color_bytes = &account_data[44..44 + color_len];
    let color = String::from_utf8(color_bytes.into()).expect("msg");
    assert_eq!(color, fav_colour);

    let hobbies_bytes = &account_data[44 + color_len..];
    let hobbies_count_bytes: [u8; 4] = hobbies_bytes[..4].try_into().expect("msg");
    let hobbies_count = u32::from_le_bytes(hobbies_count_bytes);

    let mut offset = 4;

    for i in 0..hobbies_count {
        let hobby_len_bytes: [u8; 4] = hobbies_bytes[offset..offset + 4].try_into().expect("msg");
        let hobby_len = u32::from_le_bytes(hobby_len_bytes) as usize;
        let hobby_bytes = &hobbies_bytes[offset + 4..offset + 4 + hobby_len];
        let hobby = String::from_utf8(hobby_bytes.into()).expect("msg");
        assert_eq!(hobby, fav_hobbies[i as usize]);
        offset = offset + 4 + hobby_len;
    }
}
