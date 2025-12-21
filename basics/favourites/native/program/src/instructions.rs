use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint::ProgramResult,
    msg,
    program::invoke_signed,
    program_error::ProgramError,
    pubkey::Pubkey,
    rent::Rent,
    system_instruction::create_account,
    sysvar::Sysvar,
};

use crate::state::Favourites;

#[derive(Debug, Clone, BorshDeserialize, BorshSerialize)]
pub enum FavouriteInstruction {
    CreatePda(Favourites),
    GetPda,
}

pub fn create_pda(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    favourites: Favourites,
) -> ProgramResult {
    let accounts_iter = &mut accounts.iter();

    let user = next_account_info(accounts_iter)?;
    let favourites_account = next_account_info(accounts_iter)?;
    let system_program = next_account_info(accounts_iter)?;

    let (favourite_pubkey, bump) =
        Pubkey::find_program_address(&[b"fav", user.key.as_ref()], program_id);

    if &favourite_pubkey != favourites_account.key {
        return Err(ProgramError::IncorrectProgramId);
    }

    if favourites_account.data_is_empty() {
        let space = borsh::to_vec(&favourites)?.len();
        let required_lamports = Rent::get()?.minimum_balance(space);

        let instruction = create_account(
            user.key,
            favourites_account.key,
            required_lamports,
            space as u64,
            program_id,
        );

        invoke_signed(
            &instruction,
            &[
                user.clone(),
                favourites_account.clone(),
                system_program.clone(),
            ],
            &[&[b"fav", user.key.as_ref(), &[bump]]],
        )?;

        let mut account_data = favourites_account.data.borrow_mut();

        favourites.serialize(&mut &mut account_data[..])?;

        msg!("{:?}", favourites);
    } else {
        return Err(ProgramError::AccountAlreadyInitialized);
    }

    Ok(())
}

pub fn get_pda(program_id: &Pubkey, accounts: &[AccountInfo]) -> ProgramResult {
    let account_iter = &mut accounts.iter();

    let user = next_account_info(account_iter)?;
    let favourites_account = next_account_info(account_iter)?;

    let (favourites_pubkey, _) =
        Pubkey::find_program_address(&[b"fav", user.key.as_ref()], program_id);

    if favourites_pubkey != *favourites_account.key {
        return Err(ProgramError::IncorrectProgramId);
    }

    let favourites = Favourites::try_from_slice(&favourites_account.data.borrow())?;

    if *user.key != favourites.user {
        return Err(ProgramError::MissingRequiredSignature);
    }

    msg!(
        "User {}'s favorite number is {}, favorite color is: {}, and their hobbies are {:#?}",
        user.key,
        favourites.number,
        favourites.color,
        favourites.hobbies
    );

    Ok(())
}
