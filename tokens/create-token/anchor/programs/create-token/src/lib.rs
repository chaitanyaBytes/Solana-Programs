use {
    anchor_lang::prelude::*,
    anchor_spl::{
        metadata::{
            create_metadata_accounts_v3, mpl_token_metadata::types::DataV2,
            CreateMetadataAccountsV3, Metadata,
        },
        token::{Mint, Token},
    },
};
declare_id!("E7KKkXmcWeUTV2MV879DgeiA8kUNcsU5iYgKCL4e9dFZ");

#[program]
pub mod create_token_anchor {
    use super::*;

    pub fn create_token_mint(
        ctx: Context<CreateTokenMint>,
        _token_decimals: u8,
        token_name: String, 
        token_symbol: String,
        token_uri: String
    ) -> Result<()> {
        msg!("creating metadata account");
        msg!("metadata account address: {}", &ctx.accounts.metadata_account.key());

        /*
            Inside Metaplex program:
            1. Check if account exists → No
            2. Calculate required space for metadata
            3. Transfer lamports from payer to metadata_account (for rent)
            4. Allocate the account space
            5. Write metadata data to the account
            6. Set owner to Token Metadata Program
        */
        create_metadata_accounts_v3(
            CpiContext::new(
                ctx.accounts.metadata_account.to_account_info(), 
                CreateMetadataAccountsV3 {
                    metadata: ctx.accounts.metadata_account.to_account_info(),
                    mint: ctx.accounts.mint_account.to_account_info(),
                    mint_authority: ctx.accounts.payer.to_account_info(),
                    payer: ctx.accounts.payer.to_account_info(),
                    system_program: ctx.accounts.system_program.to_account_info(),
                    update_authority: ctx.accounts.payer.to_account_info(),
                    rent: ctx.accounts.rent.to_account_info()
                }
            ), 
            DataV2 {
                name: token_name,
                symbol: token_symbol,
                uri: token_uri,
                seller_fee_basis_points: 0,
                collection: None,
                creators: None,
                uses: None,
            },
            false, // Is mutable
            true,  // Update authority is signer
            None,  // Collection details
        )?;

        msg!("Token mint created successfully.");

        Ok(())
    }

}

#[derive(Accounts)]
#[instruction(_token_decimals: u8)]
pub struct CreateTokenMint<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,

    // new mint account
    #[account(
        init, 
        payer = payer,
        mint::decimals = _token_decimals,
        mint::authority = payer.key(),
        mint::freeze_authority = payer.key(),
        mint::token_program = token_program
    )]
    pub mint_account: Account<'info, Mint>,

    /*
        The metadata account must exist before creating metadata. 
        This constraint ensures the correct PDA address is used, 
        matching Metaplex’s derivation.
    */
    /// CHECK: Validate address by deriving pda
    #[account(
        mut,
        seeds = [b"metadata", token_metadata_program.key().as_ref(), mint_account.key().as_ref()],
        bump,
        seeds::program = token_metadata_program.key()
    )]
    pub metadata_account: UncheckedAccount<'info>,

    pub token_metadata_program: Program<'info, Metadata>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>
}
