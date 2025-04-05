use rand::Rng; // Import the Rng trait for random number generation

// Define an enumeration for card suits with common derive traits
#[derive(Debug, PartialEq, Copy, Clone)]
pub enum Suit {
    Heart,   // Represents the Hearts suit
    Diamond, // Represents the Diamonds suit
    Spade,   // Represents the Spades suit
    Club,    // Represents the Clubs suit
}

// Define an enumeration for card ranks with common derive traits
#[derive(Debug, PartialEq, Copy, Clone)]
pub enum Rank {
    Ace,        // Represents Ace (typically value 1 or 14)
    King,       // Represents King (typically value 13)
    Queen,      // Represents Queen (typically value 12)
    Jack,       // Represents Jack (typically value 11)
    Number(u8), // Represents numbered cards (2-10)
}

impl Suit {
    // Generate a random suit using the rand crate
    pub fn random() -> Suit {
        let mut random = rand::thread_rng(); // Get a thread-local random number generator
        match random.gen_range(1..=4) {      // Generate a random number between 1 and 4 inclusive
            1 => Suit::Heart,                // 1 corresponds to Hearts
            2 => Suit::Diamond,             // 2 corresponds to Diamonds
            3 => Suit::Spade,               // 3 corresponds to Spades
            _ => Suit::Club,                // 4 corresponds to Clubs
        }
    }

    // Convert a numeric value to its corresponding suit
    pub fn translate(value: u8) -> Suit {
        match value {
            1 => Suit::Heart,    // 1 maps to Hearts
            2 => Suit::Diamond,  // 2 maps to Diamonds
            3 => Suit::Spade,    // 3 maps to Spades
            4 => Suit::Club,     // 4 maps to Clubs
            _ => panic!("Invalid suit value!"), // Panic on invalid input
        }
    }
}

impl Rank {
    // Generate a random rank using the rand crate
    pub fn random() -> Rank {
        let mut random = rand::thread_rng(); // Get a thread-local random number generator
        match random.gen_range(1..=13) {     // Generate a random number between 1 and 13 inclusive
            1 => Rank::Ace,                  // 1 corresponds to Ace
            11 => Rank::Jack,               // 11 corresponds to Jack
            12 => Rank::Queen,              // 12 corresponds to Queen
            13 => Rank::King,               // 13 corresponds to King
            value => Rank::Number(value),   // 2-10 correspond to numbered cards
        }
    }

    // Convert a numeric value to its corresponding rank
    pub fn translate(value: u8) -> Rank {
        match value {
            1 => Rank::Ace,                  
            11 => Rank::Jack,               
            12 => Rank::Queen,             
            13 => Rank::King,               
            2..=10 => Rank::Number(value),  
            _ => panic!("Invalid rank value!"), 
        }
    }
}

// Define a structure representing a playing card
#[derive(Debug, PartialEq, Copy, Clone)]
pub struct Card {
    pub suit: Suit, // The card's suit (Heart, Diamond, Spade, or Club)
    pub rank: Rank, // The card's rank (Ace, King, Queen, Jack, or Number)
}

// Check if a card is the winning card (Ace of Spades)
pub fn winner_card(card: Card) -> bool {
    card == Card {
        suit: Suit::Spade, // Compare suit with Spade
        rank: Rank::Ace,   // Compare rank with Ace
    }
}