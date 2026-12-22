use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::target_creature_gets_instead_if_a_creature_died::<-1, -1, -13, -13>),
    ..oracle::TRAGIC_SLIP
};
