use anchor_lang::prelude::*;

declare_id!("FvfkL5kUJyi53qbVb6TYs7ZHDMnYAKzLFzsEKsRVXjFQ");

#[program]
pub mod anchor {
    use super::*;

    pub fn hello_solana(ctx: Context<HelloSolana>) -> Result<()> {
        msg!("Hello from solana program: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct HelloSolana {}
