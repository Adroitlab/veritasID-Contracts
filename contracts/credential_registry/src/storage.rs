use soroban_sdk::{Address, BytesN, Env, Symbol};

use super::errors::ContractError;

#[derive(Clone)]
pub struct Credential {
    pub id: u64,
    pub recipient: Address,
    pub contribution_type: Symbol,
    pub repository: String,
    pub contribution_ref: String,
    pub impact_score: u32,
    pub vc_payload_hash: BytesN<32>,
    pub issued_at: u64,
    pub revoked: bool,
    pub revoked_at: Option<u64>,
    pub revocation_reason: Option<String>,
}

pub fn next_credential_id(env: &Env) -> Result<u64, ContractError> {
    // pseudo: read counter from storage, increment and persist
    Ok(1)
}

pub fn save_credential(env: &Env, credential: &Credential) {
    // pseudo: persist credential fields into ledger storage
}

pub fn load_credential(env: &Env, credential_id: u64) -> Result<Credential, ContractError> {
    // pseudo: load credential record from ledger storage, return error if missing
    Err(ContractError::NotFound)
}
