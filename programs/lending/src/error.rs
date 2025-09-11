use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Insufficient funds.")]
    InsufficientFunds,
    #[msg("Borrow amount exceeds maximum allowable LTV.")]
    OverBorrowableAmount,
    #[msg("Repay amount exceeds borrowed amount.")]
    OverRepay,
    #[msg("User account is not undercollateralized.")]
    NotUnderCollateralized,
}