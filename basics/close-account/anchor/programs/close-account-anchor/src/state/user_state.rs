use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct UserState {
    pub user: Pubkey,
    #[max_len(50)]
    pub name: String,
    pub bump: u8,
}
