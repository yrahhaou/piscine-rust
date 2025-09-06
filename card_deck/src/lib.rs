use rand::Rng;

#[derive(PartialEq,Debug)]
pub enum Suit {
    Heart,
    Diamond,
    Spade,
    Club
}

#[derive(PartialEq,Debug)]
pub enum Rank {
    Ace,
    King,
    Queen,
    Jack,
    Number(u8)
}

impl Suit {
    pub fn random() -> Suit {
        let mut rng = rand::rng();
        let n: u8 = rng.random_range(1..=4);
        Suit::translate(n)
    }

    pub fn translate(value: u8) -> Suit {
        match value {
            1 => Suit::Heart,
            2 => Suit::Diamond,
            3 => Suit::Spade,
            4 => Suit::Club,
            _ => panic!("invalid suit!")
        }
    }
}

impl Rank {
    pub fn random() -> Rank {
        let mut rng = rand::rng();
        let n: u8 = rng.random_range(1..=13);
        Rank::translate(n)
    }

    pub fn translate(value: u8) -> Rank {
        match value {
            1 => Rank::Ace,
            2..=10 => Rank::Number(value),
            11 => Rank::Jack,
            12 => Rank::Queen,
            13 => Rank::King,
            _ => panic!("invalid rank!")
        }
    }
}

#[derive(Debug,PartialEq)]
pub struct Card {
    pub suit: Suit,
    pub rank: Rank,
}

pub fn winner_card(card: &Card) -> bool {
    card.suit == Suit::Spade && card.rank == Rank::Ace
}