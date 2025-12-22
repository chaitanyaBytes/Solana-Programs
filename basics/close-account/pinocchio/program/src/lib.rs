#![no_std]

pub mod instruction;
pub mod state;

pub use instruction::*;
use pinocchio::{
    account_info::AccountInfo, nostd_panic_handler, program_error::ProgramError, pubkey::Pubkey,
    ProgramResult,
};
pub use state::*;

#[cfg(not(feature = "no-entrypoint"))]
use pinocchio::entrypoint;

#[cfg(not(feature = "no-entrypoint"))]
entrypoint!(process_instruction);

nostd_panic_handler!();

pub struct CreateUserIx<'a> {
    pub name: &'a [u8],
}

pub enum UserInstruction<'a> {
    CreateUser(CreateUserIx<'a>),
    CloseUser,
}

impl<'a> UserInstruction<'a> {
    pub fn unpack(input: &'_ [u8]) -> Result<UserInstruction<'_>, ProgramError> {
        let (&instruction_disc, rest) = input
            .split_first()
            .ok_or(ProgramError::InvalidInstructionData)?;

        Ok(match instruction_disc {
            0 => UserInstruction::CreateUser(CreateUserIx { name: rest }),
            1 => UserInstruction::CloseUser,
            _ => return Err(ProgramError::InvalidInstructionData),
        })
    }
}

pub fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    let instruction = UserInstruction::unpack(instruction_data)?;

    match instruction {
        UserInstruction::CreateUser(user_data) => create_user(program_id, accounts, user_data.name),
        UserInstruction::CloseUser => close_user(program_id, accounts),
    }
}
