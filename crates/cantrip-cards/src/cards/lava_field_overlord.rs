use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, it deals 4 damage to target creature an opponent controls" (CR 603.1, 120.3): the damage is dealt by
/// this creature as the ability resolves; the target must be a creature an opponent controls (CR 115.1).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::damage_first_target::<4>,
        "When this creature enters, it deals 4 damage to target creature an opponent controls.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::LAVA_FIELD_OVERLORD
};
