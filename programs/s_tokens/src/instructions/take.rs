use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{transfer_checked, Mint, TokenAccount, TokenInterface, TransferChecked},
};

use crate::state::S_Tokens;

#[derive(Accounts)]
pub struct Take<'info> {
    #[account(mut)]
    pub maker: SystemAccount<'info>,

    #[account(mut)]
    pub taker: Signer<'info>,

    // The token mint the maker wants
    #[account(
        mint::token_program = token_program
    )]
    pub mint_b: InterfaceAccount<'info, Mint>,

    // Taker's token account (they send token_b to maker)
    #[account(
        mut,
        associated_token::mint = mint_b,
        associated_token::authority = taker,
        associated_token::token_program = token_program
    )]
    pub taker_ata_b: InterfaceAccount<'info, TokenAccount>,

    // Maker receives token_b here
    #[account(
        init_if_needed,
        payer = taker,
        associated_token::mint = mint_b,
        associated_token::authority = maker,
        associated_token::token_program = token_program
    )]
    pub maker_ata_b: Box<InterfaceAccount<'info, TokenAccount>>,

    #[account(
        mut,
        close = maker,             
        has_one = maker,
        has_one = mint_b,
        seeds = [b"s_tokens", maker.key().as_ref(), s_tokens.seed.to_le_bytes().as_ref()],
        bump = s_tokens.bump,
    )]
    pub s_tokens: Account<'info, S_Tokens>,

    pub associated_token_program: Program<'info, AssociatedToken>,
    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

impl<'info> Take<'info> {
    /// Taker sends token_b to maker
    pub fn transfer_token_to_maker(&mut self) -> Result<()> {
        let transfer_accounts = TransferChecked {
            from: self.taker_ata_b.to_account_info(),
            mint: self.mint_b.to_account_info(),
            to: self.maker_ata_b.to_account_info(),
            authority: self.taker.to_account_info(),
        };
        let cpi_ctx = CpiContext::new(self.token_program.to_account_info(), transfer_accounts);
        transfer_checked(cpi_ctx, self.s_tokens.receive_amount, self.mint_b.decimals)
    }

    pub fn release_sol_to_taker(&mut self) -> Result<()> {
        let sol_amount = self.s_tokens.sol_amount;

        **self.s_tokens.to_account_info().try_borrow_mut_lamports()? -= sol_amount;
        **self.taker.to_account_info().try_borrow_mut_lamports()? += sol_amount;

        Ok(())
    }
}