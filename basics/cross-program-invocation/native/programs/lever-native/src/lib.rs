use borsh::{BorshDeserialize, BorshSerialize};
#[cfg(not(feature = "no-entrypoint"))]
use solana_program::entrypoint;
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint::ProgramResult,
    msg,
    program::invoke,
    program_error::ProgramError,
    pubkey::Pubkey,
    rent::Rent,
    system_instruction::create_account,
    sysvar::Sysvar,
};

#[cfg(not(feature = "no-entrypoint"))]
entrypoint!(process_instruction);

#[derive(Debug, BorshDeserialize, BorshSerialize)]
pub enum LeverInstruction {
    Initialize(PowerStatus),
    SwitchPower(TogglePowerStatus),
}

pub fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    let instruction = LeverInstruction::try_from_slice(instruction_data)?;

    match instruction {
        LeverInstruction::Initialize(power_status) => {
            initialise(program_id, accounts, power_status)
        }
        LeverInstruction::SwitchPower(toggle_power_status) => {
            switch_power(program_id, accounts, toggle_power_status.name)
        }
    }
}

pub fn initialise(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    power_status: PowerStatus,
) -> ProgramResult {
    let accounts_iter = &mut accounts.iter();
    let user = next_account_info(accounts_iter)?;
    let power_account = next_account_info(accounts_iter)?;
    let system_program = next_account_info(accounts_iter)?;

    let account_space = borsh::to_vec(&power_status)?.len();
    let min_lamports = Rent::get()?.minimum_balance(account_space);

    invoke(
        &create_account(
            user.key,
            power_account.key,
            min_lamports,
            account_space as u64,
            program_id,
        ),
        &[user.clone(), power_account.clone(), system_program.clone()],
    )?;

    let mut account_data = power_account
        .data
        .try_borrow_mut()
        .map_err(|_| ProgramError::AccountBorrowFailed)?;

    power_status.serialize(&mut &mut account_data[..])?;

    Ok(())
}

pub fn switch_power(_program_id: &Pubkey, accounts: &[AccountInfo], name: String) -> ProgramResult {
    let account_iter = &mut accounts.iter();
    let power_account = next_account_info(account_iter)?;

    let mut power_status = PowerStatus::try_from_slice(&power_account.data.borrow())?;

    power_status.is_on = !power_status.is_on;
    power_status.serialize(&mut &mut power_account.data.borrow_mut()[..])?;

    msg!("{} is pulling the power switch!", &name);

    match power_status.is_on {
        true => msg!("The power is now on."),
        false => msg!("The power is now off!"),
    };

    Ok(())
}
#[derive(Debug, BorshDeserialize, BorshSerialize)]
pub struct PowerStatus {
    pub is_on: bool,
}

#[derive(Debug, BorshDeserialize, BorshSerialize)]
pub struct TogglePowerStatus {
    pub name: String,
}
