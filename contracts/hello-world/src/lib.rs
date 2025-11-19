#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, log, symbol_short, Address, Env, String, Symbol,
};

// Structure to store gift details
#[contracttype]
#[derive(Clone)]
pub struct Gift {
    pub gift_id: u64,
    pub sender: Address,
    pub recipient: Address,
    pub message: String,
    pub unlock_time: u64,
    pub is_claimed: bool,
}

// Counter for generating unique gift IDs
const GIFT_COUNTER: Symbol = symbol_short!("G_COUNT");

// Mapping gift ID to Gift struct
#[contracttype]
pub enum GiftBook {
    Gift(u64),
}

#[contract]
pub struct CryptoGiftLocker;

#[contractimpl]
impl CryptoGiftLocker {
    // Function to create a time-locked gift
    pub fn create_gift(
        env: Env,
        sender: Address,
        recipient: Address,
        message: String,
        unlock_time: u64,
    ) -> u64 {
        // Verify sender authorization
        sender.require_auth();

        // Get and increment gift counter
        let mut gift_count: u64 = env.storage().instance().get(&GIFT_COUNTER).unwrap_or(0);
        gift_count += 1;

        // Get current timestamp
        let current_time = env.ledger().timestamp();

        // Validate unlock time is in the future
        if unlock_time <= current_time {
            log!(&env, "Unlock time must be in the future");
            panic!("Unlock time must be in the future");
        }

        // Create new gift
        let gift = Gift {
            gift_id: gift_count,
            sender: sender.clone(),
            recipient: recipient.clone(),
            message,
            unlock_time,
            is_claimed: false,
        };

        // Store gift data
        env.storage()
            .instance()
            .set(&GiftBook::Gift(gift_count), &gift);
        env.storage().instance().set(&GIFT_COUNTER, &gift_count);

        // Extend storage TTL
        env.storage().instance().extend_ttl(17280, 17280); // ~30 days

        log!(&env, "Gift created with ID: {}", gift_count);

        gift_count
    }

    // Function to claim an unlocked gift
    pub fn claim_gift(env: Env, gift_id: u64, recipient: Address) {
        // Verify recipient authorization
        recipient.require_auth();

        // Retrieve gift data
        let mut gift = Self::view_gift(env.clone(), gift_id);

        // Validate gift exists
        if gift.gift_id == 0 {
            log!(&env, "Gift not found");
            panic!("Gift not found");
        }

        // Verify recipient
        if gift.recipient != recipient {
            log!(&env, "Unauthorized: You are not the recipient");
            panic!("Unauthorized: You are not the recipient");
        }

        // Check if already claimed
        if gift.is_claimed {
            log!(&env, "Gift already claimed");
            panic!("Gift already claimed");
        }

        // Check if unlock time has passed
        let current_time = env.ledger().timestamp();
        if current_time < gift.unlock_time {
            log!(
                &env,
                "Gift is still locked. Unlock time: {}",
                gift.unlock_time
            );
            panic!("Gift is still locked");
        }

        // Mark as claimed
        gift.is_claimed = true;

        // Update storage
        env.storage()
            .instance()
            .set(&GiftBook::Gift(gift_id), &gift);
        env.storage().instance().extend_ttl(17280, 17280);

        log!(&env, "Gift ID: {} claimed successfully", gift_id);
    }

    // Function to view gift details
    pub fn view_gift(env: Env, gift_id: u64) -> Gift {
        let key = GiftBook::Gift(gift_id);

        env.storage().instance().get(&key).unwrap_or(Gift {
            gift_id: 0,
            sender: Address::from_string(&String::from_str(&env, "default")),
            recipient: Address::from_string(&String::from_str(&env, "default")),
            message: String::from_str(&env, "Not Found"),
            unlock_time: 0,
            is_claimed: false,
        })
    }

    // Function to check if gift is unlocked
    pub fn is_unlocked(env: Env, gift_id: u64) -> bool {
        let gift = Self::view_gift(env.clone(), gift_id);

        if gift.gift_id == 0 {
            return false;
        }

        let current_time = env.ledger().timestamp();
        current_time >= gift.unlock_time && !gift.is_claimed
    }
}
