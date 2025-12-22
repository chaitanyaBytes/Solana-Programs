use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::pubkey::Pubkey;

#[derive(Debug, BorshDeserialize, BorshSerialize)]
pub struct UserState {
    pub user: Pubkey,
    pub name: String,
}

const MAX_NAME_LEN: usize = 32;

impl UserState {
    pub const LEN: usize = 32 + 4 + MAX_NAME_LEN;
}
