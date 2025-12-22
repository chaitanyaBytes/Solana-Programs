use borsh::BorshSerialize;
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint::ProgramResult,
    program::invoke_signed,
    program_error::ProgramError,
    pubkey::Pubkey,
    rent::Rent,
    system_instruction::create_account,
    sysvar::Sysvar,
};

use crate::state::user_state::UserState;

pub fn create_user(program_id: &Pubkey, accounts: &[AccountInfo], name: String) -> ProgramResult {
    let accounts_iter = &mut accounts.iter();
    let user = next_account_info(accounts_iter)?;
    let user_state_pda = next_account_info(accounts_iter)?;
    let system_program = next_account_info(accounts_iter)?;

    if user.lamports() == 0 {
        return Err(ProgramError::UninitializedAccount);
    }

    if user_state_pda.lamports() != 0 {
        return Err(ProgramError::AccountAlreadyInitialized);
    }

    let (pda, bump) = Pubkey::find_program_address(&[b"user", user.key.as_ref()], &program_id);

    if &pda != user_state_pda.key {
        return Err(ProgramError::IncorrectProgramId);
    }

    let user_state = UserState {
        user: *user.key,
        name: name,
    };

    if user_state_pda.data_is_empty() {
        let account_space = borsh::to_vec(&user_state)?.len();
        let min_lamports = Rent::get()?.minimum_balance(account_space);

        invoke_signed(
            &create_account(
                user.key,
                user_state_pda.key,
                min_lamports,
                account_space as u64,
                program_id,
            ),
            &[user.clone(), user_state_pda.clone(), system_program.clone()],
            &[&[b"user", user.key.as_ref(), &[bump]]],
        )?;

        let mut account_data = user_state_pda.data.borrow_mut();
        user_state.serialize(&mut &mut account_data[..])?;
    } else {
        return Err(ProgramError::AccountAlreadyInitialized);
    }

    Ok(())
}
