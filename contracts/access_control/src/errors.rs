use soroban_sdk::contracterror;

#[contracterror]
pub enum AccessControlError {
    #[msg("Admin required")]
    AdminRequired,
    #[msg("Issuer role required")]
    IssuerRequired,
    #[msg("Contract is paused")]
    ContractPaused,
    #[msg("Invalid operation")]
    InvalidOperation,
}
