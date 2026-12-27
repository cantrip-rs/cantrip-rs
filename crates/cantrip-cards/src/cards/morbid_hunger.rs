use cantrip_api::*;
use cantrip_mechanics::{effects, flashback, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ANY], |g, item| effects::damage_target_and_gain_life(g, item, 3, 3)),
    ways: &[flashback::way(cost("{7}{B}{B}"), "Flashback {7}{B}{B}")],
    ..oracle::MORBID_HUNGER
};
