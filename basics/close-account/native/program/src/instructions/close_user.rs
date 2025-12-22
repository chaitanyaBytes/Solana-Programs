use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint::ProgramResult,
    pubkey::Pubkey,
    rent::Rent,
    sysvar::Sysvar,
};

pub fn close_user(_program_id: &Pubkey, accounts: &[AccountInfo]) -> ProgramResult {
    let accounts_iter = &mut accounts.iter();
    let user = next_account_info(accounts_iter)?;
    let user_state_pda = next_account_info(accounts_iter)?;
    let system_program = next_account_info(accounts_iter)?;

    let account_space = 0usize;
    let lamports_required = (Rent::get()?).minimum_balance(account_space);

    let diff = user_state_pda.lamports() - lamports_required;

    **user_state_pda.lamports.borrow_mut() -= diff;
    **user.lamports.borrow_mut() += diff;

    // Realloc the account to zero
    user_state_pda.resize(account_space)?;

    // Assign the account to the System Program
    user_state_pda.assign(system_program.key);

    Ok(())
}
