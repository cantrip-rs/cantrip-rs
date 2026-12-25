use cantrip_api::*;
use cantrip_mechanics::{hand, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        hand::put_any_number_of_creature_cards_onto_battlefield,
        "When Ghalta enters, put any number of creature cards from your hand onto the battlefield.",
    )],
    ..oracle::GHALTA_STAMPEDE_TYRANT
};
