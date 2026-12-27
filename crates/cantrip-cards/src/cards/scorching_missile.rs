use cantrip_api::*;
use cantrip_mechanics::{effects, flashback, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER_OR_PLANESWALKER], effects::damage_first_target::<4>),
    ways: &[flashback::way(cost("{9}{R}"), "Flashback {9}{R}")],
    ..oracle::SCORCHING_MISSILE
};
