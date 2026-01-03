use anchor_lang::prelude::*;
mod instructions;
use instructions::*;

declare_id!("Eo5mTLEcuLsPs58go9U2Mut6w9oxtyPePfePjotvCrtS");

#[program]
pub mod anchor {

    use super::*;

    pub fn create_token(
        ctx: Context<CreateToken>,
        token_name: String,
        token_symbol: String,
        token_uri: String,
    ) -> Result<()> {
        ctx.accounts
            .create_token(token_name, token_symbol, token_uri)
    }

    pub fn mint_token(ctx: Context<MintToken>, amount: u64) -> Result<()> {
        ctx.accounts.mint_token(amount)
    }

    pub fn transfer_tokens(ctx: Context<TransferToken>, amount: u64) -> Result<()> {
        ctx.accounts.transfer_tokens(amount)
    }
}
