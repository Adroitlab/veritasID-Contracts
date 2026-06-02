#![no_std]

mod errors;
mod storage;

use soroban_sdk::{Address, BytesN, Env};
use crate::errors::VCRegistryError;
use crate::storage::{save_hash_mapping, lookup_credential_id};

pub struct VCRegistry;

#[soroban_sdk::contractimpl]
impl VCRegistry {
    pub fn register_vc_hash(
        env: Env,
        credential_id: u64,
        vc_payload_hash: BytesN<32>,
    ) -> Result<(), VCRegistryError> {
        // pseudo: store mapping from hash to credential id for later lookup
        save_hash_mapping(&env, &vc_payload_hash, credential_id);
        Ok(())
    }

    pub fn get_credential_id_by_hash(
        env: Env,
        vc_payload_hash: BytesN<32>,
    ) -> Result<u64, VCRegistryError> {
        lookup_credential_id(&env, &vc_payload_hash)
    }
}
