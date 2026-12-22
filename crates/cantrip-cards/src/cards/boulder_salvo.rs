use cantrip_api::*;
use cantrip_mechanics::{effects, surge, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::damage_first_target::<4>),
    ways: &[surge::way(mana("{1}{R}"), "Surge {1}{R}")],
    ..oracle::BOULDER_SALVO
};
