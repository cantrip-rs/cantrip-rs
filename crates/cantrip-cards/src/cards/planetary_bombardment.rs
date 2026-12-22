use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::damage_first_target_instead_if_a_creature_died::<2, 4>),
    ..oracle::PLANETARY_BOMBARDMENT
};
