#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Symbol, Address, symbol_short};

// Structure to store lottery details
#[contracttype]
#[derive(Clone)]
pub struct LotteryInfo {
    pub lottery_id: u64,
    pub ticket_price: u64,
    pub total_tickets: u64,
    pub is_active: bool,
    pub has_winner: bool,
}

// For referencing the current lottery
const CURRENT_LOTTERY: Symbol = symbol_short!("CUR_LOT");

// For storing the winner address
const WINNER_ADDR: Symbol = symbol_short!("WINNER");

// Mapping participant address to their ticket count
#[contracttype]
pub enum TicketBook {
    Tickets(Address)
}

// For tracking lottery ID
const LOTTERY_COUNT: Symbol = symbol_short!("LOT_CNT");

#[contract]
pub struct LotteryContract;

#[contractimpl]
impl LotteryContract {

    // Function to create a new lottery
    pub fn create_lottery(env: Env, ticket_price: u64) -> u64 {
        let mut lottery_count: u64 = env.storage().instance().get(&LOTTERY_COUNT).unwrap_or(0);
        lottery_count += 1;

        let lottery = LotteryInfo {
            lottery_id: lottery_count,
            ticket_price,
            total_tickets: 0,
            is_active: true,
            has_winner: false,
        };

        env.storage().instance().set(&CURRENT_LOTTERY, &lottery);
        env.storage().instance().set(&LOTTERY_COUNT, &lottery_count);
        env.storage().instance().extend_ttl(5000, 5000);

        log!(&env, "Lottery Created with ID: {}", lottery_count);
        lottery_count
    }

    // Function to buy tickets
    pub fn buy_ticket(env: Env, participant: Address, num_tickets: u64) {
        participant.require_auth();
        
        let mut lottery = Self::view_lottery(env.clone());

        if !lottery.is_active {
            log!(&env, "Lottery is not active!");
            panic!("Lottery is not active!");
        }

        // Update participant's ticket count
        let ticket_key = TicketBook::Tickets(participant.clone());
        let mut current_tickets: u64 = env.storage().instance().get(&ticket_key).unwrap_or(0);
        current_tickets += num_tickets;

        env.storage().instance().set(&ticket_key, &current_tickets);

        // Update total tickets
        lottery.total_tickets += num_tickets;
        env.storage().instance().set(&CURRENT_LOTTERY, &lottery);
        env.storage().instance().extend_ttl(5000, 5000);

        log!(&env, "Tickets purchased: {}", num_tickets);
    }

    // Function to draw winner (simplified random selection)
    pub fn draw_winner(env: Env, winner: Address) {
        let mut lottery = Self::view_lottery(env.clone());

        if !lottery.is_active {
            log!(&env, "Lottery already drawn!");
            panic!("Lottery already drawn!");
        }

        if lottery.total_tickets == 0 {
            log!(&env, "No tickets sold!");
            panic!("No tickets sold!");
        }

        // Simplified random selection using timestamp
        let random_seed = env.ledger().timestamp();
        let winning_ticket = random_seed % lottery.total_tickets;

        lottery.is_active = false;
        lottery.has_winner = true;
        
        // Store winner address separately
        env.storage().instance().set(&WINNER_ADDR, &winner);
        env.storage().instance().set(&CURRENT_LOTTERY, &lottery);
        env.storage().instance().extend_ttl(5000, 5000);

        log!(&env, "Winner drawn for ticket: {}", winning_ticket);
    }

    // Function to view current lottery info
    pub fn view_lottery(env: Env) -> LotteryInfo {
        env.storage().instance().get(&CURRENT_LOTTERY).unwrap_or(LotteryInfo {
            lottery_id: 0,
            ticket_price: 0,
            total_tickets: 0,
            is_active: false,
            has_winner: false,
        })
    }

    // Function to view winner address
    pub fn view_winner(env: Env) -> Option<Address> {
        env.storage().instance().get(&WINNER_ADDR)
    }

    // Function to view participant's ticket count
    pub fn view_my_tickets(env: Env, participant: Address) -> u64 {
        let ticket_key = TicketBook::Tickets(participant);
        env.storage().instance().get(&ticket_key).unwrap_or(0)
    }
}