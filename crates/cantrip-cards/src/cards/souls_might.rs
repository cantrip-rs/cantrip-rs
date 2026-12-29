use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::plus_one_counters_equal_to_its_power_on_target),
    ..oracle::SOULS_MIGHT
};
