use anchor_lang::prelude::*;
pub mod state;

use state::*;

declare_id!("7xuVqu4pphQRceWQ1ooCsFFdmPmszecEiZkLi8gojvfE");

#[program]
pub mod anchor {
    use super::*;

    pub fn set_favorites(
        ctx: Context<SetFavourites>,
        number: u64,
        color: String,
        hobbies: Vec<String>,
    ) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);

        let user_pubkey = ctx.accounts.user.key();
        msg!(
            "User {user_pubkey}'s favorite number is {number}, favorite color is: {color}, and their hobbies are {hobbies:?}",
        );

        ctx.accounts.favourites.set_inner(Favourites {
            user: user_pubkey,
            number,
            color,
            hobbies,
            bump: ctx.bumps.favourites,
        });

        Ok(())
    }

    pub fn get_favourites(ctx: Context<GetFavourites>) -> Result<()> {
        emit!(FavouriteEvent {
            user: ctx.accounts.user.key(),
            number: ctx.accounts.favourites.number,
            color: ctx.accounts.favourites.color.clone(),
            hobbies: ctx.accounts.favourites.hobbies.clone()
        });

        Ok(())
    }
}

#[derive(Accounts)]
pub struct SetFavourites<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        init_if_needed,
        payer = user,
        space = 8 + Favourites::INIT_SPACE,
        seeds = [b"fav", user.key().as_ref()],
        bump
    )]
    pub favourites: Account<'info, Favourites>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct GetFavourites<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        mut,
        has_one = user,
        seeds = [b"fav", user.key().as_ref()],
        bump = favourites.bump
    )]
    pub favourites: Account<'info, Favourites>,
}

#[error_code]
pub enum FavouritesError {
    #[msg("Only user can see their favourites")]
    UnauthorisedUser,
}

#[event]
pub struct FavouriteEvent {
    user: Pubkey,
    number: u64,
    color: String,
    hobbies: Vec<String>,
}
