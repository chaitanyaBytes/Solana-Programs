use pinocchio::{
    ProgramResult,
    account_info::AccountInfo,
    default_panic_handler, no_allocator, program_entrypoint,
    pubkey::{self, Pubkey},
};
use pinocchio_log::log;

program_entrypoint!(process_instruction);

no_allocator!();

default_panic_handler!();

pub fn process_instruction(
    prorgam_id: &Pubkey,
    _accounts: &[AccountInfo],
    _instruction_data: &[u8],
) -> ProgramResult {
    log!("Hello from solana progam.");

    pubkey::log(prorgam_id);

    Ok(())
}
