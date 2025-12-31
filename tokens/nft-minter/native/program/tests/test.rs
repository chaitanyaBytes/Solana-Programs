use std::str::FromStr;

use borsh::BorshDeserialize;
use litesvm::LiteSVM;
use mpl_token_metadata::ID;
use nft_minter_native::{instructions::create::CreateTokenArgs, NftMintInstructions};
use solana_sdk::{
    message::{AccountMeta, Instruction},
    native_token::LAMPORTS_PER_SOL,
    pubkey::Pubkey,
    rent::Rent,
    signature::Keypair,
    signer::Signer,
    sysvar::SysvarId,
    transaction::Transaction,
};
use solana_system_interface::program;
use spl_associated_token_account::ID as ASSOCIATED_TOKEN_ACCOUNT_PROGRAM_ID;
use spl_token::ID as TOKEN_PROGRAM_ID;

#[test]
pub fn test_mint_nft() {
    let mut svm = LiteSVM::new();

    let payer = Keypair::new();
    svm.airdrop(&payer.pubkey(), 2 * LAMPORTS_PER_SOL)
        .expect("Failed to airdrop");

    let token_program_id = Pubkey::try_from_slice(TOKEN_PROGRAM_ID.as_ref()).unwrap();
    let token_metadata_program_id: Pubkey = Pubkey::try_from_slice(ID.as_ref()).unwrap();
    let associated_token_program_id: Pubkey =
        Pubkey::try_from_slice(ASSOCIATED_TOKEN_ACCOUNT_PROGRAM_ID.as_ref()).unwrap();
    let program_id = Pubkey::from_str("4Y1uUpkCXnR4HRheANvsquXdJpNrbGP3rnsWJeKgew8T").unwrap();

    let program_bytes = include_bytes!("../../../../../target/deploy/nft_minter_native.so");
    svm.add_program(program_id, program_bytes)
        .expect("failed to add prorgam");

    // Add Metaplex Token Metadata program
    let metaplex_program_bytes = include_bytes!("mpl_token_metadata.so");
    svm.add_program(token_metadata_program_id, metaplex_program_bytes)
        .expect("failed to add metaplex program");

    let mint_account = Keypair::new();

    let (metadata_account, _) = Pubkey::find_program_address(
        &[
            b"metadata",
            token_metadata_program_id.as_ref(),
            mint_account.pubkey().as_ref(),
        ],
        &token_metadata_program_id,
    );

    // 1. create the mint and attach metadata
    let ix_data = borsh::to_vec(&NftMintInstructions::CreateToken(CreateTokenArgs {
        token_name: "Homer NFT".to_string(),
        token_symbol: "HOMR".to_string(),
        token_uri: "https://raw.githubusercontent.com/solana-developers/program-examples/new-examples/tokens/tokens/.assets/nft.json".to_string(),
    })).expect("failed to deserialise");

    let ix = Instruction {
        program_id,
        accounts: vec![
            AccountMeta::new(payer.pubkey(), true),
            AccountMeta::new(mint_account.pubkey(), true),
            AccountMeta::new(payer.pubkey(), false),
            AccountMeta::new(metadata_account, false),
            AccountMeta::new_readonly(token_metadata_program_id, false),
            AccountMeta::new_readonly(token_program_id, false),
            AccountMeta::new_readonly(Rent::id(), false),
            AccountMeta::new_readonly(program::id(), false),
        ],
        data: ix_data,
    };

    let tx = Transaction::new_signed_with_payer(
        &[ix],
        Some(&payer.pubkey()),
        &[&payer, &mint_account],
        svm.latest_blockhash(),
    );

    let result = svm.send_transaction(tx);
    assert!(result.is_ok());

    let logs = result.unwrap().pretty_logs();
    println!("{}", logs);

    // 2. mint nft and disable further minting
    let (edition_account, _) = Pubkey::find_program_address(
        &[
            b"metadata",
            token_metadata_program_id.as_ref(),
            mint_account.pubkey().as_ref(),
            b"edition",
        ],
        &token_metadata_program_id,
    );

    let (user_token_ata, _) = Pubkey::find_program_address(
        &[
            &payer.pubkey().to_bytes(),
            &token_program_id.to_bytes(),
            &mint_account.pubkey().to_bytes(),
        ],
        &associated_token_program_id,
    );

    let ix_data = borsh::to_vec(&NftMintInstructions::MintToken).expect("failed to serialize");

    let ix = Instruction {
        program_id,
        accounts: vec![
            AccountMeta::new(payer.pubkey(), true),
            AccountMeta::new(mint_account.pubkey(), true),
            AccountMeta::new(payer.pubkey(), true),
            AccountMeta::new(metadata_account, false),
            AccountMeta::new(edition_account, false),
            AccountMeta::new(user_token_ata, false),
            AccountMeta::new_readonly(token_metadata_program_id, false),
            AccountMeta::new_readonly(associated_token_program_id, false),
            AccountMeta::new_readonly(token_program_id, false),
            AccountMeta::new_readonly(Rent::id(), false),
            AccountMeta::new_readonly(program::id(), false),
        ],
        data: ix_data,
    };

    let tx = Transaction::new_signed_with_payer(
        &[ix],
        Some(&payer.pubkey()),
        &[&payer, &mint_account],
        svm.latest_blockhash(),
    );

    let result = svm.send_transaction(tx);
    assert!(result.is_ok());

    let logs = result.unwrap().pretty_logs();
    println!("{}", logs);
}
