use rand::RngExt;
use rand::seq::SliceRandom;
#[derive(Debug,Copy, Clone)]
enum Suit {
    Clubs,
    Diamonds,
    Hearts,
    Spades,
}



#[derive(Debug,Copy, Clone)]
enum Rank {
    Ace,
    Two,
    Three,
    Four,
    Five,
    Six,
    Seven,
    Eight,
    Nine,
    Ten,
    Jack,
    Queen,
    King,
    Joker,
}
#[derive(Debug)]
struct Card {
    suit: Option<Suit>,
    rank: Rank,
}
#[derive(Debug)]
struct Deck {
    cards: Vec<Card>,
}
impl Deck {
    fn new() -> Self {
        let mut cards = Vec::with_capacity(52);
        for suit in [Suit::Clubs, Suit::Diamonds, Suit::Hearts, Suit::Spades] {
            for rank in [
                Rank::Ace,
                Rank::Two,
                Rank::Three,
                Rank::Four,
                Rank::Five,
                Rank::Six,
                Rank::Seven,
                Rank::Eight,
                Rank::Nine,
                Rank::Ten,
                Rank::Jack,
                Rank::Queen,
                Rank::King,
            ] {
                cards.push(Card {
                    suit: Some(suit),
                    rank
                });
            }
        }
        Deck { cards }
    }

    pub fn insert_joker(&mut self) {
        let mut rand = rand::rng();
        for _ in 0..=1 {
            let random_index: usize = rand.random_range(0..self.cards.len());
            self.cards.insert(random_index, Card {
                suit: None,
                rank: Rank::Joker,
            });
        }
    }
    pub fn shuffle(&mut self) {
        let mut rng = rand::rng();
        self.cards.shuffle(&mut rng);
    }
    pub fn delete_random_card(&mut self) {
        let mut rng = rand::rng();
        let random_index: usize = rng.random_range(0..self.cards.len());
        let ramdom_bool = rng.random_bool(0.65);
        if ramdom_bool {
            self.cards.remove(random_index);
        }
    }
}
fn main() {
    let mut deck = Deck::new();
    println!("Deck before shuffling: {:?}", deck.cards);
    println!("Number of cards in the deck: {}", deck.cards.len());
    deck.shuffle();
    deck.insert_joker();
    println!("Deck after shuffling: {:?}", deck.cards);
    for _ in 0..10 {
        deck.delete_random_card();
    }
    println!("Deck after deleting a random card: {:?}", deck.cards);
    println!("Number of cards in the deck: {}", deck.cards.len());
}