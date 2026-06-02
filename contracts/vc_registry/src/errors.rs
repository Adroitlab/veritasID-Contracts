use soroban_sdk::contracterror;

#[contracterror]
pub enum VCRegistryError {
    #[msg("VC payload hash not found")]
    NotFound,
    #[msg("Invalid VC hash")]
    InvalidHash,
}
