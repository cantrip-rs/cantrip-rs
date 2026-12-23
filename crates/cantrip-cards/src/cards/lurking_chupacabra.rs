use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CREATURE_YOU_CONTROL_EXPLORES,
        effects::target_creature_gets::<-2, -2>,
        "Whenever a creature you control explores, target creature an opponent controls gets -2/-2 until end of turn.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::LURKING_CHUPACABRA
};
