use soroban_sdk::contracterror;

#[contracterror]
pub enum ContractError {
    #[msg("Credential not found")]
    NotFound,
    #[msg("Unauthorized")]
    Unauthorized,
    #[msg("Invalid input")]
    InvalidInput,
}
