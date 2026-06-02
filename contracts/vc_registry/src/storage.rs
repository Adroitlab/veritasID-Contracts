use soroban_sdk::{BytesN, Env};
use super::errors::VCRegistryError;

pub fn save_hash_mapping(env: &Env, vc_payload_hash: &BytesN<32>, credential_id: u64) {
    // pseudo: write mapping from VC payload hash to credential id
}

pub fn lookup_credential_id(env: &Env, vc_payload_hash: &BytesN<32>) -> Result<u64, VCRegistryError> {
    // pseudo: read mapping from storage and return an error if missing
    Err(VCRegistryError::NotFound)
}
