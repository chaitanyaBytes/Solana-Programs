pub mod instructions;
pub mod state;

use borsh::{BorshDeserialize, BorshSerialize};
pub use instructions::*;
use solana_program::{
    account_info::AccountInfo, entrypoint, entrypoint::ProgramResult, pubkey::Pubkey,
};
pub use state::*;

use crate::{
    instructions::{
        create::create_address_info,
        reallocate::{reallocate_without_zero_init, reallocate_zero_init},
    },
    state::{
        address_info::AddressInfo, enhanced_address_info::EnhancedAddressInfoExtender,
        work_info::WorkInfo,
    },
};

entrypoint!(process_instruction);

#[derive(BorshSerialize, BorshDeserialize, Debug)]
pub enum ReallocInstruction {
    Create(AddressInfo),
    ReallocateWithoutZeroInit(EnhancedAddressInfoExtender),
    ReallocateZeroInit(WorkInfo),
}

pub fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    let instruction = ReallocInstruction::try_from_slice(instruction_data)?;
    match instruction {
        ReallocInstruction::Create(data) => create_address_info(program_id, accounts, data),
        ReallocInstruction::ReallocateWithoutZeroInit(data) => {
            reallocate_without_zero_init(accounts, data)
        }
        ReallocInstruction::ReallocateZeroInit(data) => reallocate_zero_init(accounts, data),
    }
}
