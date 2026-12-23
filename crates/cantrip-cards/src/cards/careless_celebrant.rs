use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_DIES};
use cantrip_oracle as oracle;

/// "When this creature dies, it deals 2 damage to target creature or planeswalker an opponent controls" (CR 120.3, 603.10a,
/// 608.2b): only a creature or planeswalker the creature's controller's opponents control is a legal target, so one of your own
/// is refused as a target at the moment the trigger is put on the stack.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_DIES, effects::damage_first_target::<2>, "When this creature dies, it deals 2 damage to target creature or planeswalker an opponent controls.")
        .targets(&[targets::CREATURE_OR_PLANESWALKER_AN_OPPONENT_CONTROLS])],
    ..oracle::CARELESS_CELEBRANT
};
