use anchor_lang::prelude::*;

#[account]
#[derive(Debug, InitSpace)]
pub struct Favourites {
    pub user: Pubkey,

    pub number: u64,

    #[max_len(50)]
    pub color: String,

    #[max_len(5, 50)]
    pub hobbies: Vec<String>,

    pub bump: u8,
}
