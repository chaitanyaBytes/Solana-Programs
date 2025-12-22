use crate::state::FavouritesAccount;
use pinocchio::{
    account_info::AccountInfo,
    instruction::Signer,
    program_error::ProgramError,
    pubkey::{find_program_address, Pubkey},
    seeds,
    sysvars::{rent::Rent, Sysvar},
    ProgramResult,
};
use pinocchio_log::log;
use pinocchio_system::instructions::CreateAccount;

pub struct CreatePdaInstruction<'a> {
    pub number: u64,
    pub color: &'a [u8],
    pub hobbies: &'a [u8],
}

pub enum FavouriteInstruction<'a> {
    CreatePda(CreatePdaInstruction<'a>),
    GetPda,
}

impl<'a> FavouriteInstruction<'a> {
    pub fn unpack<'b>(input: &'b [u8]) -> Result<FavouriteInstruction<'b>, ProgramError> {
        let (&instrcution_disc, rest) = input
            .split_first()
            .ok_or(ProgramError::InvalidInstructionData)?;

        Ok(match instrcution_disc {
            0 => {
                let mut data = rest;

                if data.len() < 8 {
                    return Err(ProgramError::InvalidInstructionData);
                }
                let (num_bytes, rest) = data.split_at(8);
                let number = u64::from_le_bytes(num_bytes.try_into().unwrap());

                data = rest;
                if data.len() < 4 {
                    return Err(ProgramError::InvalidInstructionData);
                }
                let (len_bytes, rest) = data.split_at(4);
                let color_len = u32::from_le_bytes(len_bytes.try_into().unwrap()) as usize;

                if rest.len() < color_len {
                    return Err(ProgramError::InvalidInstructionData);
                }
                let (color_bytes, rest) = rest.split_at(color_len);

                FavouriteInstruction::CreatePda(CreatePdaInstruction {
                    number,
                    color: color_bytes,
                    hobbies: rest,
                })
            }
            1 => FavouriteInstruction::GetPda,
            _ => return Err(ProgramError::InvalidInstructionData),
        })
    }
}

pub fn create_pda(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction: CreatePdaInstruction<'_>,
) -> ProgramResult {
    let [user, favourites_account, _system_program] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    let (favourites_pubkey, bump) =
        find_program_address(&[b"fav", user.key().as_ref()], program_id);

    if favourites_pubkey != *favourites_account.key() {
        return Err(ProgramError::IncorrectProgramId);
    }

    if !favourites_account.data_is_empty() {
        return Err(ProgramError::AccountAlreadyInitialized);
    }

    let favourites_state = FavouritesAccount {
        user: *user.key(),
        number: instruction.number,
        color: instruction.color,
        hobbies: instruction.hobbies,
    };

    let account_space = favourites_state.serialized_size();
    let required_lamports = Rent::get()?.minimum_balance(account_space);

    let pda_ref = [bump];
    let seeds = seeds!(b"fav", user.key().as_ref(), &pda_ref);
    let signers = Signer::from(&seeds);

    CreateAccount {
        from: user,
        to: favourites_account,
        owner: program_id,
        space: account_space as u64,
        lamports: required_lamports,
    }
    .invoke_signed(&[signers])?;

    let mut account_data = favourites_account.try_borrow_mut_data()?;
    favourites_state.serialize(&mut account_data)?;

    log!(
        "Favourites PDA created: user={}, number={}, color_len={}, hobbies_len={}",
        user.key(),
        instruction.number,
        instruction.color.len(),
        instruction.hobbies.len()
    );

    Ok(())
}

pub fn get_pda(program_id: &Pubkey, accounts: &[AccountInfo]) -> ProgramResult {
    let [user, favourites_account] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    let (favourites_pubkey, _) = find_program_address(&[b"fav", user.key().as_ref()], program_id);

    if favourites_pubkey != *favourites_account.key() {
        return Err(ProgramError::IncorrectProgramId);
    }

    let account_data = favourites_account.try_borrow_data()?;
    let favourites = FavouritesAccount::deserialize(&account_data)?;

    if favourites.user != *user.key() {
        return Err(ProgramError::InvalidAccountData);
    }

    log!(
        "Favourites retrieved: user={}, number={}, color_len={}, hobbies_len={}",
        user.key(),
        favourites.number,
        favourites.color.len(),
        favourites.hobbies.len()
    );

    Ok(())
}
