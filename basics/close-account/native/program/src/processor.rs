use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::{account_info::AccountInfo, entrypoint::ProgramResult, pubkey::Pubkey};

use crate::instructions::{close_user::close_user, create_user::create_user};

#[derive(Debug, BorshDeserialize, BorshSerialize)]
pub enum UserInstruction {
    CreateUser(CreateUserIx),
    CloseUser,
}

#[derive(Debug, BorshDeserialize, BorshSerialize)]
pub struct CreateUserIx {
    pub name: String,
}

pub fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    let instruction = UserInstruction::try_from_slice(instruction_data)?;

    match instruction {
        UserInstruction::CreateUser(user_data) => create_user(program_id, accounts, user_data.name),
        UserInstruction::CloseUser => close_user(program_id, accounts),
    }
}
