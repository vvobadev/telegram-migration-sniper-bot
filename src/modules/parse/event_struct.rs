use borsh::BorshDeserialize;
use solana_sdk::pubkey::Pubkey;

#[derive(Debug, Clone, BorshDeserialize)]
pub struct BudgetComputeUnitLimit{
    pub unit: u32
}

#[derive(Debug, Clone, BorshDeserialize)]
pub struct BudgetComputeUnitPrice{
    pub micro_lamports: u64
}

#[derive(Debug, Clone)]
pub struct MintMetaData{
    pub uri: String,
    pub symbol: String,
    pub token_version: TokenVersion
}

#[derive(Debug, Clone)]
pub struct BuyData{
    pub accounts: BuyInstructionAccounts,
    pub data: BuyInstructionData
}

#[derive(Debug, Clone)]
pub struct SellData{
    pub accounts: SellInstructionAccounts,
    pub data: SellInstructionData
}

#[derive(Debug, Clone, BorshDeserialize)]
pub struct MintEvent {
    pub name: String,
    pub symbol: String,
    pub uri: String,
    pub mint: Pubkey,
    pub bonding_curve: Pubkey,
    pub user: Pubkey,
    pub creator: Pubkey,
    pub timestamp: i64,
    pub virtual_token_reserves: u64,
    pub virtual_sol_reserves: u64,
    pub real_token_reserves: u64,
    pub token_total_supply: u64,
}

#[derive(Debug, Clone, BorshDeserialize)]
pub struct MintInstructionData {
    pub name: String,
    pub symbol: String,
    pub uri: String,
    pub creator: Pubkey,
}

#[derive(Debug, Clone)]
pub struct MintInstructionAccounts {
    pub mint: Pubkey,
    pub bonding_curve: Pubkey,
    pub associated_bonding_curve: Pubkey,
    pub user: Pubkey,
    pub creator: Pubkey
}

#[derive(Debug, Clone, BorshDeserialize)]
pub struct TradeEvent {
    pub mint: Pubkey,
    pub sol_amount: u64,
    pub token_amount: u64,
    pub is_buy: bool,
    pub user: Pubkey,
    pub timestamp: i64,
    pub virtual_sol_reserves: u64,
    pub virtual_token_reserves: u64,
    pub real_sol_reserves: u64,
    pub real_token_reserves: u64,
    pub fee_recipient: Pubkey,
    pub fee_basis_points: u64,
    pub fee: u64,
    pub creator: Pubkey,
    pub creator_fee_basis_points: u64,
    pub creator_fee: u64,
}
#[derive(Debug, Clone)]
pub struct BuyEvent {
    pub mint: Pubkey,
    pub sol_amount: u64,
    pub token_amount: u64,
    pub user: Pubkey,
    pub timestamp: i64,
    pub virtual_sol_reserves: u64,
    pub virtual_token_reserves: u64,
    pub real_sol_reserves: u64,
    pub real_token_reserves: u64,
    pub fee_recipient: Pubkey,
    pub fee_basis_points: u64,
    pub fee: u64,
    pub creator: Pubkey,
    pub creator_fee_basis_points: u64,
    pub creator_fee: u64,
}

#[derive(Debug, Clone, BorshDeserialize)]
pub struct BuyInstructionData {
    pub amount: u64,
    pub max_sol_cost: u64,
}

#[derive(Debug, Clone)]
pub struct BuyInstructionAccounts {
    pub fee_recipient: Pubkey,
    pub mint: Pubkey,
    pub bonding_curve: Pubkey,
    pub associated_bonding_curve: Pubkey,
    pub user: Pubkey,
    pub token_program: Pubkey,
    pub creator_vault: Pubkey,
}

#[derive(Debug, Clone)]
pub struct SellEvent {
    pub mint: Pubkey,
    pub sol_amount: u64,
    pub token_amount: u64,
    pub user: Pubkey,
    pub timestamp: i64,
    pub virtual_sol_reserves: u64,
    pub virtual_token_reserves: u64,
    pub real_sol_reserves: u64,
    pub real_token_reserves: u64,
    pub fee_recipient: Pubkey,
    pub fee_basis_points: u64,
    pub fee: u64,
    pub creator: Pubkey,
    pub creator_fee_basis_points: u64,
    pub creator_fee: u64,
}

#[derive(Debug, Clone, BorshDeserialize)]
pub struct SellInstructionData {
    pub amount: u64,
    pub min_sol_output: u64,
}

#[derive(Debug, Clone)]
pub struct SellInstructionAccounts {
    pub mint: Pubkey,
    pub user: Pubkey,
}

#[derive(Debug, Clone, PartialEq, PartialOrd, Copy)]
pub enum TokenVersion {
    V1,
    V2,
}