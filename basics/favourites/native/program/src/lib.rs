use borsh::BorshDeserialize;
use solana_program::{
    account_info::AccountInfo, entrypoint, entrypoint::ProgramResult, msg, pubkey::Pubkey,
};
pub mod instructions;
pub mod state;

use instructions::*;

entrypoint!(process_instruction);

pub fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    msg!("ix data: {:?}", instruction_data);

    let instruction = FavouriteInstruction::try_from_slice(instruction_data)?;

    match instruction {
        FavouriteInstruction::CreatePda(favourites_data) => {
            create_pda(program_id, accounts, favourites_data)
        }
        FavouriteInstruction::GetPda => get_pda(program_id, accounts),
    }?;

    Ok(())
}
