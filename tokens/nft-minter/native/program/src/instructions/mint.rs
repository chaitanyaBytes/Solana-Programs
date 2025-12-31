use mpl_token_metadata::instructions::CreateMasterEditionV3CpiBuilder;
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint::ProgramResult,
    msg,
    program::invoke,
};
use spl_associated_token_account::instruction::create_associated_token_account;
use spl_token::instruction::mint_to;

pub fn mint_token(accounts: &[AccountInfo]) -> ProgramResult {
    let accounts_iter = &mut accounts.iter();

    let payer = next_account_info(accounts_iter)?;
    let mint_account = next_account_info(accounts_iter)?;
    let mint_authority = next_account_info(accounts_iter)?;
    let metadata_account = next_account_info(accounts_iter)?;
    let edition_account = next_account_info(accounts_iter)?;
    let user_token_ata = next_account_info(accounts_iter)?;
    let token_metadata_program = next_account_info(accounts_iter)?;
    let associated_token_program = next_account_info(accounts_iter)?;
    let token_program = next_account_info(accounts_iter)?;
    let rent = next_account_info(accounts_iter)?;
    let system_program = next_account_info(accounts_iter)?;

    if user_token_ata.lamports() == 0 {
        msg!("Creating associated token account for user..");
        invoke(
            &create_associated_token_account(
                payer.key,
                payer.key,
                mint_account.key,
                token_program.key,
            ),
            &[
                payer.clone(),          // 1. Funding address (signer, writable)
                user_token_ata.clone(), // 2. Associated account address (writable)
                payer.clone(),          // 3. Wallet address (readonly)
                mint_account.clone(),   // 4. Token mint address (readonly)
                system_program.clone(), // 5. System program (readonly)
                token_program.clone(),
                associated_token_program.clone(),
            ],
        )?;
    } else {
        msg!("token account already exists");
    }

    msg!("associated token address {}", user_token_ata.key);

    // mint nft to user's wallet
    msg!("minting NFT to user's account");
    invoke(
        &mint_to(
            token_program.key,
            mint_account.key,
            user_token_ata.key,
            mint_authority.key,
            &[&mint_authority.key],
            1,
        )?,
        &[
            mint_authority.clone(),
            mint_account.clone(),
            user_token_ata.clone(),
            token_program.clone(),
        ],
    )?;

    // We can make this a Limited Edition NFT through Metaplex,
    // which will disable minting by setting the Mint & Freeze Authorities to the
    // Edition Account.
    msg!("Creating edition account...");
    msg!("Edition account address: {}", edition_account.key);

    CreateMasterEditionV3CpiBuilder::new(token_metadata_program)
        .edition(edition_account)
        .mint(mint_account)
        .update_authority(mint_authority)
        .mint_authority(mint_authority)
        .payer(payer)
        .metadata(metadata_account)
        .token_program(token_program)
        .system_program(system_program)
        .rent(Some(rent))
        .invoke()?;

    // If we don't use Metaplex Editions, we must disable minting manually
    //
    // -------------------------------------------------------------------
    // msg!("Disabling future minting of this NFT...");
    // invoke(
    //     &set_authority(
    //         &token_program.key,
    //         &mint_account.key,
    //         None,
    //         AuthorityType::MintTokens,
    //         &mint_authority.key,
    //         &[&mint_authority.key],
    //     )?,
    //     &[
    //         mint_account.clone(),
    //         mint_authority.clone(),
    //         token_program.clone(),
    //     ],
    // )?;
    // invoke(
    //     &set_authority(
    //         &token_program.key,
    //         &mint_account.key,
    //         None,
    //         AuthorityType::FreezeAccount,
    //         &mint_authority.key,
    //         &[&mint_authority.key],
    //     )?,
    //     &[
    //         mint_account.clone(),
    //         mint_authority.clone(),
    //         token_program.clone(),
    //     ],
    // )?;

    msg!("NFT minted successfully.");

    Ok(())
}
