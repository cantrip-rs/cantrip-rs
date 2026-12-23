use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{4}").and(return_to_hand(2, targets::filters::land)),
        effects::discard_hand_then_draw_that_many::<0>,
        "{4}, Return two lands you control to their owner's hand: Discard all the cards in your hand, then draw that many cards.",
    )],
    ..oracle::SORATAMI_SEER
};
