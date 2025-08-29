use solana_program::{
    program_error::ProgramError,
    instruction::InstructionError,
};
use thiserror::Error;

#[derive(Error, Debug, Copy, Clone, PartialEq, Eq)]
pub enum ThroneError {
    #[error("Starting price exceeds maximum allowed")]
    InvalidStartingPrice,
    #[error("Commission basis points out of allowed range")]
    InvalidCommission,
    #[error("Curse duration out of allowed range")]
    InvalidCurseDuration,
    #[error("Price adjustment percent out of allowed range")]
    InvalidPriceAdjustPercent,

    #[error("The throne creator is not allowed to claim their own throne")]
    CreatorCannotClaim,
    #[error("The claimant is already the current monarch")]
    ClaimerAlreadyMonarch,
}

impl From<ThroneError> for ProgramError {
    fn from(e: ThroneError) -> Self {
        ProgramError::Custom(e as u32)
    }
}

impl From<ThroneError> for InstructionError {
    fn from(e: ThroneError) -> Self {
        InstructionError::Custom(e as u32)
    }
}
