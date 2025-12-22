pub mod error;
pub mod instructions;
pub mod processor;
pub mod state;

use processor::*;

use solana_program::{declare_id, entrypoint};

declare_id!("5ADaPQou3MKP53tRoujp7mapR45E3ofCD9cu6K75V26X");

entrypoint!(process_instruction);
