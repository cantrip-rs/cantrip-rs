use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::gain_control_of_target_while_you_control_source,
        "When Dragonlord Silumgar enters, gain control of target creature or planeswalker for as long as you control Dragonlord Silumgar.",
    )
    .targets(&[targets::CREATURE_OR_PLANESWALKER])],
    ..oracle::DRAGONLORD_SILUMGAR
};
