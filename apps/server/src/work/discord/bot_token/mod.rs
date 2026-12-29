//! One running office on this computer for each bot token: the first office to start holds the token's
//! lock in the person's home, and another one that starts meanwhile stays off Discord for its run.

pub mod constants;
pub mod forget_taken_bot;
pub mod stay_off_taken_bot;
pub mod take_token;
pub mod token_files;
pub mod token_holder;
pub mod token_lock;
