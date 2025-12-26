use anchor_lang::prelude::*;

declare_id!("7KZ6qxtpDLmdj2mnwYhDKXJ2RZ9h3UBC2tAK6WUuj5Fa");

#[program]
pub mod anchor {
    use super::*;

    pub fn initialise(ctx: Context<Initialise>, input: String) -> Result<()> {
        ctx.accounts.message_account.message = input;
        Ok(())
    }

    pub fn update_message(ctx: Context<Update>, input: String) -> Result<()> {
        ctx.accounts.message_account.message = input;
        Ok(())
    }
}

#[derive(Accounts)]
#[instruction(input: String)]
pub struct Initialise<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,

    #[account(
        init, 
        payer = payer,
        space = Message::required_space(input.len())
    )]
    pub message_account: Account<'info, Message>,

    pub system_program: Program<'info, System>
}

#[derive(Accounts)]
#[instruction(input: String)]
pub struct Update<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,

    #[account(
        mut,
        realloc = Message::required_space(input.len()),
        realloc::payer = payer,
        realloc::zero = true

    )]
    pub message_account: Account<'info, Message>,

    pub system_program: Program<'info, System>
}

#[account]
pub struct Message {
    pub message: String,
}

impl Message {
    pub fn required_space(input_len: usize) -> usize {
        8 + // 8 byte discriminator
        4 + // 4 bytes to store length of the string
        input_len
    }
}
