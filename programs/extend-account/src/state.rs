use anchor_lang::prelude::*;

// Maximum number of bins a position can track. Adjust as needed for your app.
pub const MAX_BIN_PER_POSITION: u32 = 2048;

// Anchor account that stores a Position (zero-copy)
// Note: zero_copy uses bytemuck internally for Pod/Zeroable guarantees
#[account(zero_copy)]
#[repr(C)]
pub struct Position {
    pub pair: Pubkey,
    pub position_mint: Pubkey,

    pub liquidity_shares: [u128; MAX_BIN_PER_POSITION as usize],

    pub lower_bin_id: u32,
    pub upper_bin_id: u32,

    // Reserved bytes for future extensions and alignment
    _space: [u8; 8],
}

// Helper to compute account size for initialization
impl Position {
    // Discriminator (8) + 2*Pubkey (64) + u128 array (16 * MAX_BIN_PER_POSITION)
    // + 2*u32 (8) + reserved (8)
    pub const LEN: usize = 8
        + 64
        + 64
        + (16 * (MAX_BIN_PER_POSITION as usize))
        + 8
        + 8;
}