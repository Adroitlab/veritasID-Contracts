# Credential Registry

This crate implements the VeritasID `CredentialRegistry` Soroban contract.

Responsibilities:
- Issue and revoke non-transferable contribution credentials
- Query credential state by holder, ID, and contribution type
- Compute cumulative reputation score per contributor
- Emit events when credentials are issued or revoked
