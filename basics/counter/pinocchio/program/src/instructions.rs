use pinocchio::program_error::ProgramError;

pub struct InitializeInstruction {
    pub initial_value: u64,
}

pub enum CounterInstruction {
    InitializeCounter(InitializeInstruction),
    IncrementCounter,
}

impl CounterInstruction {
    pub fn unpack(input: &[u8]) -> Result<Self, ProgramError> {
        let (&instruction_discriminant, instruction_data_inner) = input
            .split_first()
            .ok_or(ProgramError::InvalidInstructionData)?;

        Ok(match instruction_discriminant {
            0 => {
                let (initial_value, _rest) = Self::unpack_u64(instruction_data_inner)?;
                Self::InitializeCounter(InitializeInstruction { initial_value })
            }
            1 => Self::IncrementCounter,
            _ => return Err(ProgramError::InvalidInstructionData),
        })
    }

    pub fn unpack_u64(input: &[u8]) -> Result<(u64, &[u8]), ProgramError> {
        if input.len() >= 8 {
            let (amount, rest) = input.split_at(8);
            let amount = amount
                .get(..8)
                .and_then(|slice| slice.try_into().ok())
                .map(u64::from_le_bytes)
                .ok_or(ProgramError::InvalidInstructionData)?;

            Ok((amount, rest))
        } else {
            Err(ProgramError::InvalidInstructionData.into())
        }
    }
}
