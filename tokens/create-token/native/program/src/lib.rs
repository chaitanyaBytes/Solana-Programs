use borsh::{BorshDeserialize, BorshSerialize};
use mpl_token_metadata::{instructions::CreateMetadataAccountV3CpiBuilder, types::DataV2};
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint,
    entrypoint::ProgramResult,
    msg,
    program::invoke,
    pubkey::Pubkey,
    rent::Rent,
    system_instruction::create_account,
    sysvar::Sysvar,
};
use spl_token::{
    instruction as token_instruction, solana_program::program_pack::Pack, state::Mint,
};
// use spl_token_interface::instruction as token_instruction;

entrypoint!(process_instruction);

#[derive(Debug, BorshDeserialize, BorshSerialize)]
pub struct CreateTokenArgs {
    pub token_decimals: u8,
    pub token_name: String,
    pub token_symbol: String,
    pub token_uri: String,
}

pub fn process_instruction(
    _program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    let args = CreateTokenArgs::try_from_slice(instruction_data)?;

    let accounts_iter = &mut accounts.iter();

    let payer = next_account_info(accounts_iter)?;
    let mint_account = next_account_info(accounts_iter)?;
    let metadata_account = next_account_info(accounts_iter)?;
    let mint_authority = next_account_info(accounts_iter)?;
    let rent = next_account_info(accounts_iter)?;
    let token_metadata_program = next_account_info(accounts_iter)?;
    let token_program = next_account_info(accounts_iter)?;
    let system_program = next_account_info(accounts_iter)?;

    // create the account for the mint
    msg!("Creating mint account");
    msg!("Mint: {}", mint_account.key);

    msg!("mpl: {}", metadata_account.key);

    msg!("token pro: {}", token_program.key);
    let required_lamports = Rent::get()?.minimum_balance(Mint::LEN);
    invoke(
        &create_account(
            payer.key,
            mint_account.key,
            required_lamports,
            Mint::LEN as u64,
            token_program.key,
        ),
        &[
            payer.clone(),
            mint_account.clone(),
            system_program.clone(),
            token_program.clone(),
        ],
    )?;

    // initialise that account as Mint (standard mint)
    msg!("Initializing mint account...");
    msg!("Mint: {}", mint_account.key);
    msg!("token pro: {}", token_program.key);

    invoke(
        &token_instruction::initialize_mint(
            token_program.key,
            mint_account.key,
            mint_authority.key,
            Some(mint_authority.key),
            args.token_decimals,
        )?,
        &[
            mint_account.clone(),
            rent.clone(),
            mint_authority.clone(),
            token_program.clone(),
        ],
    )?;

    // create account for that mint metadata
    msg!("Creating metadata account...");
    msg!("Metadata account address: {}", metadata_account.key);

    let metadata_data = DataV2 {
        name: args.token_name,
        symbol: args.token_symbol,
        uri: args.token_uri,
        collection: None,
        creators: None,
        seller_fee_basis_points: 0,
        uses: None,
    };

    // 2. Use the CpiBuilder to construct and invoke the instruction
    CreateMetadataAccountV3CpiBuilder::new(token_metadata_program)
        .metadata(metadata_account)
        .mint(mint_account)
        .mint_authority(mint_authority)
        .payer(payer)
        .update_authority(mint_authority, true) // (Pubkey, is_signer)
        .data(metadata_data)
        .is_mutable(true)
        .rent(Some(rent))
        .system_program(system_program)
        .invoke()?;

    msg!("Token mint created successfully.");

    Ok(())
}
