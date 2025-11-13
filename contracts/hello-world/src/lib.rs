#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Symbol, String, Address, symbol_short};

// Token balance and alumni info
#[contracttype]
#[derive(Clone)]
pub struct AlumniMember {
    pub address: Address,
    pub name: String,
    pub graduation_year: u64,
    pub token_balance: i64,
    pub is_verified: bool,
}

// Mapping for alumni members
#[contracttype]
pub enum AlumniBook {
    Member(Address)
}

// Total token supply tracker
const TOTAL_TOKENS: Symbol = symbol_short!("TOKENS");

#[contract]
pub struct AlumniTokenContract;

#[contractimpl]
impl AlumniTokenContract {

    // Register a new alumni member (Admin function)
    pub fn register_alumni(
        env: Env, 
        alumni_addr: Address, 
        name: String, 
        graduation_year: u64,
        initial_tokens: i64
    ) {
        alumni_addr.require_auth();
        
        let mut member = Self::get_alumni_info(env.clone(), alumni_addr.clone());
        
        // Check if already registered
        if member.is_verified {
            log!(&env, "Alumni already registered!");
            panic!("Alumni already registered!");
        }
        
        // Create new member
        member.address = alumni_addr.clone();
        member.name = name.clone();
        member.graduation_year = graduation_year;
        member.token_balance = initial_tokens;
        member.is_verified = true;
        
        // Update total tokens
        let mut total: i64 = env.storage().instance().get(&TOTAL_TOKENS).unwrap_or(0);
        total += initial_tokens;
        
        env.storage().instance().set(&AlumniBook::Member(alumni_addr.clone()), &member);
        env.storage().instance().set(&TOTAL_TOKENS, &total);
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Alumni registered: {}", name);
    }

    // Transfer tokens between alumni members
    pub fn transfer_tokens(
        env: Env,
        from: Address,
        to: Address,
        amount: i64
    ) {
        from.require_auth();
        
        if amount <= 0 {
            log!(&env, "Invalid transfer amount!");
            panic!("Amount must be positive!");
        }
        
        let mut sender = Self::get_alumni_info(env.clone(), from.clone());
        let mut recipient = Self::get_alumni_info(env.clone(), to.clone());
        
        // Verify both are registered alumni
        if !sender.is_verified || !recipient.is_verified {
            log!(&env, "Both parties must be verified alumni!");
            panic!("Unverified alumni member!");
        }
        
        // Check balance
        if sender.token_balance < amount {
            log!(&env, "Insufficient token balance!");
            panic!("Insufficient balance!");
        }
        
        // Execute transfer
        sender.token_balance -= amount;
        recipient.token_balance += amount;
        
        env.storage().instance().set(&AlumniBook::Member(from.clone()), &sender);
        env.storage().instance().set(&AlumniBook::Member(to.clone()), &recipient);
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Tokens transferred: {} tokens from sender to recipient", amount);
    }

    // Redeem tokens for perks (burns tokens)
    pub fn redeem_perk(
        env: Env,
        alumni_addr: Address,
        token_cost: i64
    ) {
        alumni_addr.require_auth();
        
        if token_cost <= 0 {
            log!(&env, "Invalid token cost!");
            panic!("Token cost must be positive!");
        }
        
        let mut member = Self::get_alumni_info(env.clone(), alumni_addr.clone());
        
        if !member.is_verified {
            log!(&env, "Alumni not verified!");
            panic!("Unverified alumni!");
        }
        
        if member.token_balance < token_cost {
            log!(&env, "Insufficient tokens for this perk!");
            panic!("Insufficient balance!");
        }
        
        // Burn tokens and update total supply
        member.token_balance -= token_cost;
        let mut total: i64 = env.storage().instance().get(&TOTAL_TOKENS).unwrap_or(0);
        total -= token_cost;
        
        env.storage().instance().set(&AlumniBook::Member(alumni_addr.clone()), &member);
        env.storage().instance().set(&TOTAL_TOKENS, &total);
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Perk redeemed! {} tokens burned", token_cost);
    }

    // View alumni member information
    pub fn get_alumni_info(env: Env, alumni_addr: Address) -> AlumniMember {
        let key = AlumniBook::Member(alumni_addr.clone());
        
        env.storage().instance().get(&key).unwrap_or(AlumniMember {
            address: alumni_addr,
            name: String::from_str(&env, "Not_Registered"),
            graduation_year: 0,
            token_balance: 0,
            is_verified: false,
        })
    }

    // View total token supply
    pub fn get_total_supply(env: Env) -> i64 {
        env.storage().instance().get(&TOTAL_TOKENS).unwrap_or(0)
    }
}