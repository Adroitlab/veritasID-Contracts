
# VeritasID — Smart Contracts (Soroban)

> **The immutable trust layer encoding developer reputation on the Stellar network.**

---

## Table of Contents

- [Project Overview](#project-overview)
- [Aim](#aim)
- [Objectives](#objectives)
- [Tech Stack](#tech-stack)
- [Contract Architecture](#contract-architecture)
- [Credential Data Model](#credential-data-model)
- [Project Structure](#project-structure)
- [Getting Started](#getting-started)
- [Environment & Configuration](#environment--configuration)
- [Contract Reference](#contract-reference)
- [Deployment](#deployment)
- [Testing](#testing)
- [Security Considerations](#security-considerations)
- [Contributing](#contributing)
- [License](#license)

---

## Project Overview

The VeritasID smart contract suite is the on-chain foundation of the VeritasID credentialing protocol. Deployed on the Stellar network as Soroban contracts, this layer is responsible for the immutable issuance, storage, and revocation of non-transferable contribution credentials — permanent, tamper-proof attestations that encode a developer's verified open-source contributions directly onto the Stellar ledger.

These contracts implement a sovereign identity primitive: credentials are anchored to the developer's Stellar address, owned by no platform, readable by any application, and verifiable by anyone without requiring trust in a centralised authority. The contract suite conforms to the spirit of the W3C Verifiable Credentials Data Model 2.0, with on-chain storage serving as the root of trust.

---

## Aim

To implement a minimal, gas-efficient, secure, and auditable set of Soroban smart contracts that serve as the immutable credentialing backbone of the VeritasID protocol — establishing Stellar as the settlement and attestation layer for a new class of sovereign developer identity that is owned by contributors, verifiable by anyone, and trusted across the OSS ecosystem.

---

## Objectives

- Implement a credential issuance contract that permanently records non-transferable contribution attestations against Stellar wallet addresses
- Enforce strict role-based access control ensuring only the authorised VeritasID backend issuer keypair may create or revoke credentials
- Store rich credential metadata on-chain including contribution type, repository reference, impact score, W3C VC payload hash, and timestamp
- Implement a transparent revocation mechanism that preserves the revoked credential on-chain with a reason and audit timestamp rather than deleting it
- Expose efficient on-chain queries for credential lookup by contributor address, credential ID, and contribution type
- Emit Soroban contract events on every state-changing operation to support off-chain indexing and real-time frontend updates
- Support a reputation aggregation view that returns a contributor's cumulative impact score derived from their on-chain credential set
- Implement the Soroban contract upgrade pattern to allow protocol improvements without breaking downstream integrations
- Maintain a separate access control contract to decouple identity and permission management from credential logic
- Produce fully reproducible, verifiable WASM builds and comprehensive test coverage across all contract entry points

---

## Tech Stack

### Core Language & Runtime

| Technology | Version | Purpose |
|---|---|---|
| [Rust](https://www.rust-lang.org) | 1.78+ (stable) | Smart contract implementation language |
| [Soroban SDK](https://docs.rs/soroban-sdk) | 21.x | Stellar smart contract development framework |
| [WebAssembly (WASM)](https://webassembly.org) | — | Compiled contract deployment target |

### Stellar Network

| Technology | Purpose |
|---|---|
| [Stellar Testnet](https://developers.stellar.org/network/testnet) | Development and staging deployment |
| [Stellar Mainnet](https://developers.stellar.org/network/mainnet) | Production deployment |
| [Soroban RPC](https://developers.stellar.org/network/soroban-rpc) | Contract invocation and ledger state queries |
| [Stellar Horizon](https://developers.stellar.org/network/horizon) | Event and transaction history monitoring |

### Toolchain

| Technology | Version | Purpose |
|---|---|---|
| [Cargo](https://doc.rust-lang.org/cargo) | latest | Rust package manager and build system |
| [Stellar CLI](https://developers.stellar.org/docs/tools/developer-tools/cli/stellar-cli) | latest | Contract build, deploy, invoke, and simulation |
| [wasm-opt](https://github.com/WebAssembly/binaryen) | latest | WASM binary size optimisation |
| [cargo-audit](https://crates.io/crates/cargo-audit) | latest | Dependency vulnerability scanning |

### Testing

| Technology | Purpose |
|---|---|
| Rust built-in test framework (`cargo test`) | Unit and integration testing |
| [Soroban SDK test utilities](https://docs.rs/soroban-sdk/latest/soroban_sdk/testing) | Simulated ledger environment for contract-level tests |
| [soroban-spec](https://docs.rs/soroban-spec) | Contract interface specification and ABI generation |

### Code Quality

| Technology | Purpose |
|---|---|
| Clippy | Rust linter for idiomatic and safe code |
| rustfmt | Rust code formatter |
| GitHub Actions | CI/CD — build, test, lint, and deploy pipeline |

---

## Contract Architecture

VeritasID deploys three contracts with clearly separated responsibilities:

```
┌────────────────────────────────────────────────────────────────┐
│                  VeritasID Contract Suite                      │
│                                                                │
│  ┌──────────────────────────────────────────────────────┐     │
│  │              CredentialRegistry Contract             │     │
│  │                                                      │     │
│  │  • Issue non-transferable contribution credentials  │     │
│  │  • Revoke credentials with on-chain audit trail     │     │
│  │  • Query credentials by address, ID, or type        │     │
│  │  • Return cumulative reputation score per address   │     │
│  │  • Emit events on all state-changing operations     │     │
│  └───────────────────────┬──────────────────────────────┘     │
│                           │ role check                         │
│  ┌────────────────────────▼─────────────────────────────┐     │
│  │               AccessControl Contract                 │     │
│  │                                                      │     │
│  │  • Manage ISSUER roles (grant / revoke)              │     │
│  │  • Admin ownership and secure transfer              │     │
│  │  • Protocol-wide emergency pause switch             │     │
│  └──────────────────────────────────────────────────────┘     │
│                                                                │
│  ┌──────────────────────────────────────────────────────┐     │
│  │                  VCRegistry Contract                 │     │
│  │                                                      │     │
│  │  • Store W3C VC payload hashes linked to on-chain   │     │
│  │    credential IDs for cross-system interoperability  │     │
│  │  • Enable off-chain VC document verification        │     │
│  │    against the on-chain hash anchor                  │     │
│  └──────────────────────────────────────────────────────┘     │
│                                                                │
│   All contracts are upgradeable via Soroban WASM hash          │
│   upgrade pattern, gated to the admin address.                 │
└────────────────────────────────────────────────────────────────┘
```

---

## Credential Data Model

Each on-chain credential stored in the `CredentialRegistry` contains the following fields:

| Field | Type | Description |
|---|---|---|
| `id` | `u64` | Auto-incrementing unique credential identifier |
| `recipient` | `Address` | Stellar address of the credential holder |
| `contribution_type` | `Symbol` | e.g. `PR_MERGED`, `BUG_FIX`, `SECURITY_AUDIT`, `DOCS`, `REVIEW` |
| `repository` | `String` | Repository reference in `org/repo` format |
| `contribution_ref` | `String` | GitHub PR or issue URL |
| `impact_score` | `u32` | Issuer-assigned impact weight (1–100) |
| `vc_payload_hash` | `BytesN<32>` | SHA-256 hash of the W3C VC JSON document |
| `issued_at` | `u64` | Ledger timestamp of credential issuance |
| `revoked` | `bool` | Revocation status flag |
| `revoked_at` | `Option<u64>` | Ledger timestamp of revocation if applicable |
| `revocation_reason` | `Option<String>` | On-chain reason for revocation |

---

## Project Structure

```
veritasid-contracts/
├── contracts/
│   ├── credential_registry/
│   │   ├── src/
│   │   │   ├── lib.rs              # Contract entry point and public interface
│   │   │   ├── storage.rs          # Ledger storage keys and data structures
│   │   │   ├── reputation.rs       # Cumulative reputation score computation
│   │   │   ├── events.rs           # Soroban event type definitions
│   │   │   └── errors.rs           # Custom contract error codes
│   │   ├── Cargo.toml
│   │   └── README.md
│   ├── access_control/
│   │   ├── src/
│   │   │   ├── lib.rs              # Access control entry point
│   │   │   ├── roles.rs            # Role definitions and authorisation checks
│   │   │   └── errors.rs           # Custom error codes
│   │   ├── Cargo.toml
│   │   └── README.md
│   └── vc_registry/
│       ├── src/
│       │   ├── lib.rs              # VC hash registry entry point
│       │   ├── storage.rs          # Hash-to-credential-ID mapping storage
│       │   └── errors.rs           # Custom error codes
│       ├── Cargo.toml
│       └── README.md
├── scripts/
│   ├── deploy.sh                   # Testnet and mainnet deployment scripts
│   ├── invoke.sh                   # Contract invocation examples
│   └── upgrade.sh                  # WASM upgrade workflow
├── tests/
│   ├── credential_registry_test.rs
│   ├── access_control_test.rs
│   └── vc_registry_test.rs
├── .github/
│   └── workflows/
│       ├── ci.yml                  # Build, lint, and test on every PR
│       └── deploy.yml              # Deploy to testnet on merge to main
├── Cargo.toml                      # Workspace manifest
├── Cargo.lock
├── .env.example
└── stellar.toml                    # Contract metadata and deployed addresses
```

---

## Getting Started

### Prerequisites

- Rust toolchain (stable, 1.78+) installed via [rustup](https://rustup.rs)
- `wasm32-unknown-unknown` compilation target
- Stellar CLI installed
- A funded Stellar testnet keypair — generate via [Stellar Laboratory](https://laboratory.stellar.org)

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Add WASM compilation target
rustup target add wasm32-unknown-unknown

# Install Stellar CLI
cargo install --locked stellar-cli --features opt

# Verify installation
stellar --version
```

### Build

```bash
# Clone the repository
git clone https://github.com/your-org/veritasid-contracts.git
cd veritasid-contracts

# Build all contracts (optimised WASM)
stellar contract build

# Optionally optimise WASM for lower deployment fees
wasm-opt -O3 \
  target/wasm32-unknown-unknown/release/credential_registry.wasm \
  -o target/wasm32-unknown-unknown/release/credential_registry.optimized.wasm
```

---

## Environment & Configuration

```env
# Stellar Network
STELLAR_NETWORK=testnet                             # testnet | mainnet
STELLAR_RPC_URL=https://soroban-testnet.stellar.org
STELLAR_HORIZON_URL=https://horizon-testnet.stellar.org

# Deployer Account
ADMIN_SECRET_KEY=S...                               # Never commit to version control

# Deployed Contract Addresses (populated after deployment)
CREDENTIAL_REGISTRY_CONTRACT_ID=C...
ACCESS_CONTROL_CONTRACT_ID=C...
VC_REGISTRY_CONTRACT_ID=C...
```

> **Security:** Store all secret keys in a secrets manager or CI/CD secret store. Never commit private keys or `.env` files.

---

## Contract Reference

### CredentialRegistry

#### `initialize(admin: Address, access_control: Address)`
One-time initialisation. Sets the admin address and the `AccessControl` contract reference.

#### `issue_credential(recipient: Address, contribution_type: Symbol, repository: String, contribution_ref: String, impact_score: u32, vc_payload_hash: BytesN<32>) → u64`
Issues a new non-transferable credential to a recipient address. Requires `ISSUER` role. Returns the credential ID.

#### `revoke_credential(credential_id: u64, reason: String)`
Revokes a credential by ID with a mandatory on-chain reason. Requires `ISSUER` role. The credential record is preserved with `revoked: true`.

#### `get_credential(credential_id: u64) → Credential`
Returns the full credential struct for a given ID. Panics if not found.

#### `get_credentials_by_address(recipient: Address) → Vec<u64>`
Returns all credential IDs associated with a Stellar address.

#### `get_reputation_score(recipient: Address) → u64`
Returns the cumulative weighted reputation score for an address, derived from the sum of `impact_score` values across all active (non-revoked) credentials.

#### `upgrade(new_wasm_hash: BytesN<32>)`
Upgrades the contract WASM. Admin only.

---

### AccessControl

#### `initialize(admin: Address)`
One-time initialisation. Sets the initial admin.

#### `grant_issuer(account: Address)`
Grants the `ISSUER` role to an account. Admin only.

#### `revoke_issuer(account: Address)`
Revokes the `ISSUER` role from an account. Admin only.

#### `has_issuer_role(account: Address) → bool`
Returns whether an account currently holds the `ISSUER` role.

#### `set_paused(paused: bool)`
Enables or disables the protocol-wide emergency pause. Admin only.

#### `is_paused() → bool`
Returns the current pause state of the protocol.

#### `transfer_admin(new_admin: Address)`
Transfers admin ownership to a new address. Current admin only.

---

### VCRegistry

#### `initialize(admin: Address, credential_registry: Address)`
One-time initialisation.

#### `register_vc_hash(credential_id: u64, vc_payload_hash: BytesN<32>)`
Registers a W3C VC payload hash against an existing credential ID. Requires `ISSUER` role.

#### `verify_vc_hash(credential_id: u64, vc_payload_hash: BytesN<32>) → bool`
Returns `true` if the provided hash matches the registered hash for the credential ID. Public — callable by anyone.

---

## Deployment

### Testnet

```bash
# Generate and fund deployer account
stellar keys generate deployer --network testnet
stellar keys fund deployer --network testnet

# Deploy AccessControl
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/access_control.optimized.wasm \
  --source deployer \
  --network testnet

# Deploy CredentialRegistry
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/credential_registry.optimized.wasm \
  --source deployer \
  --network testnet

# Deploy VCRegistry
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/vc_registry.optimized.wasm \
  --source deployer \
  --network testnet
```

Record all returned contract IDs and update `stellar.toml` and backend environment variables.

### Mainnet

Follow the same steps targeting `--network mainnet`. A formal third-party security audit must be completed and passed before any mainnet deployment.

---

## Testing

```bash
# Run all tests across the workspace
cargo test

# Run with output visible (useful for debugging)
cargo test -- --nocapture

# Run tests for a specific contract
cargo test -p credential_registry
cargo test -p access_control
cargo test -p vc_registry

# Run with coverage (requires cargo-llvm-cov)
cargo llvm-cov --workspace
```

---

## Security Considerations

- All state-mutating functions perform authorisation checks as their first operation before any storage access
- Credentials are strictly non-transferable — the `recipient` field is immutable after issuance by design
- Revoked credentials are never deleted; they remain on-chain with a timestamped reason to preserve the full audit trail
- The `VCRegistry` decouples VC hash verification from credential issuance, ensuring the off-chain VC document can be independently verified without trusting any server
- The protocol-wide pause mechanism in `AccessControl` enables emergency response without requiring a contract upgrade
- Contract upgrades require an explicit WASM hash supplied by the admin — no implicit or automatic upgrades are possible
- All integer arithmetic uses Soroban's overflow-safe semantics
- Cross-contract calls are minimised to reduce attack surface; `AccessControl` is the only external contract called by `CredentialRegistry`

> **Audit Status:** This contract suite has not yet undergone a formal third-party security audit. Production mainnet deployment must not proceed until an audit has been completed and all findings resolved.

---

## Contributing

Contributions are welcome. Please read the root-level [CONTRIBUTING.md](../CONTRIBUTING.md). All PRs require passing CI, zero Clippy warnings, and at least one reviewer approval. Branch naming convention: `feat/`, `fix/`, `chore/`, `docs/`.

---

## License

[Apache 2.0](../LICENSE)
