use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], effects::damage_first_target_instead_if_a_creature_died::<3, 5>),
    ..oracle::BRIMSTONE_VOLLEY
};
