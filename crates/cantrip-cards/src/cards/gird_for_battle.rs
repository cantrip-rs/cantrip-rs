use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on each of up to two target creatures." (CR 122.1a, 601.2c): zero to two targets, each still legal as it
/// resolves gets its counter (the same helper as White Widow, Free Agent's mode).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE.between(0, 2)], effects::plus_one_counter_on_each_target),
    ..oracle::GIRD_FOR_BATTLE
};
