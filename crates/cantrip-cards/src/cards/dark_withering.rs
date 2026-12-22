use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONBLACK_CREATURE], effects::destroy_first_target),
    madness: Some(mana("{B}")),
    ..oracle::DARK_WITHERING
};
