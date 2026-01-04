use borsh::{BorshDeserialize, BorshSerialize};
use mpl_token_metadata::{instructions::CreateMetadataAccountV3CpiBuilder, types::DataV2};
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint::ProgramResult,
    msg,
    program::invoke,
    program_pack::Pack,
    rent::Rent,
    system_instruction::create_account,
    sysvar::Sysvar,
};
use spl_token::{instruction::initialize_mint, state::Mint};

#[derive(Debug, Clone, BorshSerialize, BorshDeserialize)]
pub struct CreateMintArgs {
    pub token_name: String,
    pub token_symbol: String,
    pub token_uri: String,
    pub decimals: u8,
}

pub fn create_mint(accounts: &[AccountInfo], args: CreateMintArgs) -> ProgramResult {
    let accounts_iter = &mut accounts.iter();

    let payer = next_account_info(accounts_iter)?;
    let mint_authority = next_account_info(accounts_iter)?;
    let mint_account = next_account_info(accounts_iter)?;
    let metadata_account = next_account_info(accounts_iter)?;
    let rent = next_account_info(accounts_iter)?;
    let token_metadata_program = next_account_info(accounts_iter)?;
    let token_program = next_account_info(accounts_iter)?;
    let system_program = next_account_info(accounts_iter)?;

    msg!("Creating mint account...");
    msg!("Mint: {}", mint_account.key);
    invoke(
        &create_account(
            payer.key,
            mint_account.key,
            Rent::get()?.minimum_balance(Mint::LEN),
            Mint::LEN as u64,
            token_program.key,
        ),
        &[
            payer.clone(),
            mint_account.clone(),
            token_program.clone(),
            system_program.clone(),
        ],
    )?;

    msg!("Initializing mint account...");
    msg!("Mint: {}", mint_account.key);
    invoke(
        &initialize_mint(
            token_program.key,
            mint_account.key,
            mint_authority.key,
            Some(mint_authority.key),
            args.decimals,
        )?,
        &[
            mint_account.clone(),
            mint_authority.clone(),
            token_program.clone(),
            rent.clone(),
        ],
    )?;

    msg!("Creating metadata account...");
    msg!("Metadata account address: {}", metadata_account.key);
    CreateMetadataAccountV3CpiBuilder::new(token_metadata_program)
        .metadata(metadata_account)
        .mint(mint_account)
        .mint_authority(mint_authority)
        .payer(payer)
        .update_authority(mint_authority, true)
        .system_program(system_program)
        .rent(Some(rent))
        .data(DataV2 {
            name: args.token_name,
            symbol: args.token_symbol,
            uri: args.token_uri,
            seller_fee_basis_points: 0,
            collection: None,
            creators: None,
            uses: None,
        })
        .is_mutable(false)
        .invoke()?;

    msg!("Token mint created successfully.");

    Ok(())
}
