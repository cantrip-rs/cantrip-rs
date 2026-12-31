use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

// Partner (CR 702.124a) modifies the rules for deck construction and does nothing in play: the deck rules read it.
// Flying and haste are core keywords the generator reads from the card's JSON.

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::AN_OPPONENT_CASTS_THEIR_SECOND_SPELL,
        effects::draw_a_card,
        "Whenever an opponent casts their second spell each turn, draw a card.",
    )],
    ..oracle::KRAUM_LUDEVICS_OPUS
};
