use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct User {
    pub owner: Pubkey,
    pub deposited_sol: u64,
    pub deposited_sol_shares: u64, // shares represent your stake in the pool. the lender mints shares to the user when they deposit and burns them when they withdraw. if the pool grows (e.g., through interest payments), each share is worth more underlying asset.
    pub borrowed_sol: u64,
    pub borrowed_sol_shares: u64,
    pub deposited_usdc: u64,
    pub deposited_usdc_shares: u64,
    pub borrowed_usdc: u64,
    pub borrowed_usdc_shares: u64,
    pub usdc_address: Pubkey,
    pub last_updated: i64,
    pub last_updated_borrowed: i64,
}

#[account]
#[derive(InitSpace)]
pub struct Bank {
    pub authority: Pubkey,
    pub mint_address: Pubkey,
    pub total_deposits: u64,
    pub total_deposit_shares: u64,
    pub total_borrowed: u64,
    pub total_borrowed_shares: u64,
    pub liquidation_threshold: u64, // the LTV at which a loan is undercollateralized and can be liquidated. e.g. 80% = 8000 / 10000
    pub liquidation_bonus: u64, // % of liquidation that is sent to liquidator as bonus. e.g. 5% = 500 / 10000
    pub liquidation_close_factor: u64,
    pub max_ltv: u64, // loan to value ratio. DeFi loans are overcollateralized by design to protect lender from market volatility. // USDC usually has the highest LTV since it's a stablecoin (~85%) // SOL has a lower LTV since it's more volatile (~50%)
    pub last_updated: i64,
    pub interest_rate: u64,
}