use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        effects::switch_power_toughness_of_each_target,
        "At the beginning of combat on your turn, switch the power and toughness of each of any number of target creatures until end of turn.",
    )
    .targets(&[targets::CREATURE.between(0, TargetSpec::ANY_NUMBER)])],
    ..oracle::INVERSION_BEHEMOTH
};
