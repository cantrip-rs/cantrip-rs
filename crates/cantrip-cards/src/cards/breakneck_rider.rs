use cantrip_api::*;
use cantrip_mechanics::statics::{attacking_creatures_you_control, have_trample, plus_pt};
use cantrip_mechanics::werewolves;
use cantrip_oracle as oracle;

const ATTACKERS: &str = "Attacking creatures you control get +1/+0 and have trample.";

/// Neck Breaker: "Attacking creatures you control get +1/+0 and have trample." (CR 613.1f, 613.4c): the trample in layer 6 and the
/// power in layer 7c, on the creatures attacking at any moment.
pub static BACK: CardDef = CardDef {
    abilities: &[werewolves::TRANSFORM_AFTER_TWO_SPELLS],
    statics: &[
        static_ability(Layer::Ability, attacking_creatures_you_control, have_trample, ATTACKERS),
        static_ability(Layer::PtModify, attacking_creatures_you_control, plus_pt::<1, 0>, ATTACKERS).continues(),
    ],
    ..oracle::NECK_BREAKER
};

pub static CARD: CardDef =
    CardDef { abilities: &[werewolves::TRANSFORM_AFTER_NO_SPELLS], back: Some(&BACK), ..oracle::BREAKNECK_RIDER };
