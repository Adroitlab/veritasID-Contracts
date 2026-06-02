#![no_std]

mod errors;
mod roles;

use soroban_sdk::{Address, Env, Symbol};
use crate::errors::AccessControlError;
use crate::roles::ISSUER_ROLE;

pub struct AccessControl;

#[soroban_sdk::contractimpl]
impl AccessControl {
    pub fn grant_issuer(env: Env, account: Address) -> Result<(), AccessControlError> {
        // pseudo: only admin can grant issuer role
        Ok(())
    }

    pub fn revoke_issuer(env: Env, account: Address) -> Result<(), AccessControlError> {
        // pseudo: only admin can revoke issuer role
        Ok(())
    }

    pub fn is_issuer(env: Env, account: Address) -> bool {
        // pseudo: read role membership from storage
        false
    }

    pub fn pause(env: Env) -> Result<(), AccessControlError> {
        // pseudo: emergency pause gating for the protocol
        Ok(())
    }
}
