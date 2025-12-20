#![no_std]

mod instructions;
mod state;

pub use instructions::*;
use pinocchio::{
    account_info::AccountInfo,
    nostd_panic_handler,
    program_error::ProgramError,
    pubkey::Pubkey,
    sysvars::{rent::Rent, Sysvar},
    ProgramResult,
};
use pinocchio_log::log;
use pinocchio_system::instructions::CreateAccount;

pub use state::*;

#[cfg(not(feature = "no-entrypoint"))]
use pinocchio::entrypoint;

#[cfg(not(feature = "no-entrypoint"))]
entrypoint!(process_instruction);

nostd_panic_handler!();

pub fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    let instruction = CounterInstruction::unpack(instruction_data)?;

    match instruction {
        CounterInstruction::InitializeCounter(init) => {
            process_initialize_counter(program_id, accounts, init)
        }

        CounterInstruction::IncrementCounter => process_increment_counter(program_id, accounts),
    }
}

pub fn process_initialize_counter(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    init: InitializeInstruction,
) -> ProgramResult {
    let accounts_iter = &mut accounts.iter();

    let counter_account = accounts_iter
        .next()
        .ok_or(ProgramError::NotEnoughAccountKeys)?;
    let payer_account = accounts_iter
        .next()
        .ok_or(ProgramError::NotEnoughAccountKeys)?;
    let _system_program = accounts_iter
        .next()
        .ok_or(ProgramError::NotEnoughAccountKeys)?;

    // This is an another apporach btw to extract the accounts
    // let [counter_account, payer_account, system_program] = accounts else {
    //     return Err(ProgramError::NotEnoughAccountKeys);
    // };

    let account_space = 8;

    let rent = Rent::get()?;
    let required_lamports = rent.minimum_balance(account_space);

    CreateAccount {
        from: payer_account,
        to: counter_account,
        owner: program_id,
        space: account_space as u64,
        lamports: required_lamports,
    }
    .invoke()?;

    let counter_state = CounterAccount {
        count: init.initial_value,
    };

    let mut account_data = counter_account.try_borrow_mut_data()?;
    account_data[..8].copy_from_slice(&counter_state.count.to_le_bytes());

    log!(
        "Counter initialised successfully with value: {}",
        init.initial_value
    );

    Ok(())
}

pub fn process_increment_counter(program_id: &Pubkey, accounts: &[AccountInfo]) -> ProgramResult {
    let account_iter = &mut accounts.iter();

    let counter_account = account_iter
        .next()
        .ok_or(ProgramError::NotEnoughAccountKeys)?;

    assert!(counter_account.is_writable(), "Counter must be writable");

    if counter_account.owner() != program_id {
        return Err(ProgramError::IncorrectProgramId);
    };

    let mut account_data = counter_account.try_borrow_mut_data()?;

    let counter_bytes: [u8; 8] = account_data[..8]
        .try_into()
        .map_err(|_| ProgramError::InvalidInstructionData)?;

    let mut counter = u64::from_le_bytes(counter_bytes);

    counter = counter
        .checked_add(1)
        .ok_or(ProgramError::InvalidAccountData)?;

    account_data[..8].copy_from_slice(&counter.to_le_bytes());

    log!("Counter incremented successfully to {}", counter);

    Ok(())
}
