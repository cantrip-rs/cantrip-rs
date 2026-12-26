use cantrip_api::*;
use cantrip_mechanics::{effects::damage_first_target, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BECAME_BLOCKED, triggers::creature_you_control_becomes_blocked),
        damage_first_target::<1>,
        "Whenever a creature you control becomes blocked, this enchantment deals 1 damage to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::CLOSE_QUARTERS
};
