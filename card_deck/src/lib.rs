use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Suit {
    Heart,
    Diamond,
    Spade,
    Club,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Rank {
    Ace,
    Number(u8),
    Jack,
    Queen,
    King,
}

impl Suit {
    pub fn random() -> Suit {
        // Generate a random number between 1 and 4
        let random_value = simple_random(1, 4);
        Suit::translate(random_value)
    }

    pub fn translate(value: u8) -> Suit {
        match value {
            1 => Suit::Heart,
            2 => Suit::Diamond,
            3 => Suit::Spade,
            4 => Suit::Club,
            _ => panic!("Invalid suit value: {}", value),
        }
    }
}

impl Rank {
    pub fn random() -> Rank {
        // Generate a random number between 1 and 13
        let random_value = simple_random(1, 13);
        Rank::translate(random_value)
    }

    pub fn translate(value: u8) -> Rank {
        match value {
            1 => Rank::Ace,
            2..=10 => Rank::Number(value),
            11 => Rank::Jack,
            12 => Rank::Queen,
            13 => Rank::King,
            _ => panic!("Invalid rank value: {}", value),
        }
    }
}

#[derive(Debug)]
pub struct Card {
    pub suit: Suit,
    pub rank: Rank,
}

pub fn winner_card(card: &Card) -> bool {
    // Return true if the card is the ace of spades
    card.suit == Suit::Spade && card.rank == Rank::Ace
}

// A simple random number generator function that doesn't rely on external crates
fn simple_random(min: u8, max: u8) -> u8 {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).expect("Time went backwards");
    let nanos = now.subsec_nanos() as u64;
    let millis = now.as_millis() as u64;
    let seed = nanos ^ millis;
    
    // Simple linear congruential generator
    let a = 1664525;
    let c = 1013904223;
    let m = 2u64.pow(32);
    
    let random_value = (a * seed + c) % m;
    let range = (max - min + 1) as u64;
    
    min + ((random_value % range) as u8)
}