use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, effects, triggers::{self, THIS_ENTERS}};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[cost_reduction::for_each_instant_and_sorcery_in_your_graveyard],
    abilities: &[
        triggers::PROWESS,
        triggered(THIS_ENTERS, |g, item| effects::discard_hand_then_draw(g, item, 3), "When this creature enters, discard your hand, then draw three cards."),
    ],
    ..oracle::BEDLAM_REVELER
};
