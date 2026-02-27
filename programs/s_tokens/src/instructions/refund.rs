use anchor_lang::prelude::*;

use crate::state::S_Tokens;

#[derive(Accounts)]
pub struct Refund<'info> {
    #[account(mut)]
    pub maker: Signer<'info>,

    #[account(
        mut,
        close = maker,
        has_one = maker,
        seeds = [b"s_tokens", maker.key().as_ref(), s_tokens.seed.to_le_bytes().as_ref()],
        bump = s_tokens.bump
    )]
    pub s_tokens: Account<'info, S_Tokens>,

    pub system_program: Program<'info, System>,
}

impl<'info> Refund<'info> {
   
    pub fn refund_sol(&mut self) -> Result<()> {
        let sol_amount = self.s_tokens.sol_amount;

        **self.s_tokens.to_account_info().try_borrow_mut_lamports()? -= sol_amount;
        **self.maker.to_account_info().try_borrow_mut_lamports()? += sol_amount;

        Ok(())
    }
}