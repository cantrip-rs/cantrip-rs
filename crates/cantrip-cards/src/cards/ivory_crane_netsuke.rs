use cantrip_api::*;
use cantrip_mechanics::{cards_in_hand, effects, triggers};
use cantrip_oracle as oracle;

/// The intervening "if you have seven or more cards in hand" (CR 603.4): asked as the upkeep begins, and again as the ability
/// resolves.
fn you_have_seven_or_more_cards_in_hand(q: &dyn Query, asker: &Asker) -> bool {
    cards_in_hand(q, asker.controller) >= 7
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        effects::gain_life_amount::<4>,
        "At the beginning of your upkeep, if you have seven or more cards in hand, you gain 4 life.",
    )
    .condition(you_have_seven_or_more_cards_in_hand)],
    ..oracle::IVORY_CRANE_NETSUKE
};
