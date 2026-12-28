use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONATTACKING_CREATURE], effects::untap_target_creature_and_it_gets::<1, 3>),
    ..oracle::ALARUM
};
