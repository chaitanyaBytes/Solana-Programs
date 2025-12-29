use std::str::FromStr;

use borsh::BorshDeserialize;
use create_token_native::CreateTokenArgs;
use litesvm::LiteSVM;
use mpl_token_metadata::ID;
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
use spl_token::ID as TOKEN_PROGRAM_ID;

#[test]
pub fn test_create_token() {
    let mut svm = LiteSVM::new();

    let payer = Keypair::new();
    svm.airdrop(&payer.pubkey(), LAMPORTS_PER_SOL * 2)
        .expect("failed to aridrop");

    let token_program_id = Pubkey::try_from_slice(TOKEN_PROGRAM_ID.as_ref()).unwrap();
    let token_metadata_program_id: Pubkey = Pubkey::try_from_slice(ID.as_ref()).unwrap();
    let program_id = Pubkey::from_str("HX3kWWYJKCeVLUVCzZnUVTau3h3pUvuosvEQ1amNSkCo").unwrap();

    let program_bytes = include_bytes!("../../../../../target/deploy/create_token_native.so");
    svm.add_program(program_id, program_bytes)
        .expect("failed to add prorgam");

    // Add Metaplex Token Metadata program
    let metaplex_program_bytes = include_bytes!("mpl_token_metadata.so");
    svm.add_program(token_metadata_program_id, metaplex_program_bytes)
        .expect("failed to add metaplex program");

    let mint_account = Keypair::new();
    let (metadata_address, _) = Pubkey::find_program_address(
        &[
            b"metadata",
            token_metadata_program_id.as_ref(),
            mint_account.pubkey().as_ref(),
        ],
        &token_metadata_program_id,
    );

    let ix_data = borsh::to_vec(&CreateTokenArgs {
        token_decimals: 9,
        token_name: "GOLDSOL".to_string(),
        token_symbol: "GSOL".to_string(),
        token_uri: "https://raw.githubusercontent.com/solana-developers/program-examples/new-examples/tokens/tokens/.assets/spl-token.json".to_string()
    }).expect("failed to serialize");

    let ix = Instruction {
        program_id,
        accounts: vec![
            AccountMeta::new(payer.pubkey(), true),
            AccountMeta::new(mint_account.pubkey(), true),
            AccountMeta::new(metadata_address, false),
            AccountMeta::new(payer.pubkey(), false),
            AccountMeta::new_readonly(Rent::id(), false),
            AccountMeta::new_readonly(token_metadata_program_id, false),
            AccountMeta::new_readonly(token_program_id, false),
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
