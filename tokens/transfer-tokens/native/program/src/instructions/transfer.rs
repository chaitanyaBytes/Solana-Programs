use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint::ProgramResult,
    msg,
    program::invoke,
};
use spl_associated_token_account::instruction::create_associated_token_account;
use spl_token::instruction::transfer;

#[derive(Debug, BorshDeserialize, BorshSerialize, Clone)]
pub struct TransferTokenArgs {
    pub amount: u64,
}

pub fn transfer_token(accounts: &[AccountInfo], args: TransferTokenArgs) -> ProgramResult {
    let accounts_iter = &mut accounts.iter();

    let mint_account = next_account_info(accounts_iter)?;
    let from_associated_token_account = next_account_info(accounts_iter)?;
    let to_associated_token_account = next_account_info(accounts_iter)?;
    let owner = next_account_info(accounts_iter)?;
    let recipient = next_account_info(accounts_iter)?;
    let payer = next_account_info(accounts_iter)?;
    let token_program = next_account_info(accounts_iter)?;
    let system_program = next_account_info(accounts_iter)?;
    let associated_token_program = next_account_info(accounts_iter)?;

    if to_associated_token_account.lamports() == 0 {
        msg!("Creating associated token account");

        invoke(
            &create_associated_token_account(
                payer.key,
                recipient.key,
                mint_account.key,
                token_program.key,
            ),
            &[
                payer.clone(),
                recipient.clone(),
                to_associated_token_account.clone(),
                mint_account.clone(),
                token_program.clone(),
                associated_token_program.clone(),
                system_program.clone(),
            ],
        )?;
    } else {
        msg!("Associated token account exists")
    }

    msg!(
        "recipent Associated Token Address: {}",
        to_associated_token_account.key
    );

    msg!("Transferring {} tokens...", args.amount);
    msg!("Mint: {}", mint_account.key);
    msg!("Owner Token Address: {}", from_associated_token_account.key);
    msg!(
        "Recipient Token Address: {}",
        to_associated_token_account.key
    );

    invoke(
        &transfer(
            token_program.key,
            from_associated_token_account.key,
            to_associated_token_account.key,
            owner.key,
            &[owner.key],
            args.amount,
        )?,
        &[
            token_program.clone(),
            from_associated_token_account.clone(),
            to_associated_token_account.clone(),
            owner.clone(),
            mint_account.clone(),
        ],
    )?;

    msg!("Tokens transferred successfully.");

    Ok(())
}
