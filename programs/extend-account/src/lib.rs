pub mod context;
pub mod state;

use anchor_lang::prelude::*;
use crate::context::*;
use crate::state::{Position, MAX_BIN_PER_POSITION};

#[error_code]
pub enum ErrorCode {
    #[msg("Account data is smaller than expected base length")] 
    AccountDataCorrupted,
}

declare_id!("3EFXA5s2uFo5Bc3WqoEQJFLRqKVpNcmkSPYVqHZij7Vh");

#[program]
pub mod extend_account {
    use super::*;

    // Create a new Position account and initialize its fields
    pub fn create_position(
        ctx: Context<CreatePosition>,
        pair: Pubkey,
        position_mint: Pubkey,
        lower_bin_id: u32,
        upper_bin_id: u32,
    ) -> Result<()> {
        let mut position = ctx.accounts.position.load_init()?;
        position.pair = pair;
        position.position_mint = position_mint;
        position.liquidity_shares = [0u128; MAX_BIN_PER_POSITION as usize];
        position.lower_bin_id = lower_bin_id;
        position.upper_bin_id = upper_bin_id;
        Ok(())
    }
    pub fn add_data_to_position(
        ctx: Context<AddDataToPosition>,
        data: u128,
    ) -> Result<()> {
        let ai = ctx.accounts.position.to_account_info();
        let total_len = ai.data_len();
        let base_len = Position::LEN;
        require!(total_len >= base_len + 16, ErrorCode::AccountDataCorrupted);

        let mut data_mut = ai.try_borrow_mut_data()?;
        let start = total_len - 16;
        data_mut[start..start + 16].copy_from_slice(&data.to_le_bytes());

        Ok(())
    }
}