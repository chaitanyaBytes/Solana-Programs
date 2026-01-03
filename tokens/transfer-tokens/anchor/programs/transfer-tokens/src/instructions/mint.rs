use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{mint_to, Mint, MintTo, Token, TokenAccount},
};

#[derive(Accounts)]
pub struct MintToken<'info> {
    #[account(mut)]
    pub mint_authority: Signer<'info>,

    pub recipient: SystemAccount<'info>,

    #[account(mut, mint::token_program = token_program)]
    pub mint_account: Account<'info, Mint>,

    #[account(
        init_if_needed,
        payer = mint_authority,
        associated_token::mint = mint_account,
        associated_token::authority = recipient,
    )]
    pub recipient_ata: Account<'info, TokenAccount>,

    pub associated_token_program: Program<'info, AssociatedToken>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

impl<'info> MintToken<'info> {
    pub fn mint_token(&mut self, amount: u64) -> Result<()> {
        msg!("Minting tokens to associated token account...");
        msg!("Mint: {}", self.mint_account.key());
        msg!("Token Address: {}", self.recipient_ata.key());

        mint_to(
            CpiContext::new(
                self.token_program.to_account_info(),
                MintTo {
                    mint: self.mint_account.to_account_info(),
                    to: self.recipient_ata.to_account_info(),
                    authority: self.mint_authority.to_account_info(),
                },
            ),
            amount * 10u64.pow(self.mint_account.decimals as u32),
        )?;

        msg!("Token minted successfully.");

        Ok(())
    }
}
