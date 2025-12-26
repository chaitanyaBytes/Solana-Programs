use borsh::BorshSerialize;
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint::ProgramResult,
    program::invoke,
    pubkey::Pubkey,
    rent::Rent,
    system_instruction::create_account,
    sysvar::Sysvar,
};

use crate::address_info::AddressInfo;

pub fn create_address_info(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    address_data: AddressInfo,
) -> ProgramResult {
    let account_iter = &mut accounts.iter();
    let payer = next_account_info(account_iter).unwrap();
    let address_account = next_account_info(account_iter).unwrap();
    let sytem_program = next_account_info(account_iter).unwrap();

    let account_space = borsh::to_vec(&address_data)?.len();
    let lamports_required = Rent::get()?.minimum_balance(account_space);

    invoke(
        &create_account(
            payer.key,
            address_account.key,
            lamports_required,
            account_space as u64,
            program_id,
        ),
        &[
            payer.clone(),
            address_account.clone(),
            sytem_program.clone(),
        ],
    )?;

    let mut account_data = address_account.data.borrow_mut();
    address_data.serialize(&mut &mut account_data[..])?;

    Ok(())
}
