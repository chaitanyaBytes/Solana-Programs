use anchor_lang::prelude::*;

declare_id!("BcGnxCqsW3bnVTsCgEvtXtC2weiyEPKcne8u24kShWjJ");

#[program]
pub mod anchor {
    use super::*;

    pub fn initialize(ctx: Context<InitializeCounter>) -> Result<()> {
        ctx.accounts.counter.count = 0;
        Ok(())
    }

    pub fn increment(ctx: Context<Increment>) -> Result<()> {
        ctx.accounts.counter.count = ctx.accounts.counter.count.checked_add(1).unwrap();

        Ok(())
    }
}

#[derive(Accounts)]
pub struct InitializeCounter<'info> {
    #[account(mut)]
    payer: Signer<'info>,

    #[account(
        init,
        payer = payer,
        space = 8 + Counter::INIT_SPACE,
    )]
    counter: Account<'info, Counter>,

    system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Increment<'info> {
    #[account(mut)]
    counter: Account<'info, Counter>,
}

#[account]
#[derive(InitSpace, Debug)]
pub struct Counter {
    pub count: u64,
}
