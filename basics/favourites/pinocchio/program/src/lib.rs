#![no_std]

pub mod instruction;
pub mod state;

pub use instruction::*;
use pinocchio::{account_info::AccountInfo, nostd_panic_handler, pubkey::Pubkey, ProgramResult};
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
    let instruction = FavouriteInstruction::unpack(instruction_data)?;

    match instruction {
        FavouriteInstruction::CreatePda(favourites) => {
            create_pda(program_id, accounts, favourites)?
        }
        FavouriteInstruction::GetPda => get_pda(program_id, accounts)?,
    };

    Ok(())
}
