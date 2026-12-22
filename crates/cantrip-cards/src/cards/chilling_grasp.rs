use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(0, 2)], effects::tap_and_keep_tapped),
    madness: Some(mana("{3}{U}")),
    ..oracle::CHILLING_GRASP
};
