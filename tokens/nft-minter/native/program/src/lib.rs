pub mod instructions;
use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::{
    account_info::AccountInfo, entrypoint, entrypoint::ProgramResult, pubkey::Pubkey,
};

use crate::instructions::{
    create::{create_token, CreateTokenArgs},
    mint::mint_token,
};

entrypoint!(process_instruction);

#[derive(BorshSerialize, BorshDeserialize, Debug)]
pub enum NftMintInstructions {
    CreateToken(CreateTokenArgs),
    MintToken,
}

pub fn process_instruction(
    _program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    let instruction = NftMintInstructions::try_from_slice(instruction_data)?;

    match instruction {
        NftMintInstructions::CreateToken(args) => create_token(accounts, args),
        NftMintInstructions::MintToken => mint_token(accounts),
    }
}
