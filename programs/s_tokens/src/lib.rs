use anchor_lang::prelude::*;

declare_id!("J2dBymxwj2fUJWKXvBYpbaQC3PkgiL2V5sDmq994GgcH");

pub mod instructions;
pub mod state;
pub mod events;

pub use instructions::*;
pub use state::*;
pub use events::*;

#[program]
pub mod s_tokens {
    use super::*;

    pub fn make(
        ctx: Context<Make>,
        seed: u64,
        sol_amount: u64,
        receive_amount: u64,
    ) -> Result<()> {
        ctx.accounts.deposit_sol(sol_amount)?;
        ctx.accounts.init_s_tokens(seed, sol_amount, receive_amount, &ctx.bumps)?;

        emit!(MakeEvent {
            maker: ctx.accounts.maker.key(),
            mint_b: ctx.accounts.mint_b.key(),
            sol_amount,
            receive_amount,
        });

        Ok(())
    }

    pub fn refund(ctx: Context<Refund>) -> Result<()> {
        let sol_amount = ctx.accounts.s_tokens.sol_amount;
        ctx.accounts.refund_sol()?;

        emit!(RefundEvent {
            maker: ctx.accounts.maker.key(),
            sol_amount,
        });

        Ok(())
    }

    pub fn take(ctx: Context<Take>) -> Result<()> {
        let sol_amount = ctx.accounts.s_tokens.sol_amount;
        let receive_amount = ctx.accounts.s_tokens.receive_amount;

        ctx.accounts.transfer_token_to_maker()?;
        ctx.accounts.release_sol_to_taker()?;

        emit!(TakeEvent {
            maker: ctx.accounts.maker.key(),
            taker: ctx.accounts.taker.key(),
            mint_b: ctx.accounts.mint_b.key(),
            sol_amount,
            receive_amount,
        });

        Ok(())
    }
}
