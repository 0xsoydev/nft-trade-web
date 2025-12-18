use anchor_lang::prelude::*;

declare_id!("48uLPDx86tB4xiJac1JHzkMD7kvhHWK4wo8XysKPE1Qe");

#[program]
pub mod nft_trade_web {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
