use pinocchio::program_error::ProgramError;
use pinocchio::pubkey::Pubkey;

pub struct FavouritesAccount<'a> {
    pub user: Pubkey,
    pub number: u64,
    pub color: &'a [u8],
    pub hobbies: &'a [u8],
}

impl<'a> FavouritesAccount<'a> {
    pub fn serialized_size(&self) -> usize {
        32 + 8 + 4 + self.color.len() + self.hobbies.len()
    }

    pub fn serialize(&self, buffer: &mut [u8]) -> Result<(), ProgramError> {
        let required_size = self.serialized_size();
        if buffer.len() < required_size {
            return Err(ProgramError::InvalidAccountData);
        }

        // Write user (32 bytes)
        buffer[..32].copy_from_slice(self.user.as_ref());

        // Write number (8 bytes)
        buffer[32..40].copy_from_slice(&self.number.to_le_bytes());

        // Write color length (4 bytes) + color bytes
        let color_len = self.color.len() as u32;
        buffer[40..44].copy_from_slice(&color_len.to_le_bytes());
        buffer[44..44 + self.color.len()].copy_from_slice(self.color);

        // Write hobbies length (4 bytes) + hobbies bytes
        let hobbies_offset = 44 + self.color.len();
        // let hobbies_len = self.hobbies.len() as u32;
        // buffer[hobbies_offset..hobbies_offset + 4].copy_from_slice(&hobbies_len.to_le_bytes());
        buffer[hobbies_offset..hobbies_offset + self.hobbies.len()].copy_from_slice(self.hobbies);

        Ok(())
    }

    pub fn deserialize(data: &'a [u8]) -> Result<Self, ProgramError> {
        if data.len() < 44 {
            return Err(ProgramError::InvalidAccountData);
        }

        // Read user (32 bytes)
        let user_bytes: [u8; 32] = data[..32]
            .try_into()
            .map_err(|_| ProgramError::InvalidAccountData)?;
        let user =
            Pubkey::try_from(&user_bytes[..]).map_err(|_| ProgramError::InvalidAccountData)?;

        // Read number (8 bytes)
        let number_bytes: [u8; 8] = data[32..40]
            .try_into()
            .map_err(|_| ProgramError::InvalidAccountData)?;
        let number = u64::from_le_bytes(number_bytes);

        // Read color length (4 bytes) + color bytes
        let color_len_bytes: [u8; 4] = data[40..44]
            .try_into()
            .map_err(|_| ProgramError::InvalidAccountData)?;
        let color_len = u32::from_le_bytes(color_len_bytes) as usize;

        if data.len() < 44 + color_len {
            return Err(ProgramError::InvalidAccountData);
        }
        let color = &data[44..44 + color_len];

        // Read hobbies length (4 bytes) + hobbies bytes
        let hobbies_offset = 44 + color_len;
        // if data.len() < hobbies_offset + 4 {
        //     return Err(ProgramError::InvalidAccountData);
        // }
        // let hobbies_len_bytes: [u8; 4] = data[hobbies_offset..hobbies_offset + 4]
        //     .try_into()
        //     .map_err(|_| ProgramError::InvalidAccountData)?;
        // let hobbies_len = u32::from_le_bytes(hobbies_len_bytes) as usize;

        if data.len() < hobbies_offset {
            return Err(ProgramError::InvalidAccountData);
        }
        let hobbies = &data[hobbies_offset..];

        Ok(FavouritesAccount {
            user,
            number,
            color,
            hobbies,
        })
    }
}
