use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::TAPPED_CREATURE], effects::destroy_first_target),
    madness: Some(mana("{1}{B}")),
    ..oracle::MURDEROUS_COMPULSION
};
