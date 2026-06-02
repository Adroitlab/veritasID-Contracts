#![no_std]

mod errors;
mod events;
mod reputation;
mod storage;

use soroban_sdk::{Address, BytesN, Env, Symbol};
use crate::errors::ContractError;
use crate::storage::{Credential, save_credential, load_credential, next_credential_id};
use crate::events::{emit_issued_event, emit_revoked_event};
use crate::reputation::compute_reputation;

pub struct CredentialRegistry;

#[soroban_sdk::contractimpl]
impl CredentialRegistry {
    pub fn issue_credential(
        env: Env,
        recipient: Address,
        contribution_type: Symbol,
        repository: String,
        contribution_ref: String,
        impact_score: u32,
        vc_payload_hash: BytesN<32>,
    ) -> Result<u64, ContractError> {
        // pseudo: validate issuer role via AccessControl, assign next ID, store credential
        let credential_id = next_credential_id(&env)?;
        let credential = Credential {
            id: credential_id,
            recipient: recipient.clone(),
            contribution_type,
            repository,
            contribution_ref,
            impact_score,
            vc_payload_hash,
            issued_at: env.ledger().timestamp(),
            revoked: false,
            revoked_at: None,
            revocation_reason: None,
        };
        save_credential(&env, &credential);
        emit_issued_event(&env, &credential);
        Ok(credential_id)
    }

    pub fn revoke_credential(
        env: Env,
        credential_id: u64,
        reason: String,
    ) -> Result<(), ContractError> {
        // pseudo: validate issuer role, mark credential revoked, preserve audit trail
        let mut credential = load_credential(&env, credential_id)?;
        credential.revoked = true;
        credential.revoked_at = Some(env.ledger().timestamp());
        credential.revocation_reason = Some(reason.clone());
        save_credential(&env, &credential);
        emit_revoked_event(&env, &credential, reason);
        Ok(())
    }

    pub fn get_credential(env: Env, credential_id: u64) -> Result<Credential, ContractError> {
        load_credential(&env, credential_id)
    }

    pub fn get_reputation(env: Env, recipient: Address) -> u32 {
        compute_reputation(&env, &recipient)
    }
}
