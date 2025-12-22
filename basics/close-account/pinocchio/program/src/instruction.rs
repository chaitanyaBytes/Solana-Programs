use pinocchio::{
    account_info::AccountInfo,
    instruction::{Seed, Signer},
    program_error::ProgramError,
    pubkey::{find_program_address, Pubkey},
    sysvars::{rent::Rent, Sysvar},
    ProgramResult,
};
use pinocchio_log::log;
use pinocchio_system::instructions::CreateAccount;

use crate::UserState;

pub fn create_user(program_id: &Pubkey, accounts: &[AccountInfo], name: &[u8]) -> ProgramResult {
    let [user, user_state_pda, _system_progam] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    let (pda, bump) = find_program_address(&[b"user", user.key().as_ref()], program_id);
    let bump_bytes = bump.to_le_bytes();

    if &pda != user_state_pda.key() {
        return Err(ProgramError::IncorrectProgramId);
    }

    if !user_state_pda.data_is_empty() {
        return Err(ProgramError::AccountAlreadyInitialized);
    }

    let user_state = UserState {
        user: *user.key(),
        name: name,
    };

    let account_space = user_state.serialized_size();
    let min_lamports = Rent::get()?.minimum_balance(account_space);

    let seeds = [
        Seed::from(b"user"),
        Seed::from(user.key().as_ref()),
        Seed::from(&bump_bytes),
    ];

    let signers = Signer::from(&seeds);

    CreateAccount {
        from: user,
        to: user_state_pda,
        owner: program_id,
        space: account_space as u64,
        lamports: min_lamports,
    }
    .invoke_signed(&[signers])?;

    let mut account_data = user_state_pda.try_borrow_mut_data()?;
    account_data[..32].copy_from_slice(&user_state.user);
    account_data[32..].copy_from_slice(user_state.name);

    log!("user state created");

    Ok(())
}

pub fn close_user(_program_id: &Pubkey, accounts: &[AccountInfo]) -> ProgramResult {
    let [user, user_state_pda, system_program] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    let account_space = 0usize;
    let min_lamports = Rent::get()?.minimum_balance(account_space);

    let diff = user_state_pda.lamports() - min_lamports;

    *user_state_pda.try_borrow_mut_lamports()? -= diff;
    *user.try_borrow_mut_lamports()? += diff;

    user_state_pda.resize(account_space)?;

    unsafe {
        user_state_pda.assign(system_program.key());
    }

    log!("user state closed");
    Ok(())
}
