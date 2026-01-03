use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{transfer, Mint, Token, TokenAccount, Transfer},
};

#[derive(Accounts)]
pub struct TransferToken<'info> {
    #[account(mut)]
    pub sender: Signer<'info>,

    pub receiver: SystemAccount<'info>,

    #[account(mut)]
    pub mint_account: Account<'info, Mint>,

    #[account(
        mut,
        associated_token::mint = mint_account,
        associated_token::authority = sender
    )]
    pub sender_ata: Account<'info, TokenAccount>,

    #[account(
        init_if_needed,
        payer = sender,
        associated_token::mint = mint_account,
        associated_token::authority = sender
    )]
    pub receiver_ata: Account<'info, TokenAccount>,

    pub associated_token_program: Program<'info, AssociatedToken>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

impl<'info> TransferToken<'info> {
    pub fn transfer_tokens(&mut self, amount: u64) -> Result<()> {
        msg!("Transferring tokens...");
        msg!("Mint: {}", self.mint_account.to_account_info().key());
        msg!("From Token Address: {}", self.sender_ata.key());
        msg!("To Token Address: {}", self.receiver_ata.key());

        transfer(
            CpiContext::new(
                self.token_program.to_account_info(),
                Transfer {
                    from: self.sender_ata.to_account_info(),
                    to: self.receiver_ata.to_account_info(),
                    authority: self.sender.to_account_info(),
                },
            ),
            amount * 10u64.pow(self.mint_account.decimals as u32),
        )?;

        Ok(())
    }
}
