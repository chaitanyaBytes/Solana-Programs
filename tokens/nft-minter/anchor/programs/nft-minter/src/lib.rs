use anchor_lang::prelude::*;
use anchor_spl::{associated_token::AssociatedToken, metadata::Metadata, token::{Mint, Token, TokenAccount}};

declare_id!("5AGF7R4nEwQeuii55R9NSoi6L12B9zfmzoRka7xHCBDH");

#[program]
pub mod anchor {
    use anchor_spl::{metadata::{CreateMasterEditionV3, CreateMetadataAccountsV3, create_master_edition_v3, create_metadata_accounts_v3, mpl_token_metadata::types::DataV2}, token::{MintTo, mint_to}};

    use super::*;

    pub fn mint_nft(
        ctx: Context<CreateToken>, 
        nft_name: String, 
        nft_symbol: String,
        nft_uri: String
    ) -> Result<()> {
        msg!("Minting Token");
        // Cross Program Invocation (CPI)
        // Invoking the mint_to instruction on the token program
        mint_to(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                MintTo {
                    mint: ctx.accounts.mint_account.to_account_info(),
                    to: ctx.accounts.user_nft_ata.to_account_info(),
                    authority: ctx.accounts.payer.to_account_info(),
                },
            ), 
            1
        )?;

        msg!("Creating metadata account");
        // Cross Program Invocation (CPI)
        // Invoking the create_metadata_account_v3 instruction on the token metadata program
        create_metadata_accounts_v3(
            CpiContext::new(
                ctx.accounts.token_metadata_program.to_account_info(), 
                CreateMetadataAccountsV3 {
                    metadata: ctx.accounts.metadata_account.to_account_info(),
                    mint: ctx.accounts.mint_account.to_account_info(),
                    mint_authority: ctx.accounts.payer.to_account_info(),
                    payer: ctx.accounts.payer.to_account_info(),
                    system_program: ctx.accounts.system_program.to_account_info(),
                    update_authority: ctx.accounts.payer.to_account_info(),
                    rent: ctx.accounts.rent.to_account_info(),
                }), 
            DataV2 {
                name: nft_name,
                symbol: nft_symbol, 
                uri: nft_uri,
                seller_fee_basis_points: 0,
                collection: None, 
                creators: None,
                uses: None,
            }, 
            false, // Is mutable
            true,  // Update authority is signer
            None,  // Collection details
        )?;

        msg!("Creating master edition account");
        // Cross Program Invocation (CPI)
        // Invoking the create_master_edition_v3 instruction on the token metadata program
        create_master_edition_v3(
            CpiContext::new(
                ctx.accounts.token_metadata_program.to_account_info(), 
                CreateMasterEditionV3 { 
                    edition: ctx.accounts.edition_account.to_account_info(), 
                    mint: ctx.accounts.mint_account.to_account_info(), 
                    update_authority: ctx.accounts.payer.to_account_info(), 
                    mint_authority: ctx.accounts.payer.to_account_info(), 
                    payer: ctx.accounts.payer.to_account_info(),
                    metadata: ctx.accounts.metadata_account.to_account_info(), 
                    token_program: ctx.accounts.token_program.to_account_info(), 
                    system_program: ctx.accounts.system_program.to_account_info(), 
                    rent: ctx.accounts.rent.to_account_info() 
                }
            ), 
            None
        )?;

        Ok(())
    }
}

#[derive(Accounts)]
pub struct CreateToken<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,

    /// CHECK: Validate address by deriving pda
    #[account(
        mut, 
        seeds = [b"metadata", token_metadata_program.key().as_ref(), mint_account.key().as_ref()],
        bump,
        seeds::program = token_metadata_program.key
    )]
    pub metadata_account: UncheckedAccount<'info>,

    /// CHECK: Validate address by deriving pda
    #[account(
        mut, 
        seeds = [b"metadata", token_metadata_program.key().as_ref(), mint_account.key().as_ref(), b"edition"],
        bump,
        seeds::program = token_metadata_program.key
    )]
    pub edition_account: UncheckedAccount<'info>,

    // create nft mint account, nfts have 0 decimals
    #[account(
        init, 
        payer = payer,
        mint::decimals = 0,
        mint::authority = payer.key(),
        mint::freeze_authority = payer.key(),
        mint::token_program = token_program
    )]
    pub mint_account: Account<'info, Mint>,

    // Create associated token account, if needed
    // This is the account that will hold the NFT
    #[account(
        init_if_needed,
        payer = payer,
        associated_token::mint = mint_account,
        associated_token::authority = payer,
        associated_token::token_program = token_program
    )]
    pub user_nft_ata: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub token_metadata_program: Program<'info, Metadata>
}