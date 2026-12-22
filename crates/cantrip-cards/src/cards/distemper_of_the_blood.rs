use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::target_creature_gets_and_gains_trample::<2, 2>),
    madness: Some(mana("{R}")),
    ..oracle::DISTEMPER_OF_THE_BLOOD
};
