#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, Env, Address, String, Symbol, symbol_short, log};

// ----------------------
// Data Structures
// ----------------------

#[contracttype]
#[derive(Clone)]
pub struct Auction {
    pub seller: Address,            // Address of auction creator
    pub asset: String,              // Digital asset name or ID
    pub highest_bidder: Option<Address>, // Address of the highest bidder
    pub highest_bid: i128,          // Current highest bid
    pub start_price: i128,          // Minimum or starting bid
    pub end_time: u64,              // Auction end timestamp
    pub is_active: bool,            // Whether the auction is ongoing
}

// Storage key for a single auction
const AUCTION_KEY: Symbol = symbol_short!("AUCTN");

// ----------------------
// Smart Contract
// ----------------------

#[contract]
pub struct DecentralizedAuction;

#[contractimpl]
impl DecentralizedAuction {
    /// Create a new auction (for English or Dutch types)
    pub fn create_auction(
        env: Env,
        seller: Address,
        asset: String,
        start_price: i128,
        duration_secs: u64,
    ) {
        // Check if an auction already exists
        if let Some(existing) = env.storage().instance().get::<Symbol, Auction>(&AUCTION_KEY) {
            if existing.is_active {
                panic!("An active auction already exists!");
            }
        }

        let end_time = env.ledger().timestamp() + duration_secs;

        let auction = Auction {
            seller,
            asset,
            highest_bidder: None,
            highest_bid: start_price,
            start_price,
            end_time,
            is_active: true,
        };

        env.storage().instance().set(&AUCTION_KEY, &auction);
        env.storage().instance().extend_ttl(5000, 5000);

        log!(&env, "Auction created successfully for asset");
    }

    /// Place a bid (English Auction type)
    pub fn place_bid(env: Env, bidder: Address, bid_amount: i128) {
        let mut auction: Auction = env
            .storage()
            .instance()
            .get(&AUCTION_KEY)
            .expect("No auction found!");

        if !auction.is_active {
            panic!("Auction is not active!");
        }

        let now = env.ledger().timestamp();
        if now >= auction.end_time {
            panic!("Auction has expired!");
        }

        if bid_amount <= auction.highest_bid {
            panic!("Bid amount must be higher than the current highest bid!");
        }

        auction.highest_bid = bid_amount;
        auction.highest_bidder = Some(bidder);

        env.storage().instance().set(&AUCTION_KEY, &auction);
        env.storage().instance().extend_ttl(5000, 5000);

        log!(&env, "New highest bid recorded!");
    }

    /// Finalize the auction — only callable after time expires
    pub fn finalize_auction(env: Env) -> (Address, i128, String) {
        let mut auction: Auction = env
            .storage()
            .instance()
            .get(&AUCTION_KEY)
            .expect("No auction found!");

        let now = env.ledger().timestamp();
        if now < auction.end_time {
            panic!("Auction is still running!");
        }

        if !auction.is_active {
            panic!("Auction already finalized!");
        }

        auction.is_active = false;
        env.storage().instance().set(&AUCTION_KEY, &auction);

        let winner = auction
            .highest_bidder
            .clone()
            .expect("No valid bids placed!");

        log!(&env, "Auction finalized. Winner declared!");

        (winner, auction.highest_bid, auction.asset)
    }

    /// View auction details
     pub fn view_auction(env: Env) -> Auction {
        env.storage().instance().get(&AUCTION_KEY).unwrap_or({
            // ✅ Correct two-step process for SDK 23.1.0
            let addr_str = String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF");
            let default_addr = Address::from_string(&addr_str);

            Auction {
                seller: default_addr,
                asset: String::from_str(&env, "No Auction Found"),
                highest_bidder: None,
                highest_bid: 0,
                start_price: 0,
                end_time: 0,
                is_active: false,
            }
        })
    }
}
