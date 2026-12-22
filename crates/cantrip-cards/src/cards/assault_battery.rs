use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Assault deals 2 damage to any target." (CR 120.3): the one target is any creature, player, planeswalker or battle; it is
/// dealt 2 as the spell resolves, and if it has become illegal the spell does nothing (CR 608.2b).
pub static ASSAULT: CardDef = CardDef {
    spell: spell(&[targets::ANY], effects::damage_first_target::<2>),
    ..oracle::ASSAULT
};

/// "Create a 3/3 green Elephant creature token." (CR 111.1): one Elephant under its controller as it resolves.
pub static BATTERY: CardDef = CardDef {
    spell: spell(&[], tokens::create_a_3_3_elephant),
    ..oracle::BATTERY
};

pub static CARD: CardDef = CardDef { split: Some((&ASSAULT, &BATTERY)), ..oracle::ASSAULT_BATTERY };

pub static EXTRA: &[&CardDef] = &[&ASSAULT, &BATTERY, &tokens::ELEPHANT_3_3];
