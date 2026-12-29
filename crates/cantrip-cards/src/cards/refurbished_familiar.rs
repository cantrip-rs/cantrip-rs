use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{affinity, effects};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[affinity::for_artifacts],
    abilities: &[triggered(
        THIS_ENTERS,
        effects::each_opponent_discards_a_card_and_you_draw_for_each_who_cant,
        "When this creature enters, each opponent discards a card. For each opponent who can't, you draw a card.",
    )],
    ..oracle::REFURBISHED_FAMILIAR
};
