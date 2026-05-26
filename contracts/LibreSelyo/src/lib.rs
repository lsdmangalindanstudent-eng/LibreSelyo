
#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, token, Address, Env};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StorageKey {
    BookSale(u64), // Maps a unique transaction sale ID to its escrow state
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BookEscrow {
    pub seller: Address,
    pub buyer: Address,
    pub token: Address,
    pub price: i128,         // Amount calculated in stroops (7 decimals)
    pub is_funded: bool,     // True if the buyer has locked the payment
    pub is_completed: bool,  // True if the book was handed over and funds released
}

#[contract]
pub struct LibreSelyoContract;

#[contractimpl]
impl LibreSelyoContract {
    /// Registers a specific textbook sale listing between a student seller and a buyer.
    /// The contract requires the seller's authorization to initialize the trade flow.
    pub fn list_book_sale(
        env: Env,
        sale_id: u64,
        seller: Address,
        buyer: Address,
        token: Address,
        price: i128,
    ) {
        seller.require_auth();
        
        if price <= 0 {
            panic!("Price must be greater than zero");
        }

        let key = StorageKey::BookSale(sale_id);
        if env.storage().persistent().has(&key) {
            panic!("Sale listing identity already exists");
        }

        let listing = BookEscrow {
            seller,
            buyer,
            token,
            price,
            is_funded: false,
            is_completed: false,
        };

        // Persistent storage ensures this agreement lives until explicitly cleared or resolved
        env.storage().persistent().set(&key, &listing);
    }

    /// The buyer locks their payment into the smart contract's custody.
    /// This gives the seller confidence to travel and meet the buyer for a safe physical handoff.
    pub fn deposit_payment(env: Env, sale_id: u64) {
        let key = StorageKey::BookSale(sale_id);
        let mut sale: BookEscrow = env.storage().persistent().get(&key).expect("Sale listing not found");

        sale.buyer.require_auth();
        if sale.is_funded {
            panic!("Payment already deposited");
        }

        // Initialize the standard Soroban Token Client for the asset specified (e.g., PHPC or USDC)
        let token_client = token::Client::new(&env, &sale.token);
        
        // Pull the funds from the buyer's wallet directly into this contract's custody
        token_client.transfer(&sale.buyer, &env.current_contract_address(), &sale.price);

        sale.is_funded = true;
        env.storage().persistent().set(&key, &sale);
    }

    /// The buyer inspects the textbook on-campus and confirms delivery.
    /// This instantly triggers an automated on-chain release of the locked stablecoins to the seller.
    pub fn confirm_delivery(env: Env, sale_id: u64) {
        let key = StorageKey::BookSale(sale_id);
        let mut sale: BookEscrow = env.storage().persistent().get(&key).expect("Sale listing not found");

        sale.buyer.require_auth();
        if !sale.is_funded {
            panic!("Cannot complete unfunded escrow");
        }
        if sale.is_completed {
            panic!("Transaction already finalized");
        }

        let token_client = token::Client::new(&env, &sale.token);
        
        // Send the locked funds out of contract custody into the student seller's wallet
        token_client.transfer(&env.current_contract_address(), &sale.seller, &sale.price);

        sale.is_completed = true;
        env.storage().persistent().set(&key, &sale);
    }

    /// Read-only helper function allowing web frontends or tools to check the trade status.
    pub fn get_sale(env: Env, sale_id: u64) -> BookEscrow {
        let key = StorageKey::BookSale(sale_id);
        env.storage().persistent().get(&key).expect("Sale context unavailable")
    }
}