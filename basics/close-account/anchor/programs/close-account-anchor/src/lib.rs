use anchor_lang::prelude::*;

pub mod instructions;
pub mod state;

pub use instructions::*;

declare_id!("6auRTUYHHUZEyU1g5bhVFwcxAcdMzveuPWKsbnWQqbDZ");

#[program]
pub mod close_account_anchor {
    use super::*;

    pub fn create_user(ctx: Context<CreateAccount>, name: String) -> Result<()> {
        ctx.accounts.create_account(name, ctx.bumps)
    }

    pub fn close_user(ctx: Context<CloseAccount>) -> Result<()> {
        ctx.accounts.close_account()
    }
}
