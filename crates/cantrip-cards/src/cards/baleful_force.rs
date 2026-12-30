use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of each upkeep, you draw a card and you lose 1 life." (CR 603.2, 121.1, 119.3): the controller draws
/// the card, then loses the life, on every player's upkeep, the opponents' included.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_UPKEEP,
        effects::draw_a_card_and_lose_1_life,
        "At the beginning of each upkeep, you draw a card and you lose 1 life.",
    )],
    ..oracle::BALEFUL_FORCE
};
