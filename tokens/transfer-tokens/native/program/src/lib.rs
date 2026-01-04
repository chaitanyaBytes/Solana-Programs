pub mod instructions;

use borsh::{BorshDeserialize, BorshSerialize};
use instructions::*;
use solana_program::{
    account_info::AccountInfo, entrypoint, entrypoint::ProgramResult, pubkey::Pubkey,
};

entrypoint!(process_instruction);

#[derive(Debug, Clone, BorshSerialize, BorshDeserialize)]
pub enum TransferTokenInstruction {
    CreateMint(CreateMintArgs),
    MintToken(MintTokenArgs),
    TransferToken(TransferTokenArgs),
}

pub fn process_instruction(
    _program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    let instruction = TransferTokenInstruction::try_from_slice(instruction_data)?;

    match instruction {
        TransferTokenInstruction::CreateMint(args) => create_mint(accounts, args),
        TransferTokenInstruction::MintToken(args) => mint_token(accounts, args),
        TransferTokenInstruction::TransferToken(args) => transfer_token(accounts, args),
    }
}
