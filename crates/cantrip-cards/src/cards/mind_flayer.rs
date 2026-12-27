use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::gain_control_of_target_while_you_control_source,
        "Dominate Monster \u{2014} When this creature enters, gain control of target creature for as long as you control this creature.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::MIND_FLAYER
};
