use cantrip_api::*;
use cantrip_mechanics::statics::{other_of_subtype_you_control, plus_pt};
use cantrip_mechanics::{effects, fewer_than_cards_in_hand, lands, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        other_of_subtype_you_control::<{ lands::sub(Subtype::Villain) }>,
        plus_pt::<2, 2>,
        "Other Villains you control get +2/+2.",
    )],
    play_rules: &[PlayRule::MaximumHandSize(Some(8))],
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        effects::draw_up_to_cards_in_hand::<8>,
        "At the beginning of your end step, if you have fewer than eight cards in hand, draw cards equal to the difference.",
    )
    .condition(fewer_than_cards_in_hand::<8>)],
    ..oracle::DOCTOR_OCTOPUS_MASTER_PLANNER
};
