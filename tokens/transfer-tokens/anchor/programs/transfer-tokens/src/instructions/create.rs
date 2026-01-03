use anchor_lang::prelude::*;
use anchor_spl::{metadata::{CreateMetadataAccountsV3, Metadata, create_metadata_accounts_v3, mpl_token_metadata::types::DataV2}, token::{Mint, Token}};

#[derive(Accounts)]
pub struct CreateToken<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,

    #[account(
        init,
        payer = payer,
        mint::decimals = 9, 
        mint::authority = payer.key(),
        mint::freeze_authority = payer.key(),
        mint::token_program = token_program
    )]
    pub mint_account: Account<'info, Mint>,

    /// CHECK: Validate address by deriving PDA
    #[account(
        mut,
        seeds = [b"metadata", token_metadata_program.key().as_ref(), mint_account.key().as_ref()],
        bump,
        seeds::program = token_metadata_program.key()
    )]
    pub metadata_account: UncheckedAccount<'info>,

    pub token_program: Program<'info, Token>,
    pub token_metadata_program: Program<'info, Metadata>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

impl<'info> CreateToken<'info> {
    pub fn create_token(&mut self, token_name: String, token_symbol: String, token_uri: String) -> Result<()> {
        msg!("create metadata account");

        create_metadata_accounts_v3(CpiContext::new(self.metadata_account.to_account_info(), CreateMetadataAccountsV3 {
            mint: self.mint_account.to_account_info(),
            mint_authority: self.payer.to_account_info(),
            payer: self.payer.to_account_info(),
            metadata: self.metadata_account.to_account_info(),
            update_authority: self.payer.to_account_info(),
            rent: self.rent.to_account_info(),
            system_program: self.system_program.to_account_info(),
        }), DataV2 {
            name: token_name,
            symbol: token_symbol,
            uri: token_uri,
            collection: None,
            creators: None,
            seller_fee_basis_points: 0,
            uses: None
        }, false, true, None)?;

        msg!("Token created scucessfully");

        Ok(())
    }
}