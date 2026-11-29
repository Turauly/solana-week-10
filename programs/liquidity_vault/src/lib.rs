//! Liquidity Vault — учебный DeFi-vault на Solana (недели 8–14).
//!
//! Пользователи вносят токены и получают share-токены (долю в «котле»).
use anchor_lang::prelude::*;

pub mod errors;
pub mod instructions;
pub mod math;
pub mod state;

use instructions::*;

declare_id!("BtVPg6QESSwC4MBzWLYmwQsqK9ux4isyypX2RboUDuer");

#[program]
pub mod liquidity_vault {
    use super::*;

    // ── Неделя 8: каркас ──
    pub fn initialize_vault(ctx: Context<InitializeVault>) -> Result<()> {
        instructions::initialize_vault::handler(ctx)
    }

    pub fn open_user_account(ctx: Context<OpenUserAccount>) -> Result<()> {
        instructions::open_user_account::handler(ctx)
    }

    // ── Неделя 9: депозит ──
    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        instructions::deposit::handler(ctx, amount)
    }

    // ── Неделя 10: вывод ──
    pub fn withdraw(ctx: Context<Withdraw>, shares: u64) -> Result<()> {
        instructions::withdraw::handler(ctx, shares)
    }

}
