use anchor_lang::prelude::*;

#[event]
pub struct MakeEvent {
    pub maker: Pubkey,
    pub mint_b: Pubkey,
    pub sol_amount: u64,
    pub receive_amount: u64,
}

#[event]
pub struct TakeEvent {
    pub maker: Pubkey,
    pub taker: Pubkey,
    pub mint_b: Pubkey,
    pub sol_amount: u64,
    pub receive_amount: u64,
}

#[event]
pub struct RefundEvent {
    pub maker: Pubkey,
    pub sol_amount: u64,
}