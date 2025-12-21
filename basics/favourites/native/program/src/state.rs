use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::pubkey::Pubkey;

#[derive(Debug, Clone, BorshDeserialize, BorshSerialize)]
pub struct Favourites {
    pub user: Pubkey,
    pub number: u64,
    pub color: String,
    pub hobbies: Vec<String>,
}
