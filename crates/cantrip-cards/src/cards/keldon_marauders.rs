use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers, vanishing};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    enters: Some(vanishing::enters::<2>),
    abilities: &[
        vanishing::UPKEEP,
        vanishing::LAST_REMOVED,
        triggered(triggers::THIS_ENTERS_OR_LEAVES, effects::damage_first_target::<1>, "When this creature enters or leaves the battlefield, it deals 1 damage to target player or planeswalker.")
            .targets(&[targets::PLAYER_OR_PLANESWALKER]),
    ],
    ..oracle::KELDON_MARAUDERS
};
