use anchor_lang::prelude::*;

use crate::state::Position;

// Accounts context for creating a Position account
#[derive(Accounts)]
pub struct CreatePosition<'info> {
    #[account(
        init,
        payer = payer,
        space = Position::LEN,
    )]
    pub position: AccountLoader<'info, Position>,

    #[account(mut)]
    pub payer: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct AddDataToPosition<'info> {
    #[account(
        mut,
        realloc = position.to_account_info().data_len() + (16 * 640),
        realloc::payer = payer,
        realloc::zero = false,
    )]
    pub position: AccountLoader<'info, Position>,

    #[account(mut)]
    pub payer: Signer<'info>,

    pub system_program: Program<'info, System>,
}
