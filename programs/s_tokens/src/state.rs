use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct S_Tokens{
    pub seed: u64,
    pub maker: Pubkey,
    pub mint_b: Pubkey,          // The token the maker wants in return
    pub sol_amount: u64,         // Lamports the maker deposited
    pub receive_amount: u64,     // Token amount the maker wants to receive
    pub bump: u8,
}