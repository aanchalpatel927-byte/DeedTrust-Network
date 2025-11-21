#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, Env, Symbol, symbol_short};

const DEED_TRUST: Symbol = symbol_short!("DEEDTRST");

#[contracttype]
#[derive(Clone)]
pub struct PropertyDeed {
    pub deed_id: u64,
    pub property_id: Symbol,
    pub owner: Symbol,
    pub registration_date: u64,
    pub verified: bool,
}

#[contract]
pub struct DeedTrustNetwork;

#[contractimpl]
impl DeedTrustNetwork {
    // Register a new property deed on the blockchain
    pub fn register_deed(env: Env, deed_id: u64, property_id: Symbol, owner: Symbol) {
        let registration_date = env.ledger().timestamp();
        
        let deed = PropertyDeed {
            deed_id,
            property_id,
            owner,
            registration_date,
            verified: false,
        };
        env.storage().instance().set(&deed_id, &deed);
    }

    // Verify a property deed by authorized authority
    pub fn verify_deed(env: Env, deed_id: u64) {
        let mut deed: PropertyDeed = env.storage().instance().get(&deed_id).unwrap();
        deed.verified = true;
        env.storage().instance().set(&deed_id, &deed);
    }

    // Transfer property ownership to a new owner
    pub fn transfer_ownership(env: Env, deed_id: u64, new_owner: Symbol) {
        let mut deed: PropertyDeed = env.storage().instance().get(&deed_id).unwrap();
        assert!(deed.verified, "Deed must be verified before transfer");
        deed.owner = new_owner;
        deed.verified = false; // Requires re-verification after transfer
        env.storage().instance().set(&deed_id, &deed);
    }

    // Retrieve property deed details
    pub fn get_deed_info(env: Env, deed_id: u64) -> Option<PropertyDeed> {
        env.storage().instance().get(&deed_id)
    }
}
