use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint::ProgramResult,
    msg,
    program::invoke,
};
use spl_associated_token_account::instruction::create_associated_token_account;
use spl_token::instruction::mint_to;

#[derive(Debug, Clone, BorshDeserialize, BorshSerialize)]
pub struct MintTokenArgs {
    pub quantity: u64,
}

pub fn mint_token(accounts: &[AccountInfo], args: MintTokenArgs) -> ProgramResult {
    let accounts_iter = &mut accounts.iter();

    let mint_authority = next_account_info(accounts_iter)?;
    let mint_account = next_account_info(accounts_iter)?;
    let associated_token_account = next_account_info(accounts_iter)?;
    let payer = next_account_info(accounts_iter)?;
    let token_program = next_account_info(accounts_iter)?;
    let system_program = next_account_info(accounts_iter)?;
    let associated_token_program = next_account_info(accounts_iter)?;

    if associated_token_account.lamports() == 0 {
        msg!("Creating associated token account");

        invoke(
            &create_associated_token_account(
                payer.key,
                payer.key,
                mint_account.key,
                token_program.key,
            ),
            &[
                payer.clone(),
                associated_token_account.clone(),
                mint_account.clone(),
                token_program.clone(),
                associated_token_program.clone(),
                system_program.clone(),
            ],
        )?;
    } else {
        msg!("Associated token account exists")
    }

    msg!("Associated Token Address: {}", associated_token_account.key);

    msg!(
        "Minting {} tokens to associated token account...",
        args.quantity
    );

    invoke(
        &mint_to(
            token_program.key,
            mint_account.key,
            associated_token_account.key,
            mint_authority.key,
            &[mint_authority.key],
            args.quantity,
        )?,
        &[
            mint_account.clone(),
            mint_authority.clone(),
            associated_token_account.clone(),
            token_program.clone(),
        ],
    )?;

    msg!("Tokens minted to wallet successfully.");

    Ok(())
}
