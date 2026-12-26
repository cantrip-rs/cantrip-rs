use cantrip_api::*;
use cantrip_mechanics::{effects, surge, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY.between(0, 2)], effects::x_damage_to_each_target),
    ways: &[surge::way(mana("{X}{R}"), "Surge {X}{R}")],
    ..oracle::FALL_OF_THE_TITANS
};
