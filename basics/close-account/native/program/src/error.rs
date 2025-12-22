use solana_program::program_error::ProgramError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum UserError {
    #[error("Instruction deserialization failed")]
    InstructionDecodeFailed,

    #[error("Account data length is zero")]
    ZeroDataLen,

    #[error("Account data too small")]
    DataTooSmall,

    #[error("Account owner mismatch")]
    OwnerMismatch,

    #[error("Serialization failed afafa")]
    SerializationFailed,
}

impl From<UserError> for ProgramError {
    fn from(e: UserError) -> Self {
        ProgramError::Custom(e as u32)
    }
}
