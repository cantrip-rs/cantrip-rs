use cantrip_api::*;
use cantrip_mechanics::flashback;
use cantrip_oracle as oracle;
use cantrip_mechanics::{effects, targets};

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], effects::damage_first_target::<2>),
    ways: &[flashback::way(cost("{5}{B}"), "Flashback {5}{B}")],
    ..oracle::FIRES_OF_UNDEATH
};
