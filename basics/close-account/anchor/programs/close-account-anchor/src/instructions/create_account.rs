use anchor_lang::prelude::*;

use crate::state::user_state::UserState;

#[derive(Accounts)]
pub struct CreateAccount<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        init,
        payer = user,
        space = 8 + UserState::INIT_SPACE,
        seeds = [b"user", user.key().as_ref()],
        bump
    )]
    pub user_state: Account<'info, UserState>,

    pub system_program: Program<'info, System>,
}

impl<'info> CreateAccount<'info> {
    pub fn create_account(&mut self, name: String, bumps: CreateAccountBumps) -> Result<()> {
        self.user_state.user = self.user.key();
        self.user_state.name = name;
        self.user_state.bump = bumps.user_state;
        Ok(())
    }
}
