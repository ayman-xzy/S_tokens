use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenInterface};

use crate::state::S_Tokens;

#[derive(Accounts)]
#[instruction(seed: u64)]
pub struct Make<'info> {
    #[account(mut)]
    pub maker: Signer<'info>,

    // The token the maker wants to receive
    #[account(
        mint::token_program = token_program
    )]
    pub mint_b: InterfaceAccount<'info, Mint>,

    #[account(
        init,
        payer = maker,
        seeds = [b"s_tokens", maker.key().as_ref(), seed.to_le_bytes().as_ref()],
        bump,
        space = 8 + S_Tokens::INIT_SPACE
    )]
    pub s_tokens: Account<'info, S_Tokens>,

    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

impl<'info> Make<'info> {
    pub fn init_s_tokens(
        &mut self,
        seed: u64,
        sol_amount: u64,
        receive_amount: u64,
        bumps: &MakeBumps,
    ) -> Result<()> {
        self.s_tokens.set_inner(S_Tokens {
            seed,
            maker: self.maker.key(),
            mint_b: self.mint_b.key(),
            sol_amount,
            receive_amount,
            bump: bumps.s_tokens,
        });
        Ok(())
    }

    pub fn deposit_sol(&mut self, sol_amount: u64) -> Result<()> {
        let ix = anchor_lang::solana_program::system_instruction::transfer(
            self.maker.key,
            &self.s_tokens.key(),
            sol_amount,
        );
        anchor_lang::solana_program::program::invoke(
            &ix,
            &[
                self.maker.to_account_info(),
                self.s_tokens.to_account_info(),
                self.system_program.to_account_info(),
            ],
        )?;
        Ok(())
    }
}