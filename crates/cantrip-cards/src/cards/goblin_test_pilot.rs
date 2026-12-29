use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// The target is drawn as the ability is activated, among every legal one, the Pilot itself too (CR 115.4, 602.2b; rulings
/// 2013-04-15).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        effects::damage_first_target::<2>,
        "{T}: This creature deals 2 damage to any target chosen at random.",
    )
    .targets(&[targets::ANY.chosen_at_random()])],
    ..oracle::GOBLIN_TEST_PILOT
};
