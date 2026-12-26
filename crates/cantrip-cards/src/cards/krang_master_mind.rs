use cantrip_api::*;
use cantrip_mechanics::{affinity, effects, fewer_than_cards_in_hand};
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[affinity::for_artifacts],
    abilities: &[triggered(THIS_ENTERS, effects::draw_up_to_cards_in_hand::<4>, "When Krang enters, if you have fewer than four cards in hand, draw cards equal to the difference.")
        .condition(fewer_than_cards_in_hand::<4>)],
    statics: &[static_ability(Layer::PtModify, cantrip_mechanics::statics::itself, cantrip_mechanics::statics::plus_power_per_other_artifact_you_control, "Krang gets +1/+0 for each other artifact you control.")],
    ..oracle::KRANG_MASTER_MIND
};
